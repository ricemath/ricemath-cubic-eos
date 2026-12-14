with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;

--  Test-only storage for the shared TSV files.

package Fixture_Tables is
   package Fields is new Ada.Containers.Indefinite_Vectors (Positive, String);
   type Row is record
      Cells : Fields.Vector;
      Line  : Positive;
   end record;
   package Row_Vectors is new Ada.Containers.Vectors (Positive, Row);
   type Table is record
      Columns : Fields.Vector;
      Rows    : Row_Vectors.Vector;
   end record;
   Fixture_Error : exception;
   function Read (Path : String) return Table;
   function Column (Data : Table; Name : String) return Natural;
   function Field (Data : Row; Index : Positive) return String;
   function Number (Text : String; Line : Natural := 0) return Long_Float;
end Fixture_Tables;
