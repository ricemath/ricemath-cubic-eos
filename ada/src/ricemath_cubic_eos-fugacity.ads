generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Cubic_Eos.Fugacity with SPARK_Mode => Off is
   --  SPARK_Mode is Off: fugacity uses float arithmetic and library math.
   --  Write dimensionless ln phi_i at any Z > B; T K, P Pa, x amounts.
   --  ln phi_i = (bi*q - ln(Z-B)) - (A/B)*(2*sxa_i/a - bi)*L,
   --  bi = pure_b_i/b, q = B/(Z-B) - A*Z/((Z+d1*B)*(Z+d2*B)).
   --  Use stable EOS logarithms and normalized x.
   --  Invalid_Input checks x, t, p, z, work>=3*n, output>=n in order.
   --  Mixture errors pass through; then Z<=B gives Invalid_Input z.
   --  No_Value: nonfinite mixture parameters or coefficients.
   function Ln_Phi
     (Mix          : N.Mixture;
      X            : N.Real_Array;
      T, P, Z      : Real;
      Work, Output : in out N.Real_Array) return Error;
   --  Michelsen tangent plane distance of the trial amounts W against the
   --  feed Z at T in K and P in Pa; dimensionless. Both use the stable root.
   --  Work needs 5*n entries. Invalid_Input checks z, w, t, p, work in
   --  order. No_Value: a trial amount > 0 where the feed is 0, or a result
   --  that is not finite.
   function Tangent_Plane_Distance
     (Mix  : N.Mixture;
      Z, W : N.Real_Array;
      T, P : Real;
      Work : in out N.Real_Array) return N.Scalar_Result;
   --  Stability test of the feed Z: the lowest trial value tm from a vapor
   --  like and a liquid like start (0 for the trivial solution). Output
   --  (n entries) receives the trial composition. Work needs 6*n entries.
   --  Invalid_Input checks z, t, p, work, out in order. No_Convergence:
   --  500 steps used. No_Value: a result is not finite.
   function Stability_Test
     (Mix    : N.Mixture;
      Z      : N.Real_Array;
      T, P   : Real;
      Work   : in out N.Real_Array;
      Output : in out N.Real_Array) return N.Scalar_Result;
   --  Saturation pressure in Pa of a pure fluid at T in K, from equal
   --  fugacity of liquid and vapor. Invalid_Input checks tc, pc, omega, t.
   --  No_Value: t >= tc, no finite parameters, or no two roots.
   --  No_Convergence: 100 steps used.
   function Saturation_Pressure
     (Model : Family; Comp : N.Component; T : Real) return N.Scalar_Result;
   --  Liquid and vapor Z at saturation at T in K; errors as
   --  Saturation_Pressure. Liquid and Vapor are 0.0 on an error.
   function Saturation_Z
     (Model         : Family;
      Comp          : N.Component;
      T             : Real;
      Liquid, Vapor : out Real) return Error;
   --  Saturation temperature in K at P in Pa. Invalid_Input checks tc, pc,
   --  omega, p. No_Value: p >= pc. No_Convergence: 100 steps used.
   function Saturation_Temperature
     (Model : Family; Comp : N.Component; P : Real) return N.Scalar_Result;
   --  Bubble pressure in Pa at T in K for the liquid amounts X; Y (n entries)
   --  receives the normalized incipient vapor. Work needs Saturation_Work*n
   --  entries. Wilson start, 500 substitutions; sum and ln K residuals stop at
   --  64 eps, with an equal-fugacity check. Invalid_Input checks x, t, work,
   --  y in order; mixture errors pass through. No_Value: nonfinite result,
   --  trivial K for a mixture, or t >= tc for one component.
   --  No_Convergence: 500 steps used.
   function Bubble_Pressure
     (Mix  : N.Mixture;
      X    : N.Real_Array;
      T    : Real;
      Work : in out N.Real_Array;
      Y    : in out N.Real_Array) return N.Scalar_Result;
   --  Dew pressure in Pa for the vapor amounts Y; X receives the normalized
   --  incipient liquid. Mirrors Bubble_Pressure with 1/K; the checks name
   --  y, t, work, x in order.
   function Dew_Pressure
     (Mix  : N.Mixture;
      Y    : N.Real_Array;
      T    : Real;
      Work : in out N.Real_Array;
      X    : in out N.Real_Array) return N.Scalar_Result;
end Ricemath_Cubic_Eos.Fugacity;
