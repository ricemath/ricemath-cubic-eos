generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Cubic_Eos.Wilson with SPARK_Mode => Off is
   --  SPARK_Mode is Off: the formulas use float arithmetic and exp, ln.
   --  K = (pc/p) exp(e), e = 5.373 (1 + omega) (1 - tc/t); dimensionless,
   --  tc and t in K, pc and p in Pa. Invalid_Input checks tc, pc, omega,
   --  t, p in order. No_Value: K not finite.
   function Wilson_K (Comp : N.Component; T, P : Real) return N.Scalar_Result;
   --  ln K = ln(pc/p) + e; dimensionless. Errors as Wilson_K.
   function Wilson_Ln_K
     (Comp : N.Component; T, P : Real) return N.Scalar_Result;
   --  p = pc exp(e), the pressure in Pa where K is 1. Invalid_Input checks
   --  tc, pc, omega, t in order. No_Value: p not finite.
   function Wilson_Pressure
     (Comp : N.Component; T : Real) return N.Scalar_Result;
   --  Wilson bubble temperature in K at p Pa: the root of ln(sum(x K)) = 0
   --  for the normalized liquid amounts x. Invalid_Input checks each
   --  component, x, then p in order. No_Value: no finite positive
   --  temperature. No_Convergence: 100 solver steps used.
   function Wilson_Bubble_Temperature
     (Comps : N.Component_Array; X : N.Real_Array; P : Real)
      return N.Scalar_Result;
   --  Dew temperature in K, the root of ln(sum(y / K)) = 0 for vapor
   --  amounts y. Checks and errors as Wilson_Bubble_Temperature.
   function Wilson_Dew_Temperature
     (Comps : N.Component_Array; Y : N.Real_Array; P : Real)
      return N.Scalar_Result;
   --  Wilson bubble pressure in Pa: the mean of the pure Wilson pressures
   --  weighted by the normalized liquid amounts X. Invalid_Input checks each
   --  component, x, then t in order. No_Value: p not finite.
   function Wilson_Bubble_Pressure
     (Comps : N.Component_Array; X : N.Real_Array; T : Real)
      return N.Scalar_Result;
   --  Wilson dew pressure in Pa: the harmonic mean weighted by the vapor
   --  amounts Y. Checks and errors as Wilson_Bubble_Pressure (name y).
   function Wilson_Dew_Pressure
     (Comps : N.Component_Array; Y : N.Real_Array; T : Real)
      return N.Scalar_Result;
   --  Vapor fraction v from Wilson K values and Rachford-Rice; K receives
   --  one K value per component (K needs at least that many entries).
   --  Invalid_Input checks comps, z, t, p, k in order; errors of Wilson_K
   --  and Rachford_Rice pass through. v may be outside 0 .. 1.
   function Wilson_Vapor_Fraction
     (Comps : N.Component_Array;
      Z     : N.Real_Array;
      T, P  : Real;
      K     : in out N.Real_Array) return N.Scalar_Result;
   --  As Wilson_Vapor_Fraction, and X and Y receive the liquid and vapor
   --  compositions. Invalid_Input checks comps, z, t, p, k, x, y in order.
   function Wilson_Flash
     (Comps   : N.Component_Array;
      Z       : N.Real_Array;
      T, P    : Real;
      K, X, Y : in out N.Real_Array) return N.Scalar_Result;
end Ricemath_Cubic_Eos.Wilson;
