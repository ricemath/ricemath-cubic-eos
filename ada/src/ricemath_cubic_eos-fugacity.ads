generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Cubic_Eos.Fugacity with SPARK_Mode => Off is
   --  SPARK_Mode is Off: fugacity uses float arithmetic and library math.
   --  Write dimensionless ln phi_i at any Z > B; T K, P Pa, x amounts.
   --  ln phi_i = (bi*q - ln(Z-B)) - (A/B)*(2*sxa_i/a - bi)*L,
   --  bi = pure_b_i/b, q = B/(Z-B) - A*Z/((Z+d1*B)*(Z+d2*B)).
   --  L and ln(Z-B) use the stable EOS logarithms. Normalize x by its sum.
   --  Invalid_Input checks x, t, p, z, work>=3*n, output>=n in order.
   --  Mixture errors pass through; then Z<=B gives Invalid_Input z.
   --  No_Value: nonfinite mixture parameters or coefficients.
   --  Only the first n output entries are written; scratch is caller-owned.
   function Ln_Phi
     (Mix          : N.Mixture;
      X            : N.Real_Array;
      T, P, Z      : Real;
      Work, Output : in out N.Real_Array) return Error;
end Ricemath_Cubic_Eos.Fugacity;
