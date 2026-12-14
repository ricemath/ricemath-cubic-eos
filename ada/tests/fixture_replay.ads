with Ricemath_Cubic_Eos;

generic
   type Real is digits <>;
   --  The replay uses IEEE arithmetic, including NaN comparisons.
package Fixture_Replay is
   package N is new Ricemath_Cubic_Eos.Numerics (Real);
   subtype Real_Array is N.Real_Array;
   subtype Result is N.Scalar_Result;
   type Report is record
      Rows, Error_Rows, X_Rows, Failures : Natural := 0;
      Worst                              : Long_Float := 0.0;
   end record;
   function Within (Error, Bound : Long_Float) return Boolean;
   function Replay
     (Name : String;
      Call : not null access function (Args : Real_Array) return Result)
      return Report;
end Fixture_Replay;
