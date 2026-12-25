with Ricemath_Cubic_Eos.Eos;

--  Measured inputs and uncertain results for the pure-component Eos
--  functions M_Factor, Alpha and Pure_A.

generic
   type Real is digits <>;
   with package N is new Numerics (Real);
   with package E is new Ricemath_Cubic_Eos.Eos (Real, N);
package Ricemath_Cubic_Eos.Uncertain_Eos with SPARK_Mode => Off is
   --  SPARK_Mode is Off: propagation uses float arithmetic.
   --  A number with its standard deviation, in the units of the number.
   type Measured is record
      Value   : Real;
      Std_Dev : Real;
   end record;
   type Measured_Component is record
      Tc    : Measured;
      Pc    : Measured;
      Omega : Measured;
   end record;
   type Note_Kind is (Normal, Near_Limit);

   --  As U.Result. Unavailable is True with Kind No_Value when the PR78
   --  formula switches within 2 standard deviations and the output steps;
   --  the Rust core reports this as the error Unavailable.
   type Result
     (Kind          : Status_Kind;
      Count         : Natural;
      Name_Length   : Natural;
      Reason_Length : Natural;
      Unavailable   : Boolean)
   is record
      case Kind is
         when Success =>
            Value    : Real;
            Std_Dev  : Real;
            Gradient : N.Real_Array (1 .. Count);
            Note     : Note_Kind;
            Input    : String (1 .. Name_Length);

         when others =>
            Fault : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   No_Correlation : constant N.Real_Array (1 .. 0) := [];

   --  Gradient: [d/d omega].
   function M_Factor
     (Model : Family; Omega : Measured; Corr : N.Real_Array := No_Correlation)
      return Result;
   --  Gradient: [d/d omega, d/d tr].
   function Alpha
     (Model : Family;
      Omega : Measured;
      Tr    : Measured;
      Corr  : N.Real_Array := No_Correlation) return Result;
   --  Gradient: [d/d tc, d/d pc, d/d omega, d/d t].
   function Pure_A
     (Model : Family;
      Comp  : Measured_Component;
      T     : Measured;
      Corr  : N.Real_Array := No_Correlation) return Result;

   --  Gradient: [d/d tc, d/d pc, d/d omega, d/d t].
   function Pure_Da_Dt
     (Model : Family;
      Comp  : Measured_Component;
      T     : Measured;
      Corr  : N.Real_Array := No_Correlation) return Result;
   --  Gradient: [d/d tc, d/d pc, d/d omega].
   function Pure_B
     (Model : Family;
      Comp  : Measured_Component;
      Corr  : N.Real_Array := No_Correlation) return Result;

   --  "value +/- std_dev", then "; near_limit: <input>" for a note.
   function Image (R : Result) return String;
end Ricemath_Cubic_Eos.Uncertain_Eos;
