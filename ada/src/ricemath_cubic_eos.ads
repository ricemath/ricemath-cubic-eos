--  Error values and model choices shared by both numeric instances.

package Ricemath_Cubic_Eos
  with SPARK_Mode => On
is
   Version         : constant String := "0.1.1";
   Mix_Work        : constant Positive := 3;
   Flash_Work      : constant Positive := 6;
   Saturation_Work : constant Positive := Mix_Work + 3;
   Chunk           : constant Positive := 64;

   type Status_Kind is (Success, Invalid_Input, No_Value, No_Convergence);
   type Error
     (Kind          : Status_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      Reason : String (1 .. Reason_Length);
      case Kind is
         when Invalid_Input =>
            Name : String (1 .. Name_Length);

         when others =>
            null;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error;
   subtype Failure_Kind is Status_Kind range No_Value .. No_Convergence;
   function Failure (Kind : Failure_Kind; Reason : String) return Error;
   --  Leave room for prefixes and both fields in a String result.
   function Display (Fault : Error) return String
   with
     Pre =>
       Fault.Name_Length <= Natural'Last / 2 - 64
       and Fault.Reason_Length <= Natural'Last / 2 - 64;

   type Family is (Van_Der_Waals, Srk, Pr, Pr78);
   type Phase is (Liquid, Vapor, Stable);
   type Flash_Phase is (Liquid, Vapor, Two_Phase, Single);

   type Batch_Error (Name_Length : Natural) is record
      Name     : String (1 .. Name_Length);
      Expected : Natural;
      Got      : Natural;
   end record;
   function Display (Fault : Batch_Error) return String
   with Pre => Fault.Name_Length <= Natural'Last / 2 - 64;

   --  Float arithmetic is outside the SPARK proof subset for this port.

   generic
      type Real is digits <>;
   package Numerics with SPARK_Mode => Off is
      Gas_Constant_64 : constant Long_Float := 8.314_462_618_153_24;
      Gas_Constant    : constant Real := Real'Machine (Real (Gas_Constant_64));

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

      --  A result holds either a value or an error.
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
   end Numerics;

   --  Float arithmetic is outside the SPARK proof subset for this port.
   pragma SPARK_Mode (Off);
   package Float_32 is new Numerics (Float);
   package Float_64 is new Numerics (Long_Float);
end Ricemath_Cubic_Eos;
