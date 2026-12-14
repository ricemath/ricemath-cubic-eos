--  Float arithmetic is outside the SPARK proof subset for this port.

generic
   type Real is digits <>;
package Ricemath_Cubic_Eos.Numerics with SPARK_Mode => Off is
   Gas_Constant_64 : constant Long_Float := 8.314_462_618_153_24;
   Gas_Constant    : constant Real := Real (Gas_Constant_64);

   type Real_Array is array (Positive range <>) of Real;
   type Component is record
      Tc    : Real;
      Pc    : Real;
      Omega : Real;
   end record;
   type Component_Array is array (Positive range <>) of Component;
   --  Callers keep these arrays alive for the lifetime of a mixture.
   type Component_View is access constant Component_Array;
   type Real_View is access constant Real_Array;
   type Mixture is record
      Model      : Family;
      Components : Component_View;
      Kij        : Real_View;
   end record;

   type Reduced is record
      A : Real;
      B : Real;
   end record;
   type Mix_Params is record
      A     : Real;
      B     : Real;
      Da_Dt : Real;
   end record;
   subtype Root_Count is Natural range 0 .. 3;
   subtype Root_Array is Real_Array (1 .. 3);
   type Roots is record
      Count : Root_Count;
      Z     : Root_Array;
   end record;
   type Iteration_Count is mod 2**32;
   type Flash is record
      Phase      : Flash_Phase;
      V          : Real;
      Z_Liquid   : Real;
      Z_Vapor    : Real;
      Iterations : Iteration_Count;
   end record;

   --  A result holds either a value or an error. It raises no library exception.
   type Scalar_Result
     (Kind          : Status_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      case Kind is
         when Success =>
            Value : Real;

         when others =>
            Fault : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
end Ricemath_Cubic_Eos.Numerics;
