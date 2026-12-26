generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Cubic_Eos.Critical with SPARK_Mode => Off is
   --  SPARK_Mode is Off: the solver uses float arithmetic and library math.
   --  T in K, P in Pa, V in m^3/mol of one mole of feed.
   type Critical_Result is record
      T : Real;
      P : Real;
      V : Real;
   end record;
   --  Work entries that the two solvers need for Count components.
   --  A count too large gives Natural'Last.
   function Work_Size (Count : Natural) return Natural;
   --  Critical point of the feed Z from a default guess: the weighted
   --  critical temperature and 3.9 b of the feed for the volume. Errors are
   --  those of Critical_Point_From; Invalid_Input checks z, then work.
   function Critical_Point
     (Mix    : N.Mixture;
      Z      : N.Real_Array;
      Work   : in out N.Real_Array;
      Result : out Critical_Result) return Error;
   --  Critical point of the feed Z (finite positive amounts, normalized
   --  inside) from the guess T0 in K and V0 in m^3/mol. A damped Newton
   --  method on (ln T, ln V) solves lambda_min = 0 and the cubic condition;
   --  the accuracy is about sqrt(eps) relative. Invalid_Input checks z, a
   --  positive amount in z, the guess, then work. No_Convergence: the
   --  iteration failed. The Ada port keeps all arrays but Work(1 .. 3 n) on
   --  the stack; the length of Work is checked as in the other ports.
   function Critical_Point_From
     (Mix    : N.Mixture;
      Z      : N.Real_Array;
      T0, V0 : Real;
      Work   : N.Real_Array;
      Result : out Critical_Result) return Error;
end Ricemath_Cubic_Eos.Critical;
