package body Ricemath_Cubic_Eos.Float_Ops
  with SPARK_Mode => Off
is
   NaN_Value : constant Real := Real'Last * 0.0 / 0.0;
   pragma Warnings (Off, NaN_Value);

   function Epsilon return Real is
   begin
      return Real'Model_Epsilon;
   end Epsilon;

   function Is_Finite (X : Real) return Boolean is
   begin
      return X - X = 0.0;
   end Is_Finite;

   function From_F64 (V : Long_Float) return Real is
   begin
      if Real'Digits >= Long_Float'Digits then
         return Real (V);
      end if;
      --  Out of range values become infinities, as in Rust.
      if not Is_Finite (Real (Long_Float'Max (-1.0E38, Long_Float'Min (1.0E38, V)))) then
         return Real (V);
      end if;
      return Real (V);
   end From_F64;

   function To_F64 (X : Real) return Long_Float is
   begin
      return Long_Float (X);
   end To_F64;

   function Abs_Of (X : Real) return Real is
   begin
      return abs X;
   end Abs_Of;

   function Sqrt (X : Real) return Real is
   begin
      if X < 0.0 then
         return NaN_Value;
      end if;
      return Funcs.Sqrt (X);
   end Sqrt;

   function Exp (X : Real) return Real is
   begin
      if X > Real'Safe_Last * 0.0 + 700.0 and then Real'Digits > 8 then
         return Real'Last * 2.0;
      end if;
      return Funcs.Exp (X);
   end Exp;
end Ricemath_Cubic_Eos.Float_Ops;
