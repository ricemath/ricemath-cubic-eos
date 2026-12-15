--  Reader for the tab-separated fixture files of tests/fixtures/.
with Ada.Containers.Indefinite_Vectors;

package Fixture_Reader is
   Fixture_Error : exception;
   --  The message of Fixture_Error starts with "<name>:<line>:".

   type Field_List is array (Positive range <>) of access constant String;
   package Row_Vectors is new
     Ada.Containers.Indefinite_Vectors
       (Positive, String);
   package Table_Vectors is new
     Ada.Containers.Indefinite_Vectors
       (Positive, String);

   type Row is record
      Text : Natural := 0;
   end record;
   --  A parsed table keeps the lines; Field returns one cell.
   type Table is private;

   function Parse (Name, Content : String) return Table;
   function Read (Path : String) return Table;
   function Column_Count (T : Table) return Natural;
   function Row_Count (T : Table) return Natural;
   function Field (T : Table; Row_Index, Column : Positive) return String;
   function Column_Index (T : Table; Name : String) return Natural;

   --  A dash is an absent value. NaN, inf and -inf are read as such.
   function Is_Absent (Item : String) return Boolean;
   function Number (Name : String; Line : Natural; Item : String)
      return Long_Float;
private
   type Table is record
      Cols : Natural := 0;
      Rows : Table_Vectors.Vector;
   end record;
end Fixture_Reader;
