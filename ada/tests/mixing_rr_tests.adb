with AUnit.Assertions;
with GNAT.Source_Info;
with Fixture_Reader;
with Replay_Helper;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Rachford_Rice;
with Ricemath_Cubic_Eos.Float_Ops;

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
      package Ops is new Float_Ops (Real);
      package R is new Replay_Helper (Real, Ops.Epsilon);
      use Fixture_Reader;
      Cases    : constant Table := Read ("tests/fixtures/cases.tsv");
      function Vector (Code : Natural; Name : String) return Vec;
      function Vector (Code : Natural; Name : String) return Vec is
         Data  : Vec (1 .. 64);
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
      Cs       : aliased constant N.Component_Array :=
        [(190.6, 4.6E6, 0.011), (425.1, 3.8E6, 0.2)];
      Selected : Natural := 0;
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
            return Outcome (Mixture_D2a_Dt2 (Vmix, X, A (3), W));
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
         function Eos_Call return Scalar;
         function Eos_Call return Scalar is
            F : constant Family := Family'Val (Integer (A (1)));
         begin
            case Selected is
               when 4      =>
                  return (Success, 0, 0, E.Omega_A (F));

               when 5      =>
                  return (Success, 0, 0, E.Omega_B (F));

               when 6      =>
                  return E.M_Factor (F, A (2));

               when 7      =>
                  return E.Alpha (F, A (2), A (3));

               when 8      =>
                  return E.Pure_A (F, (A (2), A (3), A (4)), A (5));

               when 9      =>
                  return E.Pure_Da_Dt (F, (A (2), A (3), A (4)), A (5));

               when others =>
                  return E.Pure_B (F, (A (2), A (3), A (4)));
            end case;
         end Eos_Call;
      begin
         if Selected >= 4 then
            return Outcome (Eos_Call);
         end if;
         declare

            X    : constant Vec := Vector (Natural (A (1)), "x");
            K    : constant Vec := Vector (Natural (A (1)), "k");
            L, V : Vec (1 .. X'Length) := [others => 0.0];
         begin
            if Selected = 2 then
               return Outcome (Q.Rachford_Rice (X, K));
            end if;
            declare
               F : constant Error := Q.Phase_Compositions (X, K, A (2), L, V);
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
            Check
              (Got.Failures = 0,
               Path & " " & Name & " fault at" & Got.First_Fault'Image);
            Check
              (Got.Rows = Rows
               and Got.Error_Rows = Errors
               and Got.X_Rows = Xs);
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
         Check (Values = 160 and Errors = 5);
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
      procedure Balance;
      procedure Balance is
      begin
         for Code in 20 .. 26 loop
            declare
               X     : constant Vec := Vector (Code, "x");
               K     : constant Vec := Vector (Code, "k");
               L, V  : Vec (X'Range) := [others => 0.0];
               F     : constant Scalar := Q.Rachford_Rice (X, K);
               Fault : constant Error :=
                 Q.Phase_Compositions (X, K, F.Value, L, V);
               Total : constant Real := X'Reduce ("+", 0.0);
            begin
               Check (Fault.Kind = Success);
               for I in X'Range loop
                  Check
                    (Near
                       ((1.0 - F.Value) * L (I) + F.Value * V (I),
                        X (I) / Total));
               end loop;
               Check
                 (Near (L'Reduce ("+", 0.0), 1.0)
                  and Near (V'Reduce ("+", 0.0), 1.0));
            end;
         end loop;
      end Balance;
      procedure Root_Properties;
      procedure Root_Properties is
         L, V : Vec (7 .. 10) := [others => 7.0];
         Z    : constant Vec := [0.5, 0.5, 0.0];
         K    : constant Vec := [2.0, 0.5, 3.0];
         F    : constant Error := Q.Phase_Compositions (Z, K, -0.5, L, V);
      begin
         Check
           (F.Kind = Success
            and L (9) = 0.0
            and V (9) = 0.0
            and L (10) = 7.0
            and V (10) = 7.0);
         Check
           (Q.Rachford_Rice (Z, K).Value
            = Q.Rachford_Rice ([2.0, 2.0, 0.0], K).Value);
         for Pair in 1 .. 3 loop
            declare
               Ks  : constant Vec :=
                 (case Pair is
                    when 1      => [2.0, 0.5],
                    when 2      => [10.0, 0.1],
                    when others => [1.5, 0.2]);
               Inv : constant Vec := [for Ki of Ks => 1.0 / Ki];
            begin
               Check
                 (Near
                    (Q.Rachford_Rice ([0.5, 0.5], Inv).Value,
                     1.0 - Q.Rachford_Rice ([0.5, 0.5], Ks).Value));
            end;
         end loop;
         Check
           (Q.Rachford_Rice ([0.5, 0.5], [1.2, 0.1]).Value < 0.0
            and Q.Rachford_Rice ([0.5, 0.5], [1.0 / 1.2, 10.0]).Value > 1.0);
      end Root_Properties;
      procedure Input_Properties;
      procedure Input_Properties is
         Nan  : constant Real := Real (Number ("nan"));
         L, V : Vec (1 .. 2) := [others => 7.0];
         Z    : constant Vec := [0.5, 0.5];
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
                 Q.Phase_Compositions
                   (Z, [2.0, 0.5], Beta, L (1 .. Nx), V (1 .. Ny));
            begin
               Check
                 (F.Name
                  = (case Id is
                       when 2      => "x",
                       when 3      => "y",
                       when others => "v"));
               Check (L = [7.0, 7.0] and V = L);
            end;
         end loop;
         Check (Q.Rachford_Rice ([1.0, 0.0], [2.0, 0.5]).Fault.Name = "k");
      end Input_Properties;
      procedure Feed_And_K_Checks is
         Nan            : constant Real := Real (Number ("nan"));
         Inf            : constant Real := Real (Number ("inf"));
         procedure Bad_Feed (Z, K : Vec; Name, Reason : String);
         procedure Bad_Feed (Z, K : Vec; Name, Reason : String) is
            Root : constant Scalar := Q.Rachford_Rice (Z, K);
            L, V : Vec (1 .. Z'Length) := [others => 7.0];
            F    : constant Error := Q.Phase_Compositions (Z, K, Nan, L, V);
         begin
            Check
              (Root.Kind = Invalid_Input
               and then Root.Fault.Name = Name
               and then Root.Fault.Reason = Reason);
            Check
              (F.Kind = Invalid_Input
               and then F.Name = Name
               and then F.Reason = Reason);
            Check
              ((for all Xi of L => Xi = 7.0)
               and (for all Yi of V => Yi = 7.0));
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
         Bad_Feed ([0.5, 0.5], [2.0], "k", "needs one K value per component");
         Bad_Feed ([0.5, 0.5], [2.0, 0.0], "k", Positive_Error);
         Bad_Feed ([0.5, 0.5], [2.0, Inf], "k", Positive_Error);
         Bad_Feed ([0.5, 0.5], [Nan, 0.5], "k", Positive_Error);
         Check
           (Q.Rachford_Rice ([0.5, 0.5], [1.0, 1.0]).Kind = Invalid_Input
            and Q.Rachford_Rice ([0.5, 0.5], [0.2, 0.5]).Kind = Invalid_Input);
      end Feed_And_K_Checks;
      procedure Extreme_K is
         Z    : constant Vec := [0.5, 0.5];
         K    : constant Vec := [Real'Last, 0.5];
         L, V : Vec (1 .. 2) := [others => 7.0];
         F    : constant Error := Q.Phase_Compositions (Z, K, 0.0, L, V);
      begin
         --  Given finite extreme K, when v=0, then denominators equal one.
         Check (F.Kind = Success);
         Check (L = Z and V = [Real'Last * 0.5, 0.25]);
      end Extreme_K;
      procedure Interaction_Rules is
         Nan : constant Real := Real (Number ("nan"));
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
      procedure Mixing_Input_Checks is
         Nan   : constant Real := Real (Number ("nan"));
         B     : constant Mix := Build (Cs'Unchecked_Access, Srk);
         W     : Vec (1 .. 6) := [others => 7.0];
         procedure Bad_Mix (X : Vec; T : Real; Size : Natural; Want : Error);
         procedure Bad_Mix (X : Vec; T : Real; Size : Natural; Want : Error) is
            P : Par;
            F : constant Error := Mixture_Params (B, X, T, W (1 .. Size), P);
            D : constant Scalar := Mixture_D2a_Dt2 (B, X, T, W (1 .. Size));
         begin
            Check
              (Display (F) = Display (Want)
               and then D.Kind = Invalid_Input
               and then Display (D.Fault) = Display (Want));
         end Bad_Mix;
         Bad_X : constant Error :=
           Invalid
             ("x",
              "needs one finite entry >= 0 for each component and a sum > 0");
      begin
         --  Given invalid x, t and work, when evaluated, then x precedes t.
         Bad_Mix ([0.5], Nan, 0, Bad_X);
         Bad_Mix ([0.5, -0.5], 300.0, 6, Bad_X);
         Bad_Mix ([0.0, 0.0], 300.0, 6, Bad_X);
         Bad_Mix ([Nan, 1.0], 300.0, 6, Bad_X);
         Bad_Mix ([Real'Last, Real'Last], 300.0, 6, Bad_X);
         Bad_Mix
           ([0.5, 0.5],
            Nan,
            0,
            Invalid ("t", "must be finite and greater than 0"));
         Bad_Mix
           ([0.5, 0.5], 1.0E6, 5, Invalid ("work", "the slice is too short"));
         Bad_Mix
           ([0.5, 0.5],
            1.0E6,
            6,
            Invalid
              ("t",
               "1 + m (1 - sqrt(T / Tc)) must be > 0 "
               & "(far above the critical temperature)"));
         Check ((for all Xi of W => Xi = 7.0));
      end Mixing_Input_Checks;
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
         D2    : constant Scalar := Mixture_D2a_Dt2 (B, [0.3, 0.7], 300.0, D);
         D4    : constant Scalar := Mixture_D2a_Dt2 (B, [1.2, 2.8], 300.0, D);
         Low   : constant Par := Params (B, [0.3, 0.7], 299.0, D);
         High  : constant Par := Params (B, [0.3, 0.7], 301.0, D);
         Dummy : Par;
         F     : constant Error :=
           Mixture_Params (B, [0.3, 0.7], 300.0, D (5 .. 9), Dummy);
         Rv    : constant N.Reduced := Reduced (P, 300.0, 1.0E5);
         Rt    : constant Real := N.Gas_Constant * 300.0;
      begin
         Check
           (Near (P.A, P4.A)
            and Near (P.B, P4.B)
            and Near (P.A, Prv.A)
            and Near (P.Da_Dt, Prv.Da_Dt));
         Check (P.A < Zero.A);
         Check (D2.Value = D4.Value);
         Check (Near (0.3 * W (9) + 0.7 * W (10), P.A));
         Check (abs (D2.Value - (High.Da_Dt - Low.Da_Dt) / 2.0) < 1.0E-9);
         Check
           (F.Name = "work"
            and Mixture_D2a_Dt2 (B, [0.3, 0.7], 300.0, D (5 .. 9)).Fault.Name
                = "work");
         Check (Model (B) = Pr and Count (B) = 2 and Components (B).all = Cs);
         Check (Kij (B, 0, 2) = 0.1 and Kij (B, 9, 0) = 0.0);
         Check (Rv.A = P.A * 1.0E5 / (Rt * Rt) and Rv.B = P.B * 1.0E5 / Rt);
      end Mix_Properties;
      procedure Pure_Properties is
         Cs   : aliased constant N.Component_Array :=
           [(190.6, 4.6E6, 0.011), (190.6, 4.6E6, 0.011)];
         One  : aliased constant N.Component_Array := [Cs (1)];
         W, D : Vec (1 .. 6) := [others => 0.0];
         B    : constant Mix := Build (Cs'Unchecked_Access, Pr78);
         P    : constant Par :=
           Params (Build (One'Unchecked_Access, Pr78), [2.0], 300.0, W);
         Twin : constant Par := Params (B, [0.3, 0.7], 300.0, W);
         D2   : constant Scalar := Mixture_D2a_Dt2 (B, [0.3, 0.7], 300.0, D);
      begin
         Check
           (Near (P.A, E.Pure_A (Pr78, Cs (1), 300.0).Value)
            and Near (P.Da_Dt, E.Pure_Da_Dt (Pr78, Cs (1), 300.0).Value)
            and P.B = E.Pure_B (Pr78, Cs (1)).Value
            and Near (Twin.A, P.A));
         Check (D2.Kind = Success and D (3 .. 4) = W (3 .. 4) and D (3) < 0.0);
         Check
           (Mixture_D2a_Dt2
              (Build (Cs'Unchecked_Access, Van_Der_Waals),
               [0.3, 0.7],
               300.0,
               D)
              .Value
            = 0.0);
      end Pure_Properties;
   begin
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
