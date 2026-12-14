--  IEEE arithmetic is outside the SPARK proof subset for this port.

package body Ricemath_Cubic_Eos.Float_Helpers
  with SPARK_Mode => Off
is
   function From_F64 (Value : Long_Float) return Real
   is (Real'Machine (Real (Value)));
   function To_F64 (Value : Real) return Long_Float
   is (Long_Float (Value));
   function Abs_Value (Value : Real) return Real
   is (abs Value);
   function Is_Finite (Value : Real) return Boolean
   is (Value >= -Max and Value <= Max);
end Ricemath_Cubic_Eos.Float_Helpers;
