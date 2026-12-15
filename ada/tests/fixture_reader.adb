with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Characters.Latin_1;
with Ada.Text_IO;

package body Fixture_Reader is
   Tab : constant Character := Ada.Characters.Latin_1.HT;

   procedure Fail (Name : String; Line : Natural; Why : String);
   procedure Fail (Name : String; Line : Natural; Why : String) is
   begin
      raise Fixture_Error
        with
          Name
          & ":"
          & Ada.Strings.Fixed.Trim (Natural'Image (Line), Ada.Strings.Left)
          & ": "
          & Why;
   end Fail;

   function Tabs (Text : String) return Natural;
   function Tabs (Text : String) return Natural is
      Count : Natural := 0;
   begin
      for C of Text loop
         if C = Tab then
            Count := Count + 1;
         end if;
      end loop;
      return Count;
   end Tabs;

   function Parse (Name, Content : String) return Table is
      Result  : Table;
      First   : Positive := Content'First;
      Line_No : Natural := 0;
   begin
      Result.Name.Append (Name);
      while First <= Content'Last loop
         declare
            Last : Natural := First;
         begin
            while Last <= Content'Last
              and then Content (Last) /= Ada.Characters.Latin_1.LF
            loop
               Last := Last + 1;
            end loop;
            Line_No := Line_No + 1;
            declare
               End_At : Natural := Last - 1;
            begin
               if End_At >= First
                 and then Content (End_At) = Ada.Characters.Latin_1.CR
               then
                  End_At := End_At - 1;
               end if;
               declare
                  Text : constant String := Content (First .. End_At);
               begin
                  if Text'Length > 0 and then Text (Text'First) = '#' then
                     null;
                  elsif Result.Cols = 0 then
                     if Text'Length = 0 then
                        Fail (Name, Line_No, "missing header");
                     end if;
                     Result.Cols := Tabs (Text) + 1;
                     Result.Head.Append (Text);
                  elsif Tabs (Text) + 1 /= Result.Cols then
                     Fail
                       (Name,
                        Line_No,
                        "got"
                        & Natural'Image (Tabs (Text) + 1)
                        & " fields, want"
                        & Natural'Image (Result.Cols));
                  else
                     Result.Rows.Append (Text);
                     Result.Line.Append (Line_No);
                  end if;
               end;
            end;
            First := Last + 1;
         end;
      end loop;
      if Result.Cols = 0 then
         Fail (Name, Line_No, "missing header");
      end if;
      return Result;
   end Parse;

   function Read (Path : String) return Table is
      File    : Ada.Text_IO.File_Type;
      Content : Ada.Strings.Unbounded.Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Ada.Strings.Unbounded.Append (Content, Ada.Text_IO.Get_Line (File));
         Ada.Strings.Unbounded.Append (Content, Ada.Characters.Latin_1.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (Path, Ada.Strings.Unbounded.To_String (Content));
   end Read;

   function Column_Count (T : Table) return Natural
   is (T.Cols);
   function Row_Count (T : Table) return Natural
   is (Natural (T.Rows.Length));
   function Line_Of (T : Table; Row : Positive) return Positive
   is (T.Line (Row));

   function Cell (Text : String; Column : Positive) return String;
   function Cell (Text : String; Column : Positive) return String is
      First : Positive := Text'First;
      Count : Positive := 1;
   begin
      for I in Text'Range loop
         if Text (I) = Tab then
            if Count = Column then
               return Text (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return Text (First .. Text'Last);
   end Cell;

   function Field (T : Table; Row, Column : Positive) return String
   is (Cell (T.Rows (Row), Column));

   function Column_Index (T : Table; Name : String) return Natural is
   begin
      for C in 1 .. T.Cols loop
         if Cell (T.Head (1), C) = Name then
            return C;
         end if;
      end loop;
      return 0;
   end Column_Index;

   function Is_Absent (Item : String) return Boolean
   is (Item = "-");

   function Big return Long_Float
   is (Long_Float'Last);

   function Number (Item : String) return Long_Float is
      Inf : constant Long_Float := Big * 2.0;
      Dot : constant Natural := Ada.Strings.Fixed.Index (Item, ".");
      Exp : constant Natural := Ada.Strings.Fixed.Index (Item, "e");
   begin
      if Item = "nan" then
         return Inf - Inf;
      elsif Item = "inf" then
         return Inf;
      elsif Item = "-inf" then
         return -Inf;
      elsif Item'Length = 0 then
         raise Fixture_Error with "empty number";
      elsif Dot = 0 and then Exp > 0 then
         return
           Long_Float'Value
             (Item (Item'First .. Exp - 1) & ".0" & Item (Exp .. Item'Last));
      end if;
      return Long_Float'Value (Item);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number """ & Item & """";
   end Number;

   function Number (T : Table; Row, Column : Positive) return Long_Float is
   begin
      return Number (Field (T, Row, Column));
   exception
      when E : Fixture_Error =>
         Fail
           (T.Name (1),
            Line_Of (T, Row),
            Ada.Exceptions.Exception_Message (E));
         return 0.0;
   end Number;
end Fixture_Reader;
