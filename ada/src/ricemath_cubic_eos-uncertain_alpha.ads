with Ricemath_Cubic_Eos.Alpha;
with Ricemath_Cubic_Eos.Eos;

--  Measured inputs and uncertain results for Alpha_Derivs and
--  Pure_A_Derivs (the value and its first and second T derivatives).

generic
   type Real is digits <>;
   with package N is new Numerics (Real);
   with package E is new Ricemath_Cubic_Eos.Eos (Real, N);
   with package A is new Ricemath_Cubic_Eos.Alpha (Real, N);
package Ricemath_Cubic_Eos.Uncertain_Alpha with SPARK_Mode => Off is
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
   --  Which output of the plain Derivs record the result describes.
   type Output is (Value_Output, D1_Output, D2_Output);

   --  Unavailable is True with Kind No_Value when the Mathias-Copeman form
   --  switches within 2 standard deviations of T - Tc and the output steps.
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

   --  Gradient: [d/d tc, d/d t]. The form coefficients are exact.
   function Alpha_Derivs
     (Form  : A.Alpha_Form;
      Tc    : Measured;
      T     : Measured;
      Which : Output := Value_Output;
      Corr  : N.Real_Array := No_Correlation) return Result;
   --  Gradient: [d/d tc, d/d pc, d/d omega, d/d t].
   function Pure_A_Derivs
     (Model : Family;
      Comp  : Measured_Component;
      T     : Measured;
      Form  : A.Alpha_Form;
      Which : Output := Value_Output;
      Corr  : N.Real_Array := No_Correlation) return Result;

   --  "value +/- std_dev", then "; near_limit: <input>" for a note.
   function Image (R : Result) return String;
end Ricemath_Cubic_Eos.Uncertain_Alpha;
