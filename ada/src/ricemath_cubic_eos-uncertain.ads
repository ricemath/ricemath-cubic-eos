with Ricemath_Cubic_Eos.Wilson;

--  Measured inputs and uncertain results for the Wilson functions.
generic
   type Real is digits <>;
   with package N is new Numerics (Real);
   with package W is new Ricemath_Cubic_Eos.Wilson (Real, N);
package Ricemath_Cubic_Eos.Uncertain with SPARK_Mode => Off is
   --  SPARK_Mode is Off: propagation uses float arithmetic and exp.
   --  A number with its standard deviation, in the units of the number.
   --  A temperature deviation is a difference in K.
   type Measured is record
      Value   : Real;
      Std_Dev : Real;
   end record;
   --  An input without uncertainty (Std_Dev is 0).
   function Exact (Value : Real) return Measured
   is (Value => Value, Std_Dev => 0.0);

   type Measured_Component is record
      Tc    : Measured;
      Pc    : Measured;
      Omega : Measured;
   end record;

   type Note_Kind is (Normal, Near_Limit);

   --  Success holds the value, its standard deviation, the full gradient
   --  (one entry per input in plain argument order) and a note. A Near_Limit
   --  note names the first input whose interval value +/- 2 std_dev leaves
   --  its range. Other kinds hold the plain error, or Invalid_Input naming
   --  std_dev for a negative, infinite or NaN deviation.
   type Result
     (Kind          : Status_Kind;
      Count         : Natural;
      Name_Length   : Natural;
      Reason_Length : Natural)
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

   --  Identity correlation: pass no Corr. Otherwise Corr holds the
   --  row-major n by n matrix of the inputs in plain order.
   No_Correlation : constant N.Real_Array (1 .. 0) := (others => 0.0);

   --  Same names as the plain functions in Wilson; same inputs and order
   --  (Tc, Pc, Omega, T, P). Errors of the plain call are kept.
   function Wilson_K
     (Comp : Measured_Component;
      T, P : Measured;
      Corr : N.Real_Array := No_Correlation) return Result;
   function Wilson_Ln_K
     (Comp : Measured_Component;
      T, P : Measured;
      Corr : N.Real_Array := No_Correlation) return Result;
   --  Inputs Tc, Pc, Omega, T.
   function Wilson_Pressure
     (Comp : Measured_Component;
      T    : Measured;
      Corr : N.Real_Array := No_Correlation) return Result;

   --  "value +/- std_dev", then "; near_limit: <input>" for a note.
   function Image (R : Result) return String;
end Ricemath_Cubic_Eos.Uncertain;
