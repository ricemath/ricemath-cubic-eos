generic
   type Real is digits <>;
   --  IEEE arithmetic is outside the SPARK proof subset for this port.
package Ricemath_Cubic_Eos.Float_Helpers with SPARK_Mode => Off is
   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Two             : constant Real := 2.0;
   Half            : constant Real := 0.5;
   Pi_64           : constant Long_Float := 3.141_592_653_589_793;
   Pi              : constant Real := Real'Machine (Real (Pi_64));
   Epsilon         : constant Real := Real'Model_Epsilon;
   Max             : constant Real := Real'Last;
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

   function From_F64 (Value : Long_Float) return Real;
   function To_F64 (Value : Real) return Long_Float;
   function Abs_Value (Value : Real) return Real;
   function Is_Finite (Value : Real) return Boolean;
end Ricemath_Cubic_Eos.Float_Helpers;
