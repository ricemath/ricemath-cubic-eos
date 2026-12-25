with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Roots;
with Ricemath_Cubic_Eos.Volume;

--  Measured inputs and uncertain results for Z_Roots, Z_Phase and
--  Ln_Phi_Shift.

generic
   type Real is digits <>;
   with package N is new Numerics (Real);
   with package E is new Ricemath_Cubic_Eos.Eos (Real, N);
   with package R is new Ricemath_Cubic_Eos.Roots (Real, N);
   with package V is new Ricemath_Cubic_Eos.Volume (Real, N);
package Ricemath_Cubic_Eos.Uncertain_Roots with SPARK_Mode => Off is
   --  SPARK_Mode is Off: propagation uses float arithmetic.
   --  A number with its standard deviation, in the units of the number.
   type Measured is record
      Value   : Real;
      Std_Dev : Real;
   end record;
   type Note_Kind is (Normal, Near_Limit);

   --  Unavailable is True with Kind No_Value when the root is a double
   --  root (no finite slope) or the chosen root changes (its index or the
   --  root count) within 2 standard deviations of the inputs.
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

   --  Root number Index (1 .. 3, ascending) of Z_Roots.
   --  Gradient: [d/da, d/db].
   --  An Index above the root count gives No_Value.
   function Z_Roots
     (Model : Family;
      A, B  : Measured;
      Index : Positive;
      Corr  : N.Real_Array := No_Correlation) return Result;
   --  Gradient: [d/da, d/db].
   function Z_Phase
     (Model  : Family;
      A, B   : Measured;
      Choice : Phase;
      Corr   : N.Real_Array := No_Correlation) return Result;
   --  Gradient: [d/dc, d/dt, d/dp].
   function Ln_Phi_Shift
     (C, T, P : Measured; Corr : N.Real_Array := No_Correlation) return Result;

   --  "value +/- std_dev", then "; near_limit: <input>" for a note.
   function Image (Item : Result) return String;
end Ricemath_Cubic_Eos.Uncertain_Roots;
