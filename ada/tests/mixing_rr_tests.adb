with AUnit.Assertions;
with GNAT.Source_Info;
with Fixture_Reader;
with Ada.Strings.Fixed;
with Replay_Helper;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Rachford_Rice;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Roots;
with Ricemath_Cubic_Eos.Residual;
with Ricemath_Cubic_Eos.Volume;

package body Mixing_Rr_Tests is
   --  Report each call site without repeating fixed assertion messages.
   procedure Check
     (Condition : Boolean;
      Location  : String := GNAT.Source_Info.Source_Location);
   procedure Check
     (Condition : Boolean;
      Location  : String := GNAT.Source_Info.Source_Location) is
   begin
      AUnit.Assertions.Assert (Condition, Location);
   end Check;
   use Ricemath_Cubic_Eos;
   generic
      type Real is digits <>;
   procedure Run (Path, Second_Path : String);
   procedure Run (Path, Second_Path : String) is
      package N is new Numerics (Real);
      use type N.Component_Array, N.Real_Array;
      package M is new Mixing (Real, N);
      use M;
      subtype Scalar is N.Scalar_Result;
      subtype Vec is N.Real_Array;
      subtype Par is N.Mix_Params;
      subtype Mix is N.Mixture;
      package E is new Eos (Real, N);
      package Q is new Rachford_Rice (Real, N);
      function Root (Z, K : Vec) return Scalar renames Q.Rachford_Rice;
      function Compose (Z, K : Vec; V : Real; X, Y : in out Vec) return Error
      renames Q.Phase_Compositions;
      function Second
        (B : Mix; X : Vec; T : Real; W : in out Vec) return Scalar
      renames Mixture_D2a_Dt2;
      package Ops is new Float_Ops (Real);
      package R is new Replay_Helper (Real, Ops.Epsilon);
      use Fixture_Reader;
      Feed        : constant Vec := [0.5, 0.5];
      Ratios      : constant Vec := [2.0, 0.5];
      Nan         : constant Real := Real (Number ("nan"));
      Inf         : constant Real := Real (Number ("inf"));
      Root_Reason : constant String :=
        "1 + m (1 - sqrt(T / Tc)) must be > 0 "
        & "(far above the critical temperature)";
      Cases       : constant Table := Read ("tests/fixtures/cases.tsv");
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
      Cs          : aliased constant N.Component_Array :=
        [(190.6, 4.6E6, 0.011), (425.1, 3.8E6, 0.2)];
      Selected    : Natural := 0;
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
      function Mix_Call (A : R.Real_Array) return R.Outcome;
      function Mix_Call (A : R.Real_Array) return R.Outcome is
         Code : constant Natural := Natural (A (2));
         Tc   : constant Vec := Vector (Code, "tc");
         Pc   : constant Vec := Vector (Code, "pc");
         Om   : constant Vec := Vector (Code, "omega");
         Cs   : aliased N.Component_Array :=
           [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
         Ks   : aliased constant Vec := Vector (Code, "kij");
         Vmix : Mix;
         F    : constant Error :=
           New_Mixture
             (Family'Val (Integer (A (1))),
              Cs'Unchecked_Access,
              Ks'Unchecked_Access,
              Vmix);
         X    : constant Vec := Vector (Code, "x");
         W    : Vec (1 .. 3 * X'Length) := [others => 0.0];
         I    : constant Natural :=
           (if Selected = 0 then Natural (A (4)) else 0);
         P    : Par;
      begin
         if F.Kind /= Success then
            return Outcome (F);
         elsif Selected = 1 then
            return Outcome (Second (Vmix, X, A (3), W));
         end if;
         declare
            Fault : constant Error := Mixture_Params (Vmix, X, A (3), W, P);
         begin
            return
              (if Fault.Kind /= Success
               then Outcome (Fault)
               else
                 (0,
                  (case I is
                     when 0      => P.A,
                     when 1      => P.B,
                     when 2      => P.Da_Dt,
                     when others => W (2 * X'Length + I - 2)),
                  ""));
         end;
      end Mix_Call;
      function Near (A, B : Real; Bound : Real := 64.0) return Boolean
      is (abs (A - B) <= Bound * Ops.Epsilon * Real'Max (1.0, abs B));
      function Call (A : R.Real_Array) return R.Outcome;
      function Call (A : R.Real_Array) return R.Outcome is
         F : constant Family :=
           (if Selected >= 4 then Family'Val (Integer (A (1))) else Pr);
      begin
         if Selected >= 4 then
            return
              Outcome
                (case Selected is
                   when 4      => (Success, 0, 0, E.Omega_A (F)),
                   when 5      => (Success, 0, 0, E.Omega_B (F)),
                   when 6      => E.M_Factor (F, A (2)),
                   when 7      => E.Alpha (F, A (2), A (3)),
                   when 8      => E.Pure_A (F, (A (2), A (3), A (4)), A (5)),
                   when 9      =>
                     E.Pure_Da_Dt (F, (A (2), A (3), A (4)), A (5)),
                   when others => E.Pure_B (F, (A (2), A (3), A (4))));
         end if;
         declare
            X    : constant Vec := Vector (Natural (A (1)), "x");
            K    : constant Vec := Vector (Natural (A (1)), "k");
            L, V : Vec (1 .. X'Length) := [others => 0.0];
         begin
            if Selected = 2 then
               return Outcome (Root (X, K));
            end if;
            declare
               F : constant Error := Compose (X, K, A (2), L, V);
               I : constant Natural := Natural (A (3));
            begin
               return
                 (if F.Kind /= Success
                  then Outcome (F)
                  else
                    (0,
                     (if I < X'Length
                      then L (I + 1)
                      else V (I - X'Length + 1)),
                     ""));
            end;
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
            Got : constant R.Report :=
              R.Replay
                (T, Name, (if Id < 2 then Mix_Call'Access else Call'Access));
         begin
            Check (Got.Failures = 0);
            Check (Got.Rows = Rows);
            Check (Got.Error_Rows = Errors);
            Check (Got.X_Rows = Xs);
         end;
      end Replay;
      function Num (T : Table; Row, Col : Positive) return Real
      is (Real (Number (T, Row, Col)));
      procedure Second_Replay;
      procedure Second_Replay is
         T              : constant Table := Read (Second_Path);
         Values, Errors : Natural := 0;
      begin
         Selected := 1;
         for Row in 1 .. Row_Count (T) loop
            declare
               A    : constant R.Real_Array :=
                 [Num (T, Row, 2), Num (T, Row, 3), Num (T, Row, 4)];
               Got  : constant R.Outcome := Mix_Call (A);
               Want : constant String := Field (T, Row, 5);
            begin
               if Got.Error_Length > 0 then
                  Check (Got.Error = Want);
                  Errors := Errors + 1;
               else
                  Check
                    (abs (Long_Float (Got.Value) - Number (Want))
                     <= Number (T, Row, 7)
                        * Long_Float (Ops.Epsilon)
                        * Number (T, Row, 6));
                  Values := Values + 1;
               end if;
            end;
         end loop;
         Check (Values = 160);
         Check (Errors = 5);
      end Second_Replay;
      function Build
        (C : N.Component_View; F : Family; K : N.Real_View := null) return Mix;
      function Build
        (C : N.Component_View; F : Family; K : N.Real_View := null) return Mix
      is
         V     : Mix;
         Fault : constant Error := New_Mixture (F, C, K, V);
      begin
         Check (Fault.Kind = Success);
         return V;
      end Build;
      function Params (V : Mix; X : Vec; T : Real; W : in out Vec) return Par;
      function Params (V : Mix; X : Vec; T : Real; W : in out Vec) return Par
      is
         P : Par;
         F : constant Error := Mixture_Params (V, X, T, W, P);
      begin
         Check (F.Kind = Success);
         return P;
      end Params;
      procedure Bad (V : Scalar; Name, Reason : String);
      procedure Bad (V : Scalar; Name, Reason : String) is
      begin
         Check (V.Kind = Invalid_Input);
         Check (V.Fault.Name = Name);
         Check (V.Fault.Reason = Reason);
      end Bad;
      package Z is new Roots (Real, N);
      package D is new Residual (Real, N);
      package V is new Volume (Real, N);
      New_Id      : Natural := 0;
      function Val (S : Scalar) return Real
      is (S.Value);
      function Close (A, B : Real; K : Real := 16.0) return Boolean
      is (abs (A - B) <= K * Ops.Epsilon * abs B);
      function New_Call (A : R.Real_Array) return R.Outcome;
      function New_Call (A : R.Real_Array) return R.Outcome is
         F  : constant Family :=
           (if New_Id < 6 then Family'Val (Integer (A (1))) else Pr);
         Rs : N.Roots;
      begin
         if New_Id = 0 then
            declare
               Fault : constant Error := Z.Z_Roots (F, A (2), A (3), Rs);
               I     : constant Natural := Natural (A (4));
            begin
               return
                 (if Fault.Kind /= Success
                  then Outcome (Fault)
                  else (0, (if I = 0 then Real (Rs.Count) else Rs.Z (I)), ""));
            end;
         elsif New_Id = 1 then
            return
              Outcome
                (Z.Z_Phase (F, A (2), A (3), Phase'Val (Integer (A (4)))));
         elsif New_Id = 6 then
            return
              Outcome
                (V.Translated_Volume
                   (Vector (Natural (A (1)), "x"),
                    Vector (Natural (A (1)), "c"),
                    A (2)));
         elsif New_Id = 7 then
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
                (case New_Id is
                   when 2      =>
                     D.Residual_Enthalpy (Mix, X, A (3), A (4), A (5), W),
                   when 3      =>
                     D.Residual_Entropy (Mix, X, A (3), A (4), A (5), W),
                   when 4      =>
                     D.Residual_Gibbs (Mix, X, A (3), A (4), A (5), W),
                   when others => V.Pressure (Mix, X, A (3), A (4), W));
         end;
      end New_Call;
      procedure New_Replay
        (Id : Natural; Name : String; Rows, Errors, Xs : Natural);
      procedure New_Replay
        (Id : Natural; Name : String; Rows, Errors, Xs : Natural)
      is
         T : constant Table := Read (Path);
      begin
         New_Id := Id;
         declare
            Got : constant R.Report := R.Replay (T, Name, New_Call'Access);
         begin
            AUnit.Assertions.Assert
              (Got.Failures = 0,
               Name & " first failed fixture line" & Got.First_Fault'Image);
            Check (Got.Rows = Rows);
            Check (Got.Error_Rows = Errors);
            Check (Got.X_Rows = Xs);
         end;
      end New_Replay;
      procedure New_Root_Properties;
      procedure New_Root_Properties is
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
      end New_Root_Properties;
      procedure Small_Roots;
      procedure Small_Roots is
         package N64 is new Numerics (Long_Float);
         package Z64 is new Roots (Long_Float, N64);
         R64 : N64.Roots;
         Rs  : N.Roots;
         A   : constant Real := Ops.From_F64 (2.5E-3);
         B   : constant Real := Ops.From_F64 (1.0E-6);
      begin
         Check (Z.Z_Roots (Pr, A, B, Rs).Kind = Success);
         Check
           (Z64.Z_Roots (Pr, Long_Float (A), Long_Float (B), R64).Kind
            = Success);
         Check (Rs.Count = 3 and R64.Count = 3);
         for I in 1 .. 3 loop
            Check
              (abs (Long_Float (Rs.Z (I)) - R64.Z (I))
               <= 64.0 * Long_Float (Ops.Epsilon) * abs R64.Z (I));
         end loop;
      end Small_Roots;
      procedure Volume_Properties
        (Mix : N.Mixture; X : Vec; Work : in out Vec);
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
                           declare
                              B : constant Real :=
                                M.Reduced (Params, Ts (I), Ps (I)).B;
                           begin
                              Check
                                (Close (S, N.Gas_Constant * Ops.Ln (Zi - B)));
                           end;
                        end if;
                        for Id in 1 .. 3 loop
                           Check
                             (Close
                                (Val (Depart (Id, Scaled, Ts (I), Ps (I), Zi)),
                                 Val (Depart (Id, X, Ts (I), Ps (I), Zi))));
                        end loop;
                     end;
                  end if;
               end loop;
               for Id in 1 .. 3 loop
                  Check (abs Val (Depart (Id, X, Ts (I), 1.0, 1.0)) < 1.0E-3);
               end loop;
            end loop;
         end loop;
         if Code = 2 then
            Mix := Build (Cs'Unchecked_Access, Pr, Ks'Unchecked_Access);
            Volume_Properties (Mix, X, Work);
         end if;
      end Phase_Properties;
      procedure Error_Properties;
      procedure Error_Properties is
         Mix  : constant N.Mixture := Build (Cs'Unchecked_Access, Pr);
         X    : constant Vec := [0.5, 0.5];
         Work : Vec (1 .. 6) := [others => 0.0];
         function Depart
           (Id      : Positive;
            Feed    : Vec;
            T, P, Z : Real;
            Short   : Boolean := False) return Scalar
         is (case Id is
               when 1      =>
                 D.Residual_Enthalpy
                   (Mix, Feed, T, P, Z, Work (1 .. (if Short then 0 else 6))),
               when 2      =>
                 D.Residual_Entropy
                   (Mix, Feed, T, P, Z, Work (1 .. (if Short then 0 else 6))),
               when others =>
                 D.Residual_Gibbs
                   (Mix, Feed, T, P, Z, Work (1 .. (if Short then 0 else 6))));
         Pm   : constant Par := Params (Mix, X, 250.0, Work);
         B    : constant Real := M.Reduced (Pm, 250.0, 2.0E6).B;
      begin
         --  Given bad departures, when checked, then signature order holds.
         for Id in 1 .. 3 loop
            Bad
              (Depart (Id, [], 0.0, 0.0, 0.0, True),
               "x",
               "needs one finite entry >= 0 for each component "
               & "and a sum > 0");
            Bad
              (Depart (Id, X, 0.0, 0.0, 0.0, True),
               "t",
               "must be finite and greater than 0");
            Bad
              (Depart (Id, X, 250.0, 0.0, 0.0, True),
               "p",
               "must be finite and greater than 0");
            Bad
              (Depart (Id, X, 250.0, 2.0E6, 0.0, True),
               "z",
               "must be finite and greater than 0");
            Bad
              (Depart (Id, X, 250.0, 2.0E6, 1.0, True),
               "work",
               "the slice is too short");
            for Zi of Vec'[B * 0.5, B, Nan, Inf] loop
               Bad
                 (Depart (Id, X, 250.0, 2.0E6, Zi),
                  "z",
                  (if Zi <= B
                   then "must be greater than B"
                   else "must be finite and greater than 0"));
            end loop;
            for Ti of Vec'[0.0, -1.0, Nan, Inf] loop
               Bad
                 (Depart (Id, X, Ti, 2.0E6, 1.0),
                  "t",
                  "must be finite and greater than 0");
            end loop;
            Bad
              (Depart (Id, X, 1.0E6, 2.0E6, 1.0, True),
               "work",
               "the slice is too short");
         end loop;
      end Error_Properties;
      procedure Root_Input_Checks;
      procedure Root_Input_Checks is
         As    : constant Vec := [-1.0, -1.0, 0.5, Nan, 0.5, Inf, 0.5];
         Bs    : constant Vec := [0.01, 0.0, 0.0, 0.01, Nan, 0.01, Inf];
         Names : constant String := "aababab";
         Rs    : N.Roots;
      begin
         --  Given invalid roots, when called, then a is checked before b.
         for I in As'Range loop
            declare
               Name   : constant String := [1 => Names (I)];
               Reason : constant String :=
                 (if Name = "a"
                  then "must be finite and at least 0"
                  else "must be finite and greater than 0");
               F      : constant Error := Z.Z_Roots (Pr, As (I), Bs (I), Rs);
            begin
               Check (F.Kind = Invalid_Input and then F.Name = Name);
               Check (F.Reason = Reason);
               for Choice in Phase loop
                  Bad (Z.Z_Phase (Pr, As (I), Bs (I), Choice), Name, Reason);
               end loop;
            end;
         end loop;
      end Root_Input_Checks;
      procedure Volume_Input_Checks;
      procedure Volume_Input_Checks is
         Mix             : constant N.Mixture :=
           Build (Cs'Unchecked_Access, Pr);
         Empty           : Vec (1 .. 0);
         Positive_Reason : constant String :=
           "must be finite and greater than 0";
         Shift_Reason    : constant String :=
           "needs one finite volume shift for each component";
      begin
         --  Given invalid volume inputs, when checked, then errors match Rust.
         Bad
           (V.Pressure (Mix, [], 0.0, 0.0, Empty),
            "x",
            "needs one finite entry >= 0 for each component and a sum > 0");
         Bad (V.Pressure (Mix, Feed, 0.0, 0.0, Empty), "t", Positive_Reason);
         Bad (V.Pressure (Mix, Feed, 300.0, 0.0, Empty), "v", Positive_Reason);
         Bad
           (V.Pressure (Mix, Feed, 1.0E6, 1.0, Empty),
            "work",
            "the slice is too short");
         Bad
           (V.Translated_Volume ([0.4, 0.6], [1.0E-6], 1.0E-3),
            "c",
            Shift_Reason);
         Bad
           (V.Translated_Volume ([1.0], [1.0E-6, 2.0E-6], 1.0E-3),
            "c",
            Shift_Reason);
         Bad (V.Translated_Volume ([1.0], [Nan], Inf), "c", "must be finite");
         Bad (V.Translated_Volume ([1.0], [0.0], Inf), "v", "must be finite");
         Bad (V.Ln_Phi_Shift (Nan, 0.0, 0.0), "c", "must be finite");
         Bad (V.Ln_Phi_Shift (0.0, 0.0, 0.0), "t", Positive_Reason);
         Bad (V.Ln_Phi_Shift (0.0, 300.0, 0.0), "p", Positive_Reason);
      end Volume_Input_Checks;
      procedure Volume_Properties (Mix : N.Mixture; X : Vec; Work : in out Vec)
      is
         Pm : constant Par := Params (Mix, X, 400.0, Work);
      begin
         declare
            Previous : Real := Real'Last;
            Factors  : constant Vec := [2.0, 5.0, 10.0, 100.0];
         begin
            for Factor of Factors loop
               declare
                  P : constant Real :=
                    Val (V.Pressure (Mix, X, 400.0, Factor * Pm.B, Work));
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
         Bad
           (V.Pressure (Mix, X, 400.0, Pm.B, Work),
            "v",
            "must be greater than b");
         Bad
           (V.Pressure (Mix, X, 400.0, Pm.B * 0.5, Work),
            "v",
            "must be greater than b");
         Check
           (Val (V.Translated_Volume ([0.25, 0.75], [0.0, 0.0], 1.0E-3))
            = 1.0E-3);
         Check
           (Close
              (Val
                 (V.Translated_Volume
                    ([0.25, 0.75], [1.0E-5, 1.0E-5], 1.0E-3)),
               1.0E-3 - 1.0E-5,
               4.0));
         Check (Val (V.Ln_Phi_Shift (0.0, 300.0, 1.0E5)) = 0.0);
         Check
           (Close
              (Val (V.Ln_Phi_Shift (-4.0E-6, 300.0, 2.0E5)),
               2.0 * Val (V.Ln_Phi_Shift (-4.0E-6, 300.0, 1.0E5)),
               4.0));
      end Volume_Properties;
      procedure Check_Properties;
      procedure Check_Properties is
         C   : constant N.Component := (369.89, 4.2512E6, 0.1521);
         Eps : constant Real := Ops.Epsilon;
         function Val (V : N.Scalar_Result) return Real
         is (V.Value);
         function Near (A, B : Real; K : Real := 4.0) return Boolean
         is (abs (A - B) <= K * Eps * abs B);
         R   : constant N.Reduced := (0.4, 0.01);
         Z   : constant Real := 0.9;
         D   : constant E.Delta_Pair := E.Deltas (Pr);
      begin
         for F in Family loop
            Check (Val (E.Alpha (F, 0.3, 1.0)) = 1.0);
            declare
               Rtc : constant Real := N.Gas_Constant * C.Tc;
               Ds  : constant E.Delta_Pair := E.Deltas (F);
            begin
               Check
                 (Near
                    (Val (E.Pure_A (F, C, C.Tc)),
                     E.Omega_A (F) * Rtc * Rtc / C.Pc));
               Check (abs (Ds.D1 - Ds.D2 - E.Delta_Diff (F)) <= 4.0 * Eps);
            end;
         end loop;
         Check (abs (D.D1 * D.D2 + 1.0) <= 4.0 * Eps);
         Check (Val (E.M_Factor (Pr78, 0.491)) = Val (E.M_Factor (Pr, 0.491)));
         Check (Val (E.M_Factor (Pr78, 0.8)) > Val (E.M_Factor (Pr, 0.8)));
         declare
            W    : constant Real := Ops.From_F64 (-0.3);
            V    : constant Long_Float := Long_Float (W);
            Want : constant Long_Float := (-0.176 * V + 1.574) * V + 0.480;
         begin
            Check (Val (E.M_Factor (Srk, W)) = Real (Want));
         end;
         Check
           (Near
              (Val (E.Pure_B (Pr, (2.0 * C.Tc, C.Pc, C.Omega))),
               2.0 * Val (E.Pure_B (Pr, C))));
         Check (E.Omega_B (Van_Der_Waals) = 0.125);
         Check (E.Omega_A (Pr) = E.Omega_A (Pr78));
         Check (abs (E.Ln_Z_Minus_B (R, Z) - Ops.Ln (Z - R.B)) <= 4.0 * Eps);
         Check
           (Near
              (E.Log_Term (R, Pr, Z),
               Ops.Ln ((Z + D.D1 * R.B) / (Z + D.D2 * R.B)) / (D.D1 - D.D2),
               512.0));
         Check (E.Log_Term ((0.0, 0.25), Van_Der_Waals, 0.5) = 0.5);
         Check (E.Log_Term ((0.0, 0.25), Srk, 0.5) = Ops.Ln_1p (0.5));
         Check (E.Ln_Z_Minus_B ((0.0, 0.25), 3.25) = Ops.Ln (3.0));
      end Check_Properties;
      procedure Check_Errors;
      procedure Check_Errors is
         C               : constant N.Component := (369.89, 4.2512E6, 0.1521);
         Positive_Reason : constant String :=
           "must be finite and greater than 0";
         Omega_Reason    : constant String := "must be finite and in [-1, 3]";
      begin
         Bad (E.Pure_A (Pr, (0.0, -1.0, 4.0), -1.0), "tc", Positive_Reason);
         Bad (E.Pure_A (Pr, (C.Tc, Nan, 4.0), -1.0), "pc", Positive_Reason);
         Bad (E.Pure_A (Pr, (C.Tc, C.Pc, 3.5), -1.0), "omega", Omega_Reason);
         Bad (E.Pure_A (Pr, C, -1.0), "t", Positive_Reason);
         Bad (E.Pure_A (Pr, C, 1.0E9), "t", Root_Reason);
         Bad (E.Alpha (Pr78, 0.7, 20.0), "tr", Root_Reason);
         Bad (E.M_Factor (Srk, Inf), "omega", Omega_Reason);
         Bad (E.Alpha (Pr, 4.0, -1.0), "omega", Omega_Reason);
         Bad (E.Alpha (Pr, 0.2, Nan), "tr", Positive_Reason);
         Bad
           (E.Pure_Da_Dt (Pr, (0.0, -1.0, 4.0), -1.0), "tc", Positive_Reason);
         Bad (E.Pure_B (Pr, (C.Tc, C.Pc, Nan)), "omega", Omega_Reason);
         declare
            Big : constant Real := Real'Last;
            V   : constant N.Scalar_Result := E.Pure_B (Pr, (Big, 0.1, 0.0));
            A   : constant N.Scalar_Result :=
              E.Pure_A (Van_Der_Waals, (Big, 1.0, 0.0), 1.0);
         begin
            Check
              (V.Kind = No_Value
               and then V.Fault.Reason
                        = "the result is not a finite value of the type");
            Check (A.Kind = No_Value);
         end;
      end Check_Errors;
      procedure Check_Derivative;
      procedure Check_Derivative is
         C   : constant N.Component := (369.89, 4.2512E6, 0.1521);
         type Temps is array (Positive range <>) of Real;
         H   : constant Real := (if Real'Digits < 10 then 0.5 else 1.0E-3);
         Tol : constant Real := (if Real'Digits < 10 then 1.0E-3 else 1.0E-7);
      begin
         for F in Family loop
            for T of Temps'[100.0, 200.0, 369.89, 600.0, 2000.0] loop
               declare
                  D  : constant Real := E.Pure_Da_Dt (F, C, T).Value;
                  Fd : constant Real :=
                    (E.Pure_A (F, C, T + H).Value
                     - E.Pure_A (F, C, T - H).Value)
                    / (2.0 * H);
               begin
                  Check (abs (D - Fd) <= Tol * abs D);
                  if F = Van_Der_Waals then
                     Check (D = 0.0);
                     Check
                       (E.Pure_A (F, C, T).Value = E.Pure_A (F, C, 1.0).Value);
                  end if;
               end;
            end loop;
         end loop;
      end Check_Derivative;
      procedure Balance;
      procedure Balance is
      begin
         for Code in 20 .. 26 loop
            declare
               X     : constant Vec := Vector (Code, "x");
               K     : constant Vec := Vector (Code, "k");
               L, V  : Vec (X'Range) := [others => 0.0];
               F     : constant Scalar := Root (X, K);
               Fault : constant Error := Compose (X, K, F.Value, L, V);
               Total : constant Real := X'Reduce ("+", 0.0);
            begin
               Check (Fault.Kind = Success);
               for I in X'Range loop
                  Check
                    (Near
                       ((1.0 - F.Value) * L (I) + F.Value * V (I),
                        X (I) / Total));
               end loop;
               Check (Near (L'Reduce ("+", 0.0), 1.0));
               Check (Near (V'Reduce ("+", 0.0), 1.0));
            end;
         end loop;
      end Balance;
      procedure Root_Properties;
      procedure Root_Properties is
         L, V : Vec (7 .. 10) := [others => 7.0];
         Z    : constant Vec := [0.5, 0.5, 0.0];
         K    : constant Vec := [2.0, 0.5, 3.0];
         F    : constant Error := Compose (Z, K, -0.5, L, V);
      begin
         Check (F.Kind = Success);
         Check (L (9 .. 10) = [0.0, 7.0] and V (9 .. 10) = L (9 .. 10));
         Check (Root (Z, K).Value = Root ([2.0, 2.0, 0.0], K).Value);
         for Pair in 1 .. 3 loop
            declare
               Ks  : constant Vec :=
                 (case Pair is
                    when 1      => Ratios,
                    when 2      => [10.0, 0.1],
                    when others => [1.5, 0.2]);
               Inv : constant Vec := [for Ki of Ks => 1.0 / Ki];
            begin
               Check
                 (Near (Root (Feed, Inv).Value, 1.0 - Root (Feed, Ks).Value));
            end;
         end loop;
         Check (Root (Feed, [1.2, 0.1]).Value < 0.0);
         Check (Root (Feed, [1.0 / 1.2, 10.0]).Value > 1.0);
      end Root_Properties;
      procedure Input_Properties;
      procedure Input_Properties is
         L, V : Vec (1 .. 2) := [others => 7.0];
         procedure Bad (Beta : Real; Nx, Ny : Natural; Name : String);
         procedure Bad (Beta : Real; Nx, Ny : Natural; Name : String) is
            F : constant Error :=
              Compose (Feed, Ratios, Beta, L (1 .. Nx), V (1 .. Ny));
         begin
            Check (F.Kind = Invalid_Input and then F.Name = Name);
            Check (L = [7.0, 7.0] and V = L);
         end Bad;
      begin
         Bad (Nan, 0, 0, "v");
         Bad (2.0, 1, 0, "x");
         Bad (2.0, 2, 1, "y");
         Bad (2.0, 2, 2, "v");
         Bad (-1.0, 2, 2, "v");
         Check (Root ([1.0, 0.0], Ratios).Fault.Name = "k");
      end Input_Properties;
      procedure Feed_And_K_Checks;
      procedure Feed_And_K_Checks is
         procedure Bad_Feed (Z, K : Vec; Name, Reason : String);
         procedure Bad_Feed (Z, K : Vec; Name, Reason : String) is
            Rr   : constant Scalar := Root (Z, K);
            L, V : Vec (1 .. Z'Length) := [others => 7.0];
            F    : constant Error := Compose (Z, K, Nan, L, V);
         begin
            Bad (Rr, Name, Reason);
            Check (Display (F) = Display (Invalid (Name, Reason)));
            Check ((for all Xi of L => Xi = 7.0));
            Check ((for all Yi of V => Yi = 7.0));
         end Bad_Feed;
         Fraction_Error : constant String :=
           "needs one finite entry >= 0 for each component and a sum > 0";
         Positive_Error : constant String :=
           "must be finite and greater than 0";
      begin
         --  Given invalid feeds and K, when called, then z precedes k and v.
         Bad_Feed ([], [], "z", Fraction_Error);
         Bad_Feed ([0.0, 0.0], [], "z", Fraction_Error);
         Bad_Feed ([-1.0, 2.0], [], "z", Fraction_Error);
         Bad_Feed ([Nan, 1.0], [], "z", Fraction_Error);
         Bad_Feed ([Real'Last, Real'Last], [], "z", Fraction_Error);
         Bad_Feed (Feed, [2.0], "k", "needs one K value per component");
         Bad_Feed (Feed, [2.0, 0.0], "k", Positive_Error);
         Bad_Feed (Feed, [2.0, Inf], "k", Positive_Error);
         Bad_Feed (Feed, [Nan, 0.5], "k", Positive_Error);
         Check (Root (Feed, [1.0, 1.0]).Kind = Invalid_Input);
         Check (Root (Feed, [0.2, 0.5]).Kind = Invalid_Input);
      end Feed_And_K_Checks;
      procedure Extreme_K;
      procedure Extreme_K is
         Z    : constant Vec := Feed;
         K    : constant Vec := [Real'Last, 0.5];
         L, V : Vec (1 .. 2) := [others => 7.0];
         F    : constant Error := Compose (Z, K, 0.0, L, V);
      begin
         --  Given finite extreme K, when v=0, then denominators equal one.
         Check (F.Kind = Success);
         Check (L = Z);
         Check (V = [Real'Last * 0.5, 0.25]);
      end Extreme_K;
      procedure Interaction_Rules;
      procedure Interaction_Rules is
         type Tables is array (Positive range <>) of Vec (1 .. 4);
         Bad : constant Tables :=
           [[0.0, 0.1, 0.2, 0.0],
            [0.1, 0.0, 0.0, 0.0],
            [0.0, 1.0, 1.0, 0.0],
            [0.0, Nan, Nan, 0.0]];
         V   : Mix;
      begin
         for Row of Bad loop
            declare
               K : aliased constant Vec := Row;
               F : constant Error :=
                 New_Mixture (Pr, Cs'Unchecked_Access, K'Unchecked_Access, V);
            begin
               Check (F.Kind = Invalid_Input and then F.Name = "kij");
            end;
         end loop;
         declare
            Large : aliased constant N.Component_Array :=
              [1 .. 50_000 => Cs (1)];
            K     : aliased constant Vec := [0.0];
            F     : constant Error :=
              New_Mixture (Pr, Large'Unchecked_Access, K'Unchecked_Access, V);
         begin
            Check (F.Kind = Invalid_Input and then F.Name = "kij");
         end;
      end Interaction_Rules;
      procedure Mixing_Input_Checks;
      procedure Mixing_Input_Checks is
         B     : constant Mix := Build (Cs'Unchecked_Access, Srk);
         W     : Vec (1 .. 6) := [others => 7.0];
         procedure Bad_Mix (X : Vec; T : Real; Size : Natural; Want : Error);
         procedure Bad_Mix (X : Vec; T : Real; Size : Natural; Want : Error) is
            P : Par;
            F : constant Error := Mixture_Params (B, X, T, W (1 .. Size), P);
            D : constant Scalar := Second (B, X, T, W (1 .. Size));
         begin
            Check
              (Display (F) = Display (Want)
               and then D.Kind = Invalid_Input
               and then Display (D.Fault) = Display (Want));
         end Bad_Mix;
         Bad_X : constant Error :=
           Invalid
             ("x",
              "needs one finite entry >= 0 for each component "
              & "and a sum > 0");
      begin
         --  Given invalid x, t and work, when evaluated, then x precedes t.
         Bad_Mix ([0.5], Nan, 0, Bad_X);
         Bad_Mix ([0.5, -0.5], 300.0, 6, Bad_X);
         Bad_Mix ([0.0, 0.0], 300.0, 6, Bad_X);
         Bad_Mix ([Nan, 1.0], 300.0, 6, Bad_X);
         Bad_Mix ([Real'Last, Real'Last], 300.0, 6, Bad_X);
         Bad_Mix
           (Feed, Nan, 0, Invalid ("t", "must be finite and greater than 0"));
         Bad_Mix (Feed, 1.0E6, 5, Invalid ("work", "the slice is too short"));
         Bad_Mix (Feed, 1.0E6, 6, Invalid ("t", Root_Reason));
         Check ((for all Xi of W => Xi = 7.0));
      end Mixing_Input_Checks;
      procedure Mix_Properties;
      procedure Mix_Properties is
         Swap  : aliased constant N.Component_Array := [Cs (2), Cs (1)];
         Ks    : aliased constant Vec := [0.0, 0.1, 0.1, 0.0];
         B     : constant Mix :=
           Build (Cs'Unchecked_Access, Pr, Ks'Unchecked_Access);
         Rev   : constant Mix :=
           Build (Swap'Unchecked_Access, Pr, Ks'Unchecked_Access);
         W, D  : Vec (5 .. 10) := [others => 0.0];
         P     : constant Par := Params (B, [0.3, 0.7], 300.0, W);
         P4    : constant Par := Params (B, [1.2, 2.8], 300.0, D);
         Prv   : constant Par := Params (Rev, [0.7, 0.3], 300.0, D);
         Zero  : constant Par :=
           Params (Build (Cs'Unchecked_Access, Pr), [0.3, 0.7], 300.0, D);
         D2    : constant Scalar := Second (B, [0.3, 0.7], 300.0, D);
         D4    : constant Scalar := Second (B, [1.2, 2.8], 300.0, D);
         Low   : constant Par := Params (B, [0.3, 0.7], 299.0, D);
         High  : constant Par := Params (B, [0.3, 0.7], 301.0, D);
         Dummy : Par;
         F     : constant Error :=
           Mixture_Params (B, [0.3, 0.7], 300.0, D (5 .. 9), Dummy);
         Rv    : constant N.Reduced := Reduced (P, 300.0, 1.0E5);
         Rt    : constant Real := N.Gas_Constant * 300.0;
      begin
         Check (Near (P.A, P4.A));
         Check (Near (P.B, P4.B));
         Check (Near (P.A, Prv.A));
         Check (Near (P.Da_Dt, Prv.Da_Dt));
         Check (P.A < Zero.A);
         Check (D2.Value = D4.Value);
         Check (Near (0.3 * W (9) + 0.7 * W (10), P.A));
         Check (abs (D2.Value - (High.Da_Dt - Low.Da_Dt) / 2.0) < 1.0E-9);
         Check (F.Name = "work");
         Check (Second (B, [0.3, 0.7], 300.0, D (5 .. 9)).Fault.Name = "work");
         Check (Model (B) = Pr and Count (B) = 2 and Components (B).all = Cs);
         Check (Kij (B, 0, 2) = 0.1);
         Check (Kij (B, 9, 0) = 0.0);
         declare
            Ka : constant N.Real_Array := [0.0, 0.1, 0.1, 0.0];
            Kb : constant N.Real_Array := [0.0, 1.0E-4, 1.0E-4, 0.0];
            No : constant N.Real_Array (1 .. 0) := [];
         begin
            Check
              (abs (Kij_Value (Ka, Kb, No, 2, 0, 1, 300.0) - 0.13) < 1.0E-12);
            Check (Kij_Value (Ka, Kb, No, 2, 2, 0, 300.0) = 0.0);
            Check (Kij_Value (No, No, No, 2, 0, 1, 300.0) = 0.0);
         end;
         Check (Rv.A = P.A * 1.0E5 / (Rt * Rt) and Rv.B = P.B * 1.0E5 / Rt);
      end Mix_Properties;
      procedure Pure_Properties;
      procedure Pure_Properties is
         Cs   : aliased constant N.Component_Array :=
           [(190.6, 4.6E6, 0.011), (190.6, 4.6E6, 0.011)];
         One  : aliased constant N.Component_Array := [Cs (1)];
         W, D : Vec (1 .. 6) := [others => 0.0];
         B    : constant Mix := Build (Cs'Unchecked_Access, Pr78);
         P    : constant Par :=
           Params (Build (One'Unchecked_Access, Pr78), [2.0], 300.0, W);
         Twin : constant Par := Params (B, [0.3, 0.7], 300.0, W);
         D2   : constant Scalar := Second (B, [0.3, 0.7], 300.0, D);
      begin
         Check (Near (P.A, E.Pure_A (Pr78, Cs (1), 300.0).Value));
         Check (Near (P.Da_Dt, E.Pure_Da_Dt (Pr78, Cs (1), 300.0).Value));
         Check (P.B = E.Pure_B (Pr78, Cs (1)).Value);
         Check (Near (Twin.A, P.A));
         Check (D2.Kind = Success);
         Check (D (3 .. 4) = W (3 .. 4));
         Check (D (3) < 0.0);
         Check
           (Second
              (Build (Cs'Unchecked_Access, Van_Der_Waals),
               [0.3, 0.7],
               300.0,
               D)
              .Value
            = 0.0);
      end Pure_Properties;
   begin
      New_Root_Properties;
      Small_Roots;
      Phase_Properties (2);
      Phase_Properties (4);
      Error_Properties;
      Root_Input_Checks;
      Volume_Input_Checks;
      New_Replay (0, "z_roots", 358, 10, 348);
      New_Replay (1, "z_phase", 462, 9, 453);
      New_Replay (2, "residual_enthalpy", 85, 17, 68);
      New_Replay (3, "residual_entropy", 85, 17, 68);
      New_Replay (4, "residual_gibbs", 85, 17, 68);
      New_Replay (5, "pressure", 200, 12, 188);
      New_Replay (6, "translated_volume", 13, 5, 8);
      New_Replay (7, "ln_phi_shift", 25, 13, 12);
      Replay (4, "omega_a", 4, 0, 4);
      Replay (5, "omega_b", 4, 0, 4);
      Replay (6, "m_factor", 43, 3, 40);
      Replay (7, "alpha", 104, 20, 84);
      Replay (8, "pure_a", 126, 18, 108);
      Replay (9, "pure_da_dt", 126, 18, 108);
      Replay (10, "pure_b", 49, 13, 36);
      Replay (0, "mixture_params", 515, 11, 504);
      Replay (2, "rachford_rice", 10, 3, 7);
      Replay (3, "phase_compositions", 145, 7, 138);
      Second_Replay;
      Check_Properties;
      Check_Errors;
      Check_Derivative;
      Balance;
      Root_Properties;
      Mix_Properties;
      Mixing_Input_Checks;
      Interaction_Rules;
      Input_Properties;
      Extreme_K;
      Feed_And_K_Checks;
      Pure_Properties;
   end Run;
   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Long_Float);
   begin
      Check ("tests/fixtures/values.tsv", "tests/data/mixing_d2a.tsv");
   end Replay_F64;
   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Float);
   begin
      Check ("tests/fixtures/values_f32.tsv", "tests/data/mixing_d2a_f32.tsv");
   end Replay_F32;
end Mixing_Rr_Tests;
