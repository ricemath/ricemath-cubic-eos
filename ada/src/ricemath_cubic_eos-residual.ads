generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Cubic_Eos.Residual with SPARK_Mode => Off is
   --  SPARK_Mode is Off: departures use float arithmetic and library math.
   --  All three functions check x, positive finite t (K), p (Pa), z,
   --  work >= 3*n, mixture parameters, then z > B, in that order.
   --  Invalid_Input names the first bad input; No_Value means nonfinite.
   --  h = RT(Z-1) + ((T da/dT-a)L)/b; J/mol.
   function Residual_Enthalpy
     (Mix     : N.Mixture;
      X       : N.Real_Array;
      T, P, Z : Real;
      Work    : in out N.Real_Array) return N.Scalar_Result;
   --  s = R ln(Z-B) + ((da/dT)L)/b; J/(mol K). Same errors as h.
   function Residual_Entropy
     (Mix     : N.Mixture;
      X       : N.Real_Array;
      T, P, Z : Real;
      Work    : in out N.Real_Array) return N.Scalar_Result;
   --  g = (RT(Z-1)-(a L)/b)-RT ln(Z-B); J/mol. Same errors as h.
   function Residual_Gibbs
     (Mix     : N.Mixture;
      X       : N.Real_Array;
      T, P, Z : Real;
      Work    : in out N.Real_Array) return N.Scalar_Result;
end Ricemath_Cubic_Eos.Residual;
