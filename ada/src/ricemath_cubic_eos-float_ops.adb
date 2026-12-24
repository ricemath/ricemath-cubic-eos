package body Ricemath_Cubic_Eos.Float_Ops
  with SPARK_Mode => Off
is
   function Huge return Real;
   function Huge return Real is
   begin
      return Real'Last;
   end Huge;

   function Infinity return Real;
   function Infinity return Real is
   begin
      return Huge * 2.0;
   end Infinity;

   function Not_A_Number return Real;
   function Not_A_Number return Real is
   begin
      return Infinity - Infinity;
   end Not_A_Number;

   --  Same value as Rust T::EPSILON (the machine epsilon, no factor). The
   --  declared-digits value is larger (8x for Float, 4x for Long_Float), so the
   --  model epsilon is used instead.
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
      if X < 0.0 or else X /= X then
         return Not_A_Number;
      elsif X = 0.0 or else not Is_Finite (X) then
         return X;
      end if;
      return Funcs.Sqrt (X);
   end Sqrt;

   function Exp (X : Real) return Real is
   begin
      if X /= X then
         return X;
      elsif X > Funcs.Log (Huge) then
         return Infinity;
      elsif X < -Funcs.Log (Huge) - 40.0 then
         return 0.0;
      end if;
      return Funcs.Exp (X);
   end Exp;

   function Ln (X : Real) return Real is
   begin
      if X /= X or else X < 0.0 then
         return Not_A_Number;
      elsif X = 0.0 then
         return -Infinity;
      elsif not Is_Finite (X) then
         return X;
      end if;
      return Funcs.Log (X);
   end Ln;

   function Ln_1p (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      if U = 1.0 or else not Is_Finite (X) or else U <= 0.0 then
         return (if U = 1.0 then X else Ln (U));
      end if;
      --  Correct the rounding of 1 + X.
      return Funcs.Log (U) * X / (U - 1.0);
   end Ln_1p;

   function Cbrt (X : Real) return Real is
      Y : Real;
   begin
      if X = 0.0 or else not Is_Finite (X) then
         return X;
      end if;
      Y := Funcs.Exp (Funcs.Log (abs X) / 3.0);
      Y := Y - (Y - (abs X) / (Y * Y)) / 3.0;
      return (if X < 0.0 then -Y else Y);
   end Cbrt;

   function Cos (X : Real) return Real is
   begin
      if not Is_Finite (X) then
         return Not_A_Number;
      end if;
      return Funcs.Cos (X);
   end Cos;

   function Acos (X : Real) return Real is
   begin
      if X /= X or else abs X > 1.0 then
         return Not_A_Number;
      end if;
      return Funcs.Arccos (X);
   end Acos;

   function Mul_Add (X, A, B : Real) return Real is
      Split : constant Real := 2.0**((Real'Machine_Mantissa + 1) / 2) + 1.0;
      function Part_Hi (V : Real) return Real;
      function Part_Hi (V : Real) return Real is
         T : constant Real := Split * V;
      begin
         return T - (T - V);
      end Part_Hi;
   begin
      if not (Is_Finite (X) and Is_Finite (A) and Is_Finite (B)) then
         return X * A + B;
      elsif X = 0.0 or else A = 0.0 then
         --  Avoid splitting a large operand when the product is zero.
         return X * A + B;
      elsif Real'Machine_Mantissa < Long_Float'Machine_Mantissa then
         --  The product is exact in Long_Float: one rounding there.
         return Real (Long_Float (X) * Long_Float (A) + Long_Float (B));
      end if;
      declare
         P  : constant Real := X * A;
         Xh : constant Real := Part_Hi (X);
         Ah : constant Real := Part_Hi (A);
         E  : constant Real :=
           ((Xh * Ah - P) + Xh * (A - Ah) + (X - Xh) * Ah)
           + (X - Xh) * (A - Ah);
      begin
         return (P + B) + E;
      end;
   end Mul_Add;
end Ricemath_Cubic_Eos.Float_Ops;
