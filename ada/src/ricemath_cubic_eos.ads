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
end Ricemath_Cubic_Eos;
