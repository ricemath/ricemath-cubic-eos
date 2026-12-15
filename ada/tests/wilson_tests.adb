with AUnit.Assertions;
with Fixture_Reader;
with Replay_Helper;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Wilson;

package body Wilson_Tests is
   use Ricemath_Cubic_Eos;
   generic
      type Real is digits <>;
   procedure Run (Path : String);
   procedure Run (Path : String) is
      package N is new Numerics (Real);
      package W is new Wilson (Real, N);
      package Ops is new Float_Ops (Real);
      package R is new Replay_Helper (Real, Ops.Epsilon);
      Which : Natural := 0;
      function Outcome (V : N.Scalar_Result) return R.Outcome;
      function Outcome (V : N.Scalar_Result) return R.Outcome is
         Text : constant String :=
           (case V.Kind is
              when Success        => "",
              when Invalid_Input  => "InvalidInput:" & V.Fault.Name,
              when No_Convergence => "NoConvergence",
              when No_Value       => "NoValue");
      begin
         return
           (Text'Length, (if V.Kind = Success then V.Value else 0.0), Text);
      end Outcome;
      function Call (A : R.Real_Array) return R.Outcome;
      function Call (A : R.Real_Array) return R.Outcome is
         C : constant N.Component := (A (1), A (2), A (3));
      begin
         return
           Outcome
             (case Which is
                when 0      => W.Wilson_K (C, A (4), A (5)),
                when 1      => W.Wilson_Ln_K (C, A (4), A (5)),
                when others => W.Wilson_Pressure (C, A (4)));
      end Call;
      procedure Replay (Id : Natural; Name : String; Rows, Errors : Natural);
      procedure Replay (Id : Natural; Name : String; Rows, Errors : Natural) is
         Got : R.Report;
      begin
         Which := Id;
         Got :=
           R.Replay
             (Fixture_Reader.Read (Path), Name, Call'Unrestricted_Access);
         AUnit.Assertions.Assert
           (Got.Failures = 0,
            Name & " first failed line" & Got.First_Fault'Image);
         AUnit.Assertions.Assert
           (Got.Rows = Rows and Got.Error_Rows = Errors, Name & " row counts");
      end Replay;
      --  Ports of tests/wilson.rs: K = 1 at the Wilson pressure, K = pc/p at tc,
      --  ln K agrees with ln of K, order of checks, overflow.
      procedure Properties;
      procedure Properties is
         use type N.Scalar_Result;
         C    : constant N.Component := (190.564, 4.5992E6, 0.01142);
         Eps  : constant Real := Ops.Epsilon;
         P    : constant N.Scalar_Result := W.Wilson_Pressure (C, 0.6 * C.Tc);
         K    : constant N.Scalar_Result :=
           W.Wilson_K (C, 0.6 * C.Tc, P.Value);
         Lk   : constant N.Scalar_Result :=
           W.Wilson_Ln_K (C, 0.6 * C.Tc, 1.0E5);
         Kk   : constant N.Scalar_Result := W.Wilson_K (C, 0.6 * C.Tc, 1.0E5);
         Bad  : constant N.Component := (0.0, C.Pc, C.Omega);
         Wide : constant N.Component := (C.Tc, C.Pc, 4.0);
         procedure Named (V : N.Scalar_Result; Name : String);
         procedure Named (V : N.Scalar_Result; Name : String) is
         begin
            AUnit.Assertions.Assert
              (V.Kind = Invalid_Input and then V.Fault.Name = Name, Name);
         end Named;
      begin
         AUnit.Assertions.Assert (abs (K.Value - 1.0) <= 64.0 * Eps, "K is 1");
         AUnit.Assertions.Assert
           (abs (Ops.Ln (Kk.Value) - Lk.Value) <= 16.0 * Eps * abs Lk.Value,
            "ln K");
         AUnit.Assertions.Assert
           (W.Wilson_Pressure (C, C.Tc).Value = C.Pc, "pressure at tc");
         AUnit.Assertions.Assert
           (W.Wilson_K (C, C.Tc, 1.0E5).Value = C.Pc / 1.0E5, "K at tc");
         AUnit.Assertions.Assert
           (W.Wilson_Pressure (C, 0.6 * C.Tc).Value
            < W.Wilson_Pressure (C, C.Tc).Value,
            "pressure rises");
         Named (W.Wilson_K (C, 0.0, 1.0E5), "t");
         Named (W.Wilson_Ln_K (C, 0.0, 1.0E5), "t");
         Named (W.Wilson_Pressure (C, 0.0), "t");
         Named (W.Wilson_K (Wide, C.Tc, 1.0E5), "omega");
         Named (W.Wilson_Pressure (Wide, C.Tc), "omega");
         Named (W.Wilson_K (Bad, 0.0, 0.0), "tc");
         Named (W.Wilson_K (C, 0.0, 0.0), "t");
         AUnit.Assertions.Assert
           (W.Wilson_Pressure ((C.Tc, Real'Last, C.Omega), 2.0 * C.Tc).Kind
            = No_Value,
            "overflow");
      end Properties;
   begin
      Replay (0, "wilson_k", 104, 23);
      Replay (1, "wilson_ln_k", 104, 23);
      Replay (2, "wilson_pressure", 54, 18);
      Properties;
   end Run;
   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Long_Float);
   begin
      Check ("tests/fixtures/values.tsv");
   end Replay_F64;
   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Float);
   begin
      Check ("tests/fixtures/values_f32.tsv");
   end Replay_F32;
end Wilson_Tests;
