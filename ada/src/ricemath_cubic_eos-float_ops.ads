--  Float operations of the Rust Float trait, for one real type.
with Ada.Numerics.Generic_Elementary_Functions;

generic
   type Real is digits <>;
package Ricemath_Cubic_Eos.Float_Ops
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: the unit uses float arithmetic and library math.
   package Funcs is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Epsilon return Real;
   function From_F64 (V : Long_Float) return Real;
   function To_F64 (X : Real) return Long_Float;
   function Is_Finite (X : Real) return Boolean;
   function Abs_Of (X : Real) return Real;
   function Sqrt (X : Real) return Real;
   function Exp (X : Real) return Real;
   function Cbrt (X : Real) return Real;
   function Ln (X : Real) return Real;
   function Ln_1p (X : Real) return Real;
   function Cos (X : Real) return Real;
   function Acos (X : Real) return Real;
   --  X * A + B with one rounding in Long_Float, then in Real.
   function Mul_Add (X, A, B : Real) return Real;
end Ricemath_Cubic_Eos.Float_Ops;
