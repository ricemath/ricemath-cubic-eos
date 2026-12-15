with Ada.Characters.Handling;
with AUnit.Assertions;
with GNAT.Source_Info;
with Fixture_Reader;
with Replay_Helper;
with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Float_Ops;

package body Eos_Tests is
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

   type Function_Id is
     (Omega_A, Omega_B, M_Factor, Alpha, Pure_A, Pure_Da_Dt, Pure_B);
   type Counts is array (Function_Id) of Natural;
   Rows   : constant Counts := [4, 4, 43, 104, 126, 126, 49];
   Errors : constant Counts := [0, 0, 3, 20, 18, 18, 13];
   X_Rows : constant Counts := [4, 4, 40, 84, 108, 108, 36];

   generic
      type Real is digits <>;
   procedure Replay_All (Path : String);
   procedure Replay_All (Path : String) is
      package N is new Numerics (Real);
      package E is new Eos (Real, N);
      subtype Scalar is N.Scalar_Result;
      package Ops is new Float_Ops (Real);
      package R is new Replay_Helper (Real, Ops.Epsilon);
      Selected : Function_Id := Omega_A;
      T        : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);

      function Call (Args : R.Real_Array) return R.Outcome;
      function Call (Args : R.Real_Array) return R.Outcome is
         F : constant Family := Family'Val (Integer (Args (1)));
         function Evaluate return Scalar;
         function Evaluate return Scalar is
         begin
            case Selected is
               when Omega_A  =>
                  return (Success, 0, 0, E.Omega_A (F));

               when Omega_B  =>
                  return (Success, 0, 0, E.Omega_B (F));

               when M_Factor =>
                  return E.M_Factor (F, Args (2));

               when Alpha    =>
                  return E.Alpha (F, Args (2), Args (3));

               when others   =>
                  declare
                     C : constant N.Component :=
                       (Args (2), Args (3), Args (4));
                  begin
                     case Selected is
                        when Pure_A     =>
                           return E.Pure_A (F, C, Args (5));

                        when Pure_Da_Dt =>
                           return E.Pure_Da_Dt (F, C, Args (5));

                        when others     =>
                           return E.Pure_B (F, C);
                     end case;
                  end;
            end case;
         end Evaluate;
         V : constant Scalar := Evaluate;
      begin
         if V.Kind = Success then
            return (0, V.Value, "");
         elsif V.Kind = Invalid_Input then
            declare
               Text : constant String := "InvalidInput:" & V.Fault.Name;
            begin
               return (Text'Length, 0.0, Text);
            end;
         end if;
         return (7, 0.0, "NoValue");
      end Call;
   begin
      for Id in Function_Id loop
         Selected := Id;
         declare
            Name : constant String :=
              Ada.Characters.Handling.To_Lower (Function_Id'Image (Id));
            Got  : constant R.Report := R.Replay (T, Name, Call'Access);
         begin
            Check (Got.Failures = 0);
            Check
              (Got.Rows = Rows (Id)
               and Got.Error_Rows = Errors (Id)
               and Got.X_Rows = X_Rows (Id));
         end;
      end loop;
   end Replay_All;

   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Run is new Replay_All (Long_Float);
   begin
      Run ("tests/fixtures/values.tsv");
   end Replay_F64;

   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Run is new Replay_All (Float);
   begin
      Run ("tests/fixtures/values_f32.tsv");
   end Replay_F32;

   generic
      type Real is digits <>;
   procedure Check_Properties;
   procedure Check_Properties is
      package N is new Numerics (Real);
      package E is new Eos (Real, N);
      subtype Scalar is N.Scalar_Result;
      package Ops is new Float_Ops (Real);
      C   : constant N.Component := (369.89, 4.2512E6, 0.1521);
      Eps : constant Real := Ops.Epsilon;
      function Val (V : Scalar) return Real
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
      Check
        (Val (E.M_Factor (Pr78, 0.491)) = Val (E.M_Factor (Pr, 0.491))
         and Val (E.M_Factor (Pr78, 0.8)) > Val (E.M_Factor (Pr, 0.8)));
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
      Check
        (E.Omega_B (Van_Der_Waals) = 0.125
         and E.Omega_A (Pr) = E.Omega_A (Pr78));
      Check (abs (E.Ln_Z_Minus_B (R, Z) - Ops.Ln (Z - R.B)) <= 4.0 * Eps);
      Check
        (Near
           (E.Log_Term (R, Pr, Z),
            Ops.Ln ((Z + D.D1 * R.B) / (Z + D.D2 * R.B)) / (D.D1 - D.D2),
            512.0));
      Check
        (E.Log_Term ((0.0, 0.25), Van_Der_Waals, 0.5) = 0.5
         and E.Log_Term ((0.0, 0.25), Srk, 0.5) = Ops.Ln_1p (0.5)
         and E.Ln_Z_Minus_B ((0.0, 0.25), 3.25) = Ops.Ln (3.0));
   end Check_Properties;

   generic
      type Real is digits <>;
   procedure Check_Errors;
   procedure Check_Errors is
      package N is new Numerics (Real);
      package E is new Eos (Real, N);
      subtype Scalar is N.Scalar_Result;
      C               : constant N.Component := (369.89, 4.2512E6, 0.1521);
      procedure Bad (V : Scalar; Name, Reason : String);
      procedure Bad (V : Scalar; Name, Reason : String) is
      begin
         Check
           (V.Kind = Invalid_Input
            and then V.Fault.Name = Name
            and then V.Fault.Reason = Reason);
      end Bad;
      Positive_Reason : constant String := "must be finite and greater than 0";
      Omega_Reason    : constant String := "must be finite and in [-1, 3]";
      Root_Reason     : constant String :=
        "1 + m (1 - sqrt(T / Tc)) must be > 0 "
        & "(far above the critical temperature)";
      Inf             : constant Real := Real (Fixture_Reader.Number ("inf"));
      Nan             : constant Real := Real (Fixture_Reader.Number ("nan"));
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
      Bad (E.Pure_Da_Dt (Pr, (0.0, -1.0, 4.0), -1.0), "tc", Positive_Reason);
      Bad (E.Pure_B (Pr, (C.Tc, C.Pc, Nan)), "omega", Omega_Reason);
      declare
         Big : constant Real := Real'Last;
         V   : constant Scalar := E.Pure_B (Pr, (Big, 0.1, 0.0));
         A   : constant Scalar :=
           E.Pure_A (Van_Der_Waals, (Big, 1.0, 0.0), 1.0);
      begin
         Check
           (V.Kind = No_Value
            and then V.Fault.Reason
                     = "the result is not a finite value of the type");
         Check (A.Kind = No_Value);
      end;
   end Check_Errors;

   generic
      type Real is digits <>;
   procedure Check_Derivative;
   procedure Check_Derivative is
      package N is new Numerics (Real);
      package E is new Eos (Real, N);
      subtype Scalar is N.Scalar_Result;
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
                 (E.Pure_A (F, C, T + H).Value - E.Pure_A (F, C, T - H).Value)
                 / (2.0 * H);
            begin
               Check (abs (D - Fd) <= Tol * abs D);
               if F = Van_Der_Waals then
                  Check
                    (D = 0.0
                     and E.Pure_A (F, C, T).Value
                         = E.Pure_A (F, C, 1.0).Value);
               end if;
            end;
         end loop;
      end loop;
   end Check_Derivative;

   procedure Properties (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure P32 is new Check_Properties (Float);
      procedure P64 is new Check_Properties (Long_Float);
      procedure E32 is new Check_Errors (Float);
      procedure E64 is new Check_Errors (Long_Float);
      procedure D32 is new Check_Derivative (Float);
      procedure D64 is new Check_Derivative (Long_Float);
   begin
      P32;
      P64;
      E32;
      E64;
      D32;
      D64;
   end Properties;
end Eos_Tests;
