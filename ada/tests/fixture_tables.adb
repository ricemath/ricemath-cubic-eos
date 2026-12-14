with Ada.Characters.Handling;
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture_Tables is
   use type Ada.Containers.Count_Type;
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   function Split (Text : String) return Fields.Vector;
   function Split (Text : String) return Fields.Vector is
      Result : Fields.Vector;
      Start  : Positive := Text'First;
   begin
      for J in Text'Range loop
         if Text (J) = Character'Val (9) then
            Result.Append (Text (Start .. J - 1));
            Start := J + 1;
         end if;
      end loop;
      Result.Append (Text (Start .. Text'Last));
      return Result;
   end Split;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Line   : Natural := 0;
      procedure Accept_Line (Text : String);
      procedure Accept_Line (Text : String) is
         Cells : constant Fields.Vector := Split (Text);
      begin
         if Text'Length > 0 and then Text (Text'First) = '#' then
            return;
         end if;
         if Result.Columns.Is_Empty then
            if Text'Length = 0 then
               raise Fixture_Error
                 with Path & Natural'Image (Line) & ": missing header";
            end if;
            Result.Columns := Cells;
         elsif Cells.Length /= Result.Columns.Length then
            raise Fixture_Error
              with
                Path
                & ":"
                & Ada.Strings.Fixed.Trim
                    (Natural'Image (Line), Ada.Strings.Both)
                & ": inconsistent columns";
         else
            Result.Rows.Append (Row'(Cells, Line));
         end if;
      end Accept_Line;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Text : constant String := Ada.Text_IO.Get_Line (File);
            Last : constant Natural := Text'Last;
         begin
            Line := Line + 1;
            if Last > 0 and then Text (Last) = Character'Val (13) then
               Accept_Line (Text (Text'First .. Last - 1));
            else
               Accept_Line (Text);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Result.Columns.Is_Empty then
         raise Fixture_Error with Path & ": missing header";
      end if;
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   function Column (Data : Table; Name : String) return Natural is
   begin
      for J in Data.Columns.First_Index .. Data.Columns.Last_Index loop
         if Data.Columns (J) = Name then
            return J;
         end if;
      end loop;
      return 0;
   end Column;

   function Field (Data : Row; Index : Positive) return String
   is (Data.Cells (Index));

   function Number (Text : String; Line : Natural := 0) return Long_Float is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
   begin
      if Lower = "nan" then
         return From_Bits (16#7FF8_0000_0000_0000#);
      elsif Lower = "inf"
        or Lower = "+inf"
        or Lower = "infinity"
        or Lower = "+infinity"
      then
         return From_Bits (16#7FF0_0000_0000_0000#);
      elsif Lower = "-inf" or Lower = "-infinity" then
         return From_Bits (16#FFF0_0000_0000_0000#);
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Fixture_Error
           with "line" & Natural'Image (Line) & ": bad number " & Text;
   end Number;
end Fixture_Tables;
