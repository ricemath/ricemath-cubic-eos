generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Cubic_Eos.Roots with SPARK_Mode => Off is
   --  SPARK_Mode is Off: cubic roots use float arithmetic and library math.
   --  Solve Z^3+c2*Z^2+c1*Z+c0=0; dimensionless A, B, Z.
   --  Return real Z>B in ascending order; unused slots are zero.
   --  Invalid_Input checks finite a>=0 then finite b>0. No_Value means
   --  nonfinite roots or no real root greater than B.
   function Z_Roots
     (Model : Family; A, B : Real; Result : out N.Roots) return Error;
   --  Liquid is the smallest root; Vapor the largest. Stable minimizes
   --  (Z-1)-ln(Z-B)-(A/B)L, taking the first on a tie; dimensionless.
   --  Errors as Z_Roots; No_Value also means nonfinite Gibbs energy.
   function Z_Phase
     (Model : Family; A, B : Real; Choice : Phase) return N.Scalar_Result;
end Ricemath_Cubic_Eos.Roots;
