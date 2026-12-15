with AUnit.Assertions;
with Fixture_Reader;
with Replay_Helper;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Rachford_Rice;
with Ricemath_Cubic_Eos.Float_Ops;

package body Mixing_Rr_Tests is
   use AUnit.Assertions;
   use Ricemath_Cubic_Eos;
   generic
      type Real is digits <>;
   procedure Run (Path, Second_Path : String);
   procedure Run (Path, Second_Path : String) is
      package N is new Numerics (Real);
      use type N.Component_Array, N.Real_Array;
      package M is new Mixing (Real, N);
      package E is new Eos (Real, N);
      package Q is new Rachford_Rice (Real, N);
      package Ops is new Float_Ops (Real);
      package R is new Replay_Helper (Real, Ops.Epsilon);
      Cases    : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/cases.tsv");
      function Vector (Code : Natural; Name : String) return N.Real_Array;
      function Vector (Code : Natural; Name : String) return N.Real_Array is
         use Fixture_Reader;
         Data  : N.Real_Array (1 .. 64);
         Count : Natural := 0;
      begin
         for Row in 1 .. Row_Count (Cases) loop
            if Natural (Number (Cases, Row, 1)) = Code
              and then Field (Cases, Row, 2) = Name
            then
               declare
                  Text  : constant String := Field (Cases, Row, 3);
                  Start : Positive := Text'First;
               begin
                  if Text = "-" then
                     return [1 .. 0 => 0.0];
                  end if;
                  for I in Text'Range loop
                     if Text (I) = ',' or else I = Text'Last then
                        Count := Count + 1;
                        Data (Count) :=
                          Real
                            (Number
                               (Text
                                  (Start
                                   .. (if Text (I) = ',' then I - 1 else I))));
                        Start := I + 1;
                     end if;
                  end loop;
                  return Data (1 .. Count);
               end;
            end if;
         end loop;
         return [1 .. 0 => 0.0];
      end Vector;
      Selected : Natural := 0;
      function Bad (F : Error) return R.Outcome;
      function Bad (F : Error) return R.Outcome is
         Text : constant String :=
           (if F.Kind = Invalid_Input
            then "InvalidInput:" & F.Name
            else "NoValue");
      begin
         return (Text'Length, 0.0, Text);
      end Bad;
      function Mix_Call (A : R.Real_Array) return R.Outcome;
      function Mix_Call (A : R.Real_Array) return R.Outcome is
         Code : constant Natural := Natural (A (2));
         Tc   : constant N.Real_Array := Vector (Code, "tc");
         Pc   : constant N.Real_Array := Vector (Code, "pc");
         Om   : constant N.Real_Array := Vector (Code, "omega");
         Cs   : aliased N.Component_Array :=
           [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
         Ks   : aliased constant N.Real_Array := Vector (Code, "kij");
         Mix  : N.Mixture;
         F    : constant Error :=
           M.New_Mixture
             (Family'Val (Integer (A (1))),
              Cs'Unchecked_Access,
              Ks'Unchecked_Access,
              Mix);
         X    : constant N.Real_Array := Vector (Code, "x");
         W    : N.Real_Array (1 .. 3 * X'Length) := [others => 0.0];
         I    : constant Natural :=
           (if Selected = 0 then Natural (A (4)) else 0);
         P    : N.Mix_Params;
      begin
         if F.Kind /= Success then
            return Bad (F);
         elsif Selected = 1 then
            declare
               D : constant N.Scalar_Result :=
                 M.Mixture_D2a_Dt2 (Mix, X, A (3), W);
            begin
               return
                 (if D.Kind = Success
                  then (0, D.Value, "")
                  else Bad (D.Fault));
            end;
         end if;
         declare
            Fault : constant Error := M.Mixture_Params (Mix, X, A (3), W, P);
         begin
            return
              (if Fault.Kind /= Success
               then Bad (Fault)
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
      function Call (A : R.Real_Array) return R.Outcome;
      function Call (A : R.Real_Array) return R.Outcome is
         X    : constant N.Real_Array := Vector (Natural (A (1)), "x");
         K    : constant N.Real_Array := Vector (Natural (A (1)), "k");
         L, V : N.Real_Array (1 .. X'Length) := [others => 0.0];
      begin
         if Selected < 2 then
            return Mix_Call (A);
         elsif Selected = 2 then
            declare
               F : constant N.Scalar_Result := Q.Rachford_Rice (X, K);
            begin
               return
                 (if F.Kind = Success
                  then (0, F.Value, "")
                  else Bad (F.Fault));
            end;
         end if;
         declare
            F : constant Error := Q.Phase_Compositions (X, K, A (2), L, V);
            I : constant Natural := Natural (A (3));
         begin
            return
              (if F.Kind /= Success
               then Bad (F)
               else
                 (0,
                  (if I < X'Length then L (I + 1) else V (I - X'Length + 1)),
                  ""));
         end;
      end Call;
      procedure Replay
        (Id : Natural; Name : String; Rows, Errors, Xs : Natural);
      procedure Replay
        (Id : Natural; Name : String; Rows, Errors, Xs : Natural)
      is
         T : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      begin
         Selected := Id;
         declare
            Got : constant R.Report := R.Replay (T, Name, Call'Access);
         begin
            Assert
              (Got.Failures = 0,
               Path & " " & Name & " fault at" & Got.First_Fault'Image);
            Assert
              (Got.Rows = Rows and Got.Error_Rows = Errors and Got.X_Rows = Xs,
               Name & " coverage");
         end;
      end Replay;
      procedure Second_Replay;
      procedure Second_Replay is
         use Fixture_Reader;
         T              : constant Table := Read (Second_Path);
         Values, Errors : Natural := 0;
      begin
         Selected := 1;
         for Row in 1 .. Row_Count (T) loop
            declare
               A    : constant R.Real_Array :=
                 [Real (Number (T, Row, 2)),
                  Real (Number (T, Row, 3)),
                  Real (Number (T, Row, 4))];
               Got  : constant R.Outcome := Call (A);
               Want : constant String := Field (T, Row, 5);
            begin
               if Got.Error_Length > 0 then
                  Assert (Got.Error = Want, "second derivative error");
                  Errors := Errors + 1;
               else
                  Assert
                    (abs (Long_Float (Got.Value) - Number (Want))
                     <= Number (T, Row, 7)
                        * Long_Float (Ops.Epsilon)
                        * Number (T, Row, 6),
                     "second derivative bound");
                  Values := Values + 1;
               end if;
            end;
         end loop;
         Assert (Values = 160 and Errors = 5, "second derivative coverage");
      end Second_Replay;
      function Build
        (C : N.Component_View; F : Family; K : N.Real_View := null)
         return N.Mixture;
      function Build
        (C : N.Component_View; F : Family; K : N.Real_View := null)
         return N.Mixture
      is
         Mix   : N.Mixture;
         Fault : constant Error := M.New_Mixture (F, C, K, Mix);
      begin
         Assert (Fault.Kind = Success, "valid mixture");
         return Mix;
      end Build;
      function Params
        (Mix : N.Mixture; X : N.Real_Array; T : Real; W : in out N.Real_Array)
         return N.Mix_Params;
      function Params
        (Mix : N.Mixture; X : N.Real_Array; T : Real; W : in out N.Real_Array)
         return N.Mix_Params
      is
         P : N.Mix_Params;
         F : constant Error := M.Mixture_Params (Mix, X, T, W, P);
      begin
         Assert (F.Kind = Success, "valid parameters");
         return P;
      end Params;
      function Near (A, B : Real; Bound : Real := 64.0) return Boolean
      is (abs (A - B) <= Bound * Ops.Epsilon * Real'Max (1.0, abs B));
      procedure Root_Properties;
      procedure Root_Properties is
         L, V : N.Real_Array (7 .. 10) := [others => 7.0];
         Z    : constant N.Real_Array := [0.5, 0.5, 0.0];
         K    : constant N.Real_Array := [2.0, 0.5, 3.0];
         F    : constant Error := Q.Phase_Compositions (Z, K, -0.5, L, V);
      begin
         Assert
           (F.Kind = Success
            and L (9) = 0.0
            and V (9) = 0.0
            and L (10) = 7.0
            and V (10) = 7.0,
            "zero feed and tails");
         Assert
           (Q.Rachford_Rice (Z, K).Value
            = Q.Rachford_Rice ([2.0, 2.0, 0.0], K).Value,
            "feed scale");
         Assert
           (Q.Rachford_Rice ([0.5, 0.5], [1.2, 0.1]).Value < 0.0
            and Q.Rachford_Rice ([0.5, 0.5], [1.0 / 1.2, 10.0]).Value > 1.0,
            "unconstrained roots");
         for Pair in 1 .. 3 loop
            declare
               Ks  : constant N.Real_Array :=
                 (case Pair is
                    when 1      => [2.0, 0.5],
                    when 2      => [10.0, 0.1],
                    when others => [1.5, 0.2]);
               Inv : constant N.Real_Array := [for Ki of Ks => 1.0 / Ki];
            begin
               Assert
                 (Near
                    (Q.Rachford_Rice ([0.5, 0.5], Inv).Value,
                     1.0 - Q.Rachford_Rice ([0.5, 0.5], Ks).Value),
                  "reciprocal K");
            end;
         end loop;
         for Code in 20 .. 26 loop
            declare
               X             : constant N.Real_Array := Vector (Code, "x");
               Ks            : constant N.Real_Array := Vector (Code, "k");
               Beta          : constant Real := Q.Rachford_Rice (X, Ks).Value;
               A, B          : N.Real_Array (1 .. X'Length) := [others => 0.0];
               Total, Sa, Sb : Real := 0.0;
               Fault         : constant Error :=
                 Q.Phase_Compositions (X, Ks, Beta, A, B);
            begin
               Assert (Fault.Kind = Success, "phase success");
               for Xi of X loop
                  Total := Total + Xi;
               end loop;
               for I in A'Range loop
                  Assert
                    (Near ((1.0 - Beta) * A (I) + Beta * B (I), X (I) / Total),
                     "material balance");
                  Sa := Sa + A (I);
                  Sb := Sb + B (I);
               end loop;
               Assert (Near (Sa, 1.0) and Near (Sb, 1.0), "phase sums");
            end;
         end loop;
      end Root_Properties;
      procedure Input_Properties;
      procedure Input_Properties is
         Nan  : constant Real := Real (Fixture_Reader.Number ("nan"));
         L, V : N.Real_Array (1 .. 2) := [others => 7.0];
         Z    : constant N.Real_Array := [0.5, 0.5];
         K    : constant N.Real_Array := [2.0, 0.5];
      begin
         for Id in 1 .. 5 loop
            declare
               Beta : constant Real :=
                 (case Id is
                    when 1      => Nan,
                    when 5      => -1.0,
                    when others => 2.0);
               Nx   : constant Natural :=
                 (if Id = 1 then 0 elsif Id = 2 then 1 else 2);
               Ny   : constant Natural :=
                 (if Id < 3 then 0 elsif Id = 3 then 1 else 2);
               F    : constant Error :=
                 Q.Phase_Compositions (Z, K, Beta, L (1 .. Nx), V (1 .. Ny));
               Name : constant String :=
                 (case Id is
                    when 2      => "x",
                    when 3      => "y",
                    when others => "v");
            begin
               Assert
                 (F.Kind = Invalid_Input and then F.Name = Name,
                  "phase error order");
               Assert (L = [7.0, 7.0] and V = L, "errors leave outputs");
            end;
         end loop;
         Assert
           (Q.Rachford_Rice ([1.0, 0.0], K).Fault.Name = "k",
            "zero feed does not straddle");
         for Id in 1 .. 4 loop
            declare
               Ks : constant N.Real_Array :=
                 (case Id is
                    when 1      => [2.0],
                    when 2      => [Nan, 0.5],
                    when 3      => [0.0, 0.5],
                    when others => [2.0, 3.0]);
               F  : constant N.Scalar_Result := Q.Rachford_Rice (Z, Ks);
            begin
               Assert (F.Fault.Name = "k", "K rules");
            end;
         end loop;
      end Input_Properties;
      procedure Pure_Properties;
      procedure Pure_Properties is
         Cs   : aliased constant N.Component_Array :=
           [(190.6, 4.6E6, 0.011), (190.6, 4.6E6, 0.011)];
         One  : aliased constant N.Component_Array := [Cs (1)];
         W, D : N.Real_Array (1 .. 6) := [others => 0.0];
         B    : constant N.Mixture := Build (Cs'Unchecked_Access, Pr78);
         P    : constant N.Mix_Params :=
           Params (Build (One'Unchecked_Access, Pr78), [2.0], 300.0, W);
         Twin : constant N.Mix_Params := Params (B, [0.3, 0.7], 300.0, W);
         D2   : constant N.Scalar_Result :=
           M.Mixture_D2a_Dt2 (B, [0.3, 0.7], 300.0, D);
      begin
         Assert
           (Near (P.A, E.Pure_A (Pr78, Cs (1), 300.0).Value)
            and Near (P.Da_Dt, E.Pure_Da_Dt (Pr78, Cs (1), 300.0).Value)
            and P.B = E.Pure_B (Pr78, Cs (1)).Value
            and Near (Twin.A, P.A),
            "pure and split limits");
         Assert
           (D2.Kind = Success and D (3 .. 4) = W (3 .. 4) and D (3) < 0.0,
            "scratch derivative sign and bits");
         Assert
           (M.Mixture_D2a_Dt2
              (Build (Cs'Unchecked_Access, Van_Der_Waals),
               [0.3, 0.7],
               300.0,
               D)
              .Value
            = 0.0,
            "vdw derivative");
      end Pure_Properties;
      procedure Mix_Properties;
      procedure Mix_Properties is
         Cs       : aliased constant N.Component_Array :=
           [(190.6, 4.6E6, 0.011), (425.1, 3.8E6, 0.2)];
         Swap     : aliased constant N.Component_Array := [Cs (2), Cs (1)];
         Ks       : aliased constant N.Real_Array := [0.0, 0.1, 0.1, 0.0];
         B        : constant M.Mixture_Result :=
           M.New_Mixture (Pr, Cs'Unchecked_Access, Ks'Unchecked_Access);
         Rev      : constant M.Mixture_Result :=
           M.New_Mixture (Pr, Swap'Unchecked_Access, Ks'Unchecked_Access);
         W, D     : N.Real_Array (5 .. 10) := [others => 0.0];
         P        : constant N.Mix_Params := Params (B, [0.3, 0.7], 300.0, W);
         Scaled   : constant N.Mix_Params := Params (B, [1.2, 2.8], 300.0, D);
         Reversed : constant N.Mix_Params :=
           Params (Rev, [0.7, 0.3], 300.0, D);
         D2       : constant N.Scalar_Result :=
           M.Mixture_D2a_Dt2 (B, [0.3, 0.7], 300.0, D);
         Before   : constant N.Mix_Params := Params (B, [0.3, 0.7], 299.0, D);
         After    : constant N.Mix_Params := Params (B, [0.3, 0.7], 301.0, D);
      begin
         Assert
           (Near (P.A, Scaled.A)
            and Near (P.B, Scaled.B)
            and Near (P.A, Reversed.A)
            and Near (P.Da_Dt, Reversed.Da_Dt),
            "scale and order");
         Assert (Near (0.3 * W (9) + 0.7 * W (10), P.A), "work sum");
         Assert
           (D2.Kind = Success
            and abs (D2.Value - (After.Da_Dt - Before.Da_Dt) / 2.0) < 1.0E-9,
            "central derivative");
         Assert
           (M.Model (B) = Pr and M.Count (B) = 2 and M.Components (B).all = Cs,
            "accessors");
         Assert
           (M.Kij (B, 0, 2) = 0.1 and M.Kij (B, 9, 0) = 0.0,
            "flat kij offsets");
         declare
            Rv : constant N.Reduced := M.Reduced (P, 300.0, 1.0E5);
            Rt : constant Real := N.Gas_Constant * 300.0;
         begin
            Assert
              (Rv.A = P.A * 1.0E5 / (Rt * Rt) and Rv.B = P.B * 1.0E5 / Rt,
               "reduced formula");
         end;
         declare
            Dummy : N.Mix_Params;
            F     : constant Error :=
              M.Mixture_Params (B, [0.5, 0.5], 300.0, D (5 .. 9), Dummy);
            G     : constant N.Scalar_Result :=
              M.Mixture_D2a_Dt2 (B, [0.5, 0.5], 300.0, D (5 .. 9));
         begin
            Assert
              (F.Name = "work" and G.Fault.Name = "work", "short scratch");
         end;
      end Mix_Properties;
   begin
      Replay (0, "mixture_params", 515, 11, 504);
      Replay (2, "rachford_rice", 10, 3, 7);
      Replay (3, "phase_compositions", 145, 7, 138);
      Second_Replay;
      Root_Properties;
      Mix_Properties;
      Input_Properties;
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
