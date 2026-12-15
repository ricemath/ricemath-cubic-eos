generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Cubic_Eos.Rachford_Rice with SPARK_Mode => Off is
   --  SPARK_Mode is Off: root iteration uses float arithmetic.
   --  Solve sum (zi/sum(z))*(Ki-1)/(1+v*(Ki-1))=0, dimensionless.
   --  Guarded Newton, 200 steps; v may be outside [0,1].
   --  Invalid_Input checks finite nonnegative nonempty z with finite
   --  positive sum, then matching positive finite k straddling 1 on
   --  positive feed. No_Value: nonfinite v. No_Convergence: 200 steps.
   function Rachford_Rice (Z, K : N.Real_Array) return N.Scalar_Result;
   --  xi=(zi/sum(z))/(1+v*(Ki-1)), yi=Ki*xi; dimensionless.
   --  Checks z, k as above without straddling, finite v, output lengths
   --  x then y, then positive denominators on positive feeds (v).
   --  Invalid_Input names the first bad input; No_Value: nonfinite output.
   --  Zero feeds give zero; output tails remain unchanged.
   function Phase_Compositions
     (Z, K : N.Real_Array; V : Real; X, Y : in out N.Real_Array) return Error;
end Ricemath_Cubic_Eos.Rachford_Rice;
