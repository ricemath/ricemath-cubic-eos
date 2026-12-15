with Ricemath_Cubic_Eos.Float_Ops;

generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Cubic_Eos.Eos with SPARK_Mode => Off is
   --  SPARK_Mode is Off: EOS formulas use float arithmetic and library math.
   --  Instantiate with Float and Float_32, or Long_Float and Float_64.
   type Delta_Pair is record
      D1, D2 : Real;
   end record;
   --  Dimensionless d1, d2 in (v + d1 b)(v + d2 b); no errors.
   function Deltas (Model : Family) return Delta_Pair;
   --  Dimensionless d1 - d2, rounded from its own f64 constant; no errors.
   function Delta_Diff (Model : Family) return Real;
   --  Dimensionless Omega_a in ac = Omega_a (R Tc)^2 / Pc; no errors.
   function Omega_A (Model : Family) return Real;
   --  Dimensionless Omega_b in b = Omega_b R Tc / Pc; no errors.
   function Omega_B (Model : Family) return Real;
   --  Dimensionless Horner m(omega), in f64 with one rounding to Real:
   --  SRK: (-0.176 w + 1.574) w + 0.480;
   --  PR: (-0.26992 w + 1.54226) w + 0.37464;
   --  PR78 above 0.491: ((0.016666 w - 0.164423) w + 1.48503) w
   --  + 0.379642; van der Waals: 0. Invalid_Input names omega when
   --  nonfinite or outside [-1, 3], including for van der Waals.
   function M_Factor (Model : Family; Omega : Real) return N.Scalar_Result;
   --  Dimensionless (1 + m (1 - sqrt(Tr)))^2, Tr = T / Tc.
   --  Invalid_Input checks omega, positive finite tr, then root factor (tr).
   function Alpha (Model : Family; Omega, Tr : Real) return N.Scalar_Result;
   --  a = ac (s s), ac = Omega_a (R Tc)(R Tc) / Pc; Pa m^6/mol^2.
   --  Invalid_Input checks tc, pc, omega, t, then s > 0 (t), in order.
   --  Tc and T are finite positive K, Pc finite positive Pa. Nonfinite
   --  results give No_Value. s = 1 + m (1 - sqrt(T / Tc)).
   function Pure_A
     (Model : Family; Comp : N.Component; T : Real) return N.Scalar_Result;
   --  da/dT = -(ac m s) / (Tc sqrt(T / Tc)); Pa m^6/(mol^2 K).
   --  Errors and check order are the same as Pure_A.
   function Pure_Da_Dt
     (Model : Family; Comp : N.Component; T : Real) return N.Scalar_Result;
   --  b = Omega_b R Tc / Pc; m^3/mol. Invalid_Input checks tc, pc,
   --  omega in order, as Pure_A. Nonfinite results give No_Value.
   function Pure_B (Model : Family; Comp : N.Component) return N.Scalar_Result;
   --  L = ln((Z + d1 B)/(Z + d2 B))/(d1 - d2), or B/Z for van der Waals.
   --  Dimensionless; uses ln_1p((d1-d2) B/(Z+d2 B))/(d1-d2).
   --  Unchecked Z > B >= 0; invalid inputs can give NaN or infinity.
   function Log_Term (State : N.Reduced; Model : Family; Z : Real) return Real;
   --  Dimensionless ln(Z-B), using ln_1p((Z-1)-B) when |(Z-1)-B| < 1/2.
   --  Unchecked Z > B >= 0; invalid inputs can give NaN or infinity.
   function Ln_Z_Minus_B (State : N.Reduced; Z : Real) return Real;
   Nonfinite   : constant Error :=
     Failure (No_Value, "the result is not a finite value of the type");
   Root_Reason : constant String :=
     "1 + m (1 - sqrt(T / Tc)) must be > 0 "
     & "(far above the critical temperature)";
   --  Shared port checks. Fractions are dimensionless and normalized by sum.
   --  Invalid_Input names Name for bad length, entries or total.
   function Check_Fractions
     (Name : String; X : N.Real_Array; Count : Natural) return N.Scalar_Result;
   --  Wrap a finite scalar or an error; nonfinite values give No_Value.
   function Value (V : Real) return N.Scalar_Result;
   function From_Error (Fault : Error) return N.Scalar_Result;
   --  Invalid_Input names Name unless V is finite and greater than 0.
   function Check_Positive (Name : String; V : Real) return Error;
   --  Checks tc, pc, omega in order.
   function Check_Component (Comp : N.Component) return Error;
private
   package Ops is new Ricemath_Cubic_Eos.Float_Ops (Real);
end Ricemath_Cubic_Eos.Eos;
