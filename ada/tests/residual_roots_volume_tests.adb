with AUnit.Assertions;
with Ada.Strings.Fixed;
with GNAT.Source_Info;
with Fixture_Reader;
with Replay_Helper;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Roots;
with Ricemath_Cubic_Eos.Residual;
with Ricemath_Cubic_Eos.Volume;
with Ricemath_Cubic_Eos.Float_Ops;

package body Residual_Roots_Volume_Tests is
   use Ricemath_Cubic_Eos;
   procedure Check
     (Ok : Boolean; Where : String := GNAT.Source_Info.Source_Location);
   procedure Check
     (Ok : Boolean; Where : String := GNAT.Source_Info.Source_Location) is
   begin
      AUnit.Assertions.Assert (Ok, Where);
   end Check;
   generic
      type Real is digits <>;
   procedure Run (Path : String);
   procedure Run (Path : String) is
      package N is new Numerics (Real);
      use type N.Real_Array;
      package M is new Mixing (Real, N);
      package E is new Eos (Real, N);
      package Z is new Roots (Real, N);
      package D is new Residual (Real, N);
      package V is new Volume (Real, N);
      package Ops is new Float_Ops (Real);
      package R is new Replay_Helper (Real, Ops.Epsilon);
      use Fixture_Reader;
      subtype Vec is N.Real_Array;
      subtype Scalar is N.Scalar_Result;
      Cases    : constant Table := Read ("tests/fixtures/cases.tsv");
      Selected : Natural := 0;
      function Parse_Vector (Text : String) return Vec;
      function Parse_Vector (Text : String) return Vec is
         Comma : constant Natural := Ada.Strings.Fixed.Index (Text, ",");
      begin
         if Text = "-" then
            return [];
         elsif Comma = 0 then
            return [Real (Number (Text))];
         end if;
         return
           [Real (Number (Text (Text'First .. Comma - 1)))]
           & Parse_Vector (Text (Comma + 1 .. Text'Last));
      end Parse_Vector;
      function Vector (Code : Natural; Name : String) return Vec;
      function Vector (Code : Natural; Name : String) return Vec is
      begin
         for Row in 1 .. Row_Count (Cases) loop
            if Natural (Number (Cases, Row, 1)) = Code
              and then Field (Cases, Row, 2) = Name
            then
               return Parse_Vector (Field (Cases, Row, 3));
            end if;
         end loop;
         return [];
      end Vector;
      function Outcome (F : Error; V : Real := 0.0) return R.Outcome;
      function Outcome (F : Error; V : Real := 0.0) return R.Outcome is
         Text : constant String :=
           (case F.Kind is
              when Success        => "",
              when Invalid_Input  => "InvalidInput:" & F.Name,
              when No_Convergence => "NoConvergence",
              when No_Value       => "NoValue");
      begin
         return (Text'Length, V, Text);
      end Outcome;
      function Outcome (V : Scalar) return R.Outcome
      is (if V.Kind = Success then (0, V.Value, "") else Outcome (V.Fault));
      function Call (A : R.Real_Array) return R.Outcome;
      function Call (A : R.Real_Array) return R.Outcome is
         F  : constant Family :=
           (if Selected < 6 then Family'Val (Integer (A (1))) else Pr);
         Rs : N.Roots;
      begin
         if Selected = 0 then
            declare
               Fault : constant Error := Z.Z_Roots (F, A (2), A (3), Rs);
               I     : constant Natural := Natural (A (4));
            begin
               return
                 (if Fault.Kind /= Success
                  then Outcome (Fault)
                  else (0, (if I = 0 then Real (Rs.Count) else Rs.Z (I)), ""));
            end;
         elsif Selected = 1 then
            return
              Outcome
                (Z.Z_Phase (F, A (2), A (3), Phase'Val (Integer (A (4)))));
         elsif Selected = 6 then
            return
              Outcome
                (V.Translated_Volume
                   (Vector (Natural (A (1)), "x"),
                    Vector (Natural (A (1)), "c"),
                    A (2)));
         elsif Selected = 7 then
            return Outcome (V.Ln_Phi_Shift (A (1), A (2), A (3)));
         end if;
         declare
            Code  : constant Natural := Natural (A (2));
            Tc    : constant Vec := Vector (Code, "tc");
            Pc    : constant Vec := Vector (Code, "pc");
            Om    : constant Vec := Vector (Code, "omega");
            Cs    : aliased N.Component_Array :=
              [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
            Ks    : aliased constant Vec := Vector (Code, "kij");
            X     : constant Vec := Vector (Code, "x");
            W     : Vec (1 .. 3 * X'Length) := [others => 0.0];
            Mix   : N.Mixture;
            Fault : constant Error :=
              M.New_Mixture (F, Cs'Unchecked_Access, Ks'Unchecked_Access, Mix);
         begin
            if Fault.Kind /= Success then
               return Outcome (Fault);
            end if;
            return
              Outcome
                (case Selected is
                   when 2      =>
                     D.Residual_Enthalpy (Mix, X, A (3), A (4), A (5), W),
                   when 3      =>
                     D.Residual_Entropy (Mix, X, A (3), A (4), A (5), W),
                   when 4      =>
                     D.Residual_Gibbs (Mix, X, A (3), A (4), A (5), W),
                   when others => V.Pressure (Mix, X, A (3), A (4), W));
         end;
      end Call;
      procedure Replay
        (Id : Natural; Name : String; Rows, Errors, Xs : Natural);
      procedure Replay
        (Id : Natural; Name : String; Rows, Errors, Xs : Natural)
      is
         T : constant Table := Read (Path);
      begin
         Selected := Id;
         declare
            Got : constant R.Report := R.Replay (T, Name, Call'Access);
         begin
            AUnit.Assertions.Assert
              (Got.Failures = 0,
               Name & " first failed fixture line" & Got.First_Fault'Image);
            Check (Got.Rows = Rows);
            Check (Got.Error_Rows = Errors);
            Check (Got.X_Rows = Xs);
         end;
      end Replay;
      function Val (S : Scalar) return Real
      is (S.Value);
      procedure Root_Properties;
      procedure Root_Properties is
         Attractions : constant Vec := [0.5, 2.0, 1.0E-3, 0.05];
         Bs          : constant Vec := [0.01, 0.1, 1.0E-6, 0.05];
         Rs          : N.Roots;
      begin
         for F in Family loop
            for I in Attractions'Range loop
               declare
                  A        : constant Real := Attractions (I);
                  B        : constant Real := Bs (I);
                  Ds       : constant E.Delta_Pair := E.Deltas (F);
                  U        : constant Real := Ds.D1 + Ds.D2;
                  W        : constant Real := Ds.D1 * Ds.D2;
                  C2       : constant Real := (U - 1.0) * B - 1.0;
                  C1       : constant Real :=
                    (A + W * B * B) - U * B * (B + 1.0);
                  C0       : constant Real := -(A * B + W * B * B * (B + 1.0));
                  Fault    : constant Error := Z.Z_Roots (F, A, B, Rs);
                  Stable   : constant Real :=
                    Val (Z.Z_Phase (F, A, B, Ricemath_Cubic_Eos.Stable));
                  Previous : Real := B;
                  function Gibbs (Y : Real) return Real
                  is ((Y - 1.0)
                      - Ops.Ln (Y - B)
                      - (A / B)
                        * (if F = Van_Der_Waals
                           then B / Y
                           else
                             Ops.Ln ((Y + Ds.D1 * B) / (Y + Ds.D2 * B))
                             / (Ds.D1 - Ds.D2)));
               begin
                  Check (Fault.Kind = Success and Rs.Count > 0);
                  Check (Val (Z.Z_Phase (F, A, B, Liquid)) = Rs.Z (1));
                  Check (Val (Z.Z_Phase (F, A, B, Vapor)) = Rs.Z (Rs.Count));
                  Check (for some J in 1 .. Rs.Count => Rs.Z (J) = Stable);
                  for J in 1 .. Rs.Count loop
                     declare
                        Y     : constant Real := Rs.Z (J);
                        Scale : constant Real :=
                          abs (Y * Y * Y)
                          + abs C2 * Y * Y
                          + abs C1 * abs Y
                          + abs C0;
                     begin
                        Check (Y > Previous);
                        Check
                          (abs (((Y + C2) * Y + C1) * Y + C0)
                           <= 64.0 * Ops.Epsilon * Scale);
                        Check
                          (Gibbs (Stable)
                           <= Gibbs (Y)
                              + 64.0 * Ops.Epsilon * (1.0 + abs Gibbs (Y)));
                        Previous := Y;
                     end;
                  end loop;
                  Check (for all J in Rs.Count + 1 .. 3 => Rs.Z (J) = 0.0);
                  Check (Z.Z_Roots (F, 0.0, B, Rs).Kind = Success);
                  Check
                    (Rs.Count = 1
                     and abs (Rs.Z (1) - (1.0 + B))
                         <= 16.0 * Ops.Epsilon * (1.0 + B));
               end;
            end loop;
         end loop;
      end Root_Properties;
      procedure Phase_Properties (Code : Natural);
      procedure Phase_Properties (Code : Natural) is
         Tc     : constant Vec := Vector (Code, "tc");
         Pc     : constant Vec := Vector (Code, "pc");
         Om     : constant Vec := Vector (Code, "omega");
         Cs     : aliased N.Component_Array :=
           [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
         Ks     : aliased constant Vec := Vector (Code, "kij");
         X      : constant Vec := Vector (Code, "x");
         Scaled : constant Vec := [for Xi of X => 3.0 * Xi];
         Work   : Vec (1 .. 3 * X'Length) := [others => 0.0];
         Mix    : N.Mixture;
         Params : N.Mix_Params;
         Ts     : constant Vec := [250.0, 400.0];
         Ps     : constant Vec := [2.0E6, 1.0E7];
         Zs     : constant Vec := [0.2, 0.8, 1.5];
         function Depart
           (Id : Positive; Feed : Vec; T, P, Z : Real) return Scalar
         is (case Id is
               when 1      => D.Residual_Enthalpy (Mix, Feed, T, P, Z, Work),
               when 2      => D.Residual_Entropy (Mix, Feed, T, P, Z, Work),
               when others => D.Residual_Gibbs (Mix, Feed, T, P, Z, Work));
      begin
         for F in Family loop
            Check
              (M.New_Mixture (F, Cs'Unchecked_Access, Ks'Unchecked_Access, Mix)
                 .Kind
               = Success);
            for I in Ts'Range loop
               Check
                 (M.Mixture_Params (Mix, X, Ts (I), Work, Params).Kind
                  = Success);
               for Zi of Zs loop
                  if Zi > M.Reduced (Params, Ts (I), Ps (I)).B then
                     declare
                        H : constant Real :=
                          Val (Depart (1, X, Ts (I), Ps (I), Zi));
                        S : constant Real :=
                          Val (Depart (2, X, Ts (I), Ps (I), Zi));
                        G : constant Real :=
                          Val (Depart (3, X, Ts (I), Ps (I), Zi));
                     begin
                        Check
                          (abs (G - (H - Ts (I) * S))
                           <= 64.0
                              * Ops.Epsilon
                              * Real'Max (abs H, abs (Ts (I) * S)));
                        if F = Van_Der_Waals then
                           Check
                             (abs (S
                                   - N.Gas_Constant
                                     * Ops.Ln
                                         (Zi
                                          - M.Reduced (Params, Ts (I), Ps (I))
                                              .B))
                              <= 16.0 * Ops.Epsilon * abs S);
                        end if;
                        for Id in 1 .. 3 loop
                           Check
                             (abs (Val
                                     (Depart (Id, Scaled, Ts (I), Ps (I), Zi))
                                   - Val (Depart (Id, X, Ts (I), Ps (I), Zi)))
                              <= 16.0
                                 * Ops.Epsilon
                                 * abs Val
                                         (Depart (Id, X, Ts (I), Ps (I), Zi)));
                        end loop;
                     end;
                  end if;
               end loop;
               for Id in 1 .. 3 loop
                  Check (abs Val (Depart (Id, X, Ts (I), 1.0, 1.0)) < 1.0E-3);
               end loop;
            end loop;
         end loop;
         Check
           (M.New_Mixture (Pr, Cs'Unchecked_Access, Ks'Unchecked_Access, Mix)
              .Kind
            = Success);
         Check (M.Mixture_Params (Mix, X, 400.0, Work, Params).Kind = Success);
         declare
            Previous : Real := Real'Last;
            Factors  : constant Vec := [2.0, 5.0, 10.0, 100.0];
         begin
            for Factor of Factors loop
               declare
                  P : constant Real :=
                    Val (V.Pressure (Mix, X, 400.0, Factor * Params.B, Work));
               begin
                  Check (P < Previous);
                  Previous := P;
               end;
            end loop;
         end;
         Check
           (abs (Val (V.Pressure (Mix, X, 300.0, 1.0E3, Work))
                 - N.Gas_Constant * 300.0 / 1.0E3)
            <= 1.0E-6 * N.Gas_Constant * 300.0 / 1.0E3);
         Check
           (V.Pressure (Mix, X, 400.0, Params.B, Work).Kind = Invalid_Input);
         Check
           (V.Pressure (Mix, X, 400.0, Params.B * 0.5, Work).Kind
            = Invalid_Input);
      end Phase_Properties;
   begin
      Root_Properties;
      Phase_Properties (2);
      Phase_Properties (4);
      Replay (0, "z_roots", 358, 10, 348);
      Replay (1, "z_phase", 462, 9, 453);
      Replay (2, "residual_enthalpy", 85, 17, 68);
      Replay (3, "residual_entropy", 85, 17, 68);
      Replay (4, "residual_gibbs", 85, 17, 68);
      Replay (5, "pressure", 200, 12, 188);
      Replay (6, "translated_volume", 13, 5, 8);
      Replay (7, "ln_phi_shift", 25, 13, 12);
   end Run;
   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Run_64 is new Run (Long_Float);
   begin
      Run_64 ("tests/fixtures/values.tsv");
   end Replay_F64;
   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Run_32 is new Run (Float);
   begin
      Run_32 ("tests/fixtures/values_f32.tsv");
   end Replay_F32;
end Residual_Roots_Volume_Tests;
