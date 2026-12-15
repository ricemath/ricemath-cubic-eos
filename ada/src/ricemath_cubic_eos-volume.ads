generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Cubic_Eos.Volume with SPARK_Mode => Off is
   --  SPARK_Mode is Off: pressure and shifts use float arithmetic.
   --  P = RT/(v-b)-a/((v+d1*b)(v+d2*b)); Pa, T K, v m^3/mol.
   --  Invalid_Input checks x, positive finite t, v, work>=3*n,
   --  mixture parameters, then v>b. No_Value means nonfinite output.
   function Pressure
     (Mix  : N.Mixture;
      X    : N.Real_Array;
      T, V : Real;
      Work : in out N.Real_Array) return N.Scalar_Result;
   --  v-sum (xi/sum x)*ci; m^3/mol. Either sign is accepted.
   --  Invalid_Input checks x, matching finite c, finite v in order.
   --  No_Value means nonfinite output.
   function Translated_Volume
     (X, C : N.Real_Array; V : Real) return N.Scalar_Result;
   --  -(c*p)/(R*t); dimensionless, c m^3/mol, T K, P Pa.
   --  Invalid_Input checks finite c, positive finite t, p in order.
   --  No_Value means nonfinite output.
   function Ln_Phi_Shift (C, T, P : Real) return N.Scalar_Result;
end Ricemath_Cubic_Eos.Volume;
