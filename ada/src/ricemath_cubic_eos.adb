package body Ricemath_Cubic_Eos
  with SPARK_Mode => On
is
   function Invalid (Name, Reason : String) return Error
   is ((Kind          => Invalid_Input,
        Name_Length   => Name'Length,
        Reason_Length => Reason'Length,
        Reason        => Reason,
        Name          => Name));

   function Failure (Kind : Failure_Kind; Reason : String) return Error
   is ((Kind          => Kind,
        Name_Length   => 0,
        Reason_Length => Reason'Length,
        Reason        => Reason));

   function Display (Fault : Error) return String is
   begin
      case Fault.Kind is
         when Success        =>
            return "";

         when Invalid_Input  =>
            return "invalid input " & Fault.Name & ": " & Fault.Reason;

         when No_Value       =>
            return "no value: " & Fault.Reason;

         when No_Convergence =>
            return "no convergence: " & Fault.Reason;
      end case;
   end Display;

   function Image (Value : Natural) return String
   with Post => Image'Result'Length <= Natural'Width;

   function Image (Value : Natural) return String is
      Text : constant String := Natural'Image (Value);
   begin
      return Text (Text'First + 1 .. Text'Last);
   end Image;

   function Display (Fault : Batch_Error) return String
   is ("slice "
       & Fault.Name
       & ": length "
       & Image (Fault.Got)
       & " (need "
       & Image (Fault.Expected)
       & ")");
end Ricemath_Cubic_Eos;
