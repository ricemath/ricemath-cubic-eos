--  Reader for the tab-separated fixture files of tests/fixtures/.
with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;

package Fixture_Reader is
   Fixture_Error : exception;
   --  The message of Fixture_Error starts with "<name>:<line>:".

   type Table is private;

   function Parse (Name, Content : String) return Table;
   function Read (Path : String) return Table;
   function Column_Count (T : Table) return Natural;
   function Row_Count (T : Table) return Natural;
   --  The line number in the file of a data row.
   function Line_Of (T : Table; Row : Positive) return Positive;
   --  One cell of a data row; Column counts from 1.
   function Field (T : Table; Row, Column : Positive) return String;
   function Column_Index (T : Table; Name : String) return Natural;

   --  A dash is an absent value.
   function Is_Absent (Item : String) return Boolean;
   --  Reads nan, inf, -inf and decimal numbers; raises Fixture_Error.
   function Number (T : Table; Row, Column : Positive) return Long_Float;
   function Number (Item : String) return Long_Float;

private
   package Text_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   package Line_Vectors is new Ada.Containers.Vectors (Positive, Positive);
   type Table is record
      Name : Text_Vectors.Vector;
      Cols : Natural := 0;
      Head : Text_Vectors.Vector;
      Rows : Text_Vectors.Vector;
      Line : Line_Vectors.Vector;
   end record;
end Fixture_Reader;
