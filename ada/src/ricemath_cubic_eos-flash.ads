generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Cubic_Eos.Flash with SPARK_Mode => Off is
   --  SPARK_Mode is Off: the flash uses float arithmetic and library math.
   --  Solve ln K_i = ln phi_i(L) - ln phi_i(V) by successive substitution.
   --  Z is the feed (used as z_i/sum(z)), T in K, P in Pa; K, V and the
   --  compressibility factors are dimensionless. Work needs Flash_Work*n
   --  entries; X and Y (n entries) receive liquid and vapor compositions.
   --  Invalid_Input checks z, t, p, work, x, y in order; mixture errors and
   --  errors of Rachford-Rice, roots and Ln_Phi pass through.
   --  No_Value: nonfinite result. No_Convergence: 500 steps used.
   --  The vapor fraction is NaN for the trivial solution (Single).
   function Pt_Flash
     (Mix    : N.Mixture;
      Z      : N.Real_Array;
      T, P   : Real;
      Work   : in out N.Real_Array;
      X, Y   : in out N.Real_Array;
      Result : out N.Flash) return Error;
   --  Stability-screened flash. The stability test of Z at T in K and P in Pa
   --  runs first: a trial value of 0 or more gives Single with V = NaN, the
   --  stable feed root and x = y = z / sum(z). Else accelerated substitution
   --  and Newton steps solve ln K = ln phi(L) - ln phi(V); stop at 4096 eps.
   --  Work needs n*n + 12*n entries; X and Y (n entries) receive the
   --  compositions. Invalid_Input checks z, t, p, work, x, y in order; errors
   --  of the stability test, roots and Ln_Phi pass through. No_Value: a
   --  nonfinite result. No_Convergence: stability failure, a failed line
   --  search, or 500 steps used.
   function Pt_Flash_Stable
     (Mix    : N.Mixture;
      Z      : N.Real_Array;
      T, P   : Real;
      Work   : in out N.Real_Array;
      X, Y   : in out N.Real_Array;
      Result : out N.Flash) return Error;
end Ricemath_Cubic_Eos.Flash;
