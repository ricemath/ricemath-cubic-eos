with AUnit.Assertions;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Wilson;

package body Wilson_Flash_Tests is
   use Ricemath_Cubic_Eos;
   use AUnit.Assertions;
   --  Port of the replay and error tests of tests/wilson_flash.rs.
   generic
      type Real is digits <>;
   procedure Run (Path : String);
   procedure Run (Path : String) is
      package N is new Numerics (Real);
      package W is new Wilson (Real, N);
      package Ops is new Float_Ops (Real);
      subtype Vec is N.Real_Array;
      use Fixture_Reader;
      Cases   : constant Table := Read ("tests/fixtures/cases.tsv");
      Rows    : constant Table := Read (Path);
      Eps     : constant Long_Float := Ops.To_F64 (Ops.Epsilon);
      function Parse (Text : String) return Vec;
      function Parse (Text : String) return Vec is
         use type Vec;
         Comma : constant Natural := Ada.Strings.Fixed.Index (Text, ",");
      begin
         if Text = "-" then
            return [];
         elsif Comma = 0 then
            return [Real (Number (Text))];
         end if;
         return
           [Real (Number (Text (Text'First .. Comma - 1)))]
           & Parse (Text (Comma + 1 .. Text'Last));
      end Parse;
      function Vector (Code : Natural; Name : String) return Vec;
      function Vector (Code : Natural; Name : String) return Vec is
      begin
         for Row in 1 .. Row_Count (Cases) loop
            if Natural (Number (Cases, Row, 1)) = Code
              and then Field (Cases, Row, 2) = Name
            then
               return Parse (Field (Cases, Row, 3));
            end if;
         end loop;
         return [];
      end Vector;
      Checked : Natural := 0;
      function Near (Got : Real; Want, Scale : Long_Float) return Boolean;
      function Near (Got : Real; Want, Scale : Long_Float) return Boolean
      is (abs (Ops.To_F64 (Got) - Want) <= Scale * Eps * abs Want
          or else abs (Ops.To_F64 (Got) - Want) <= Scale * Eps);
      procedure Check (Row : Positive);
      procedure Check (Row : Positive) is
         Code : constant Natural := Natural (Number (Rows, Row, 2));
         Tc   : constant Vec := Vector (Code, "tc");
         Pc   : constant Vec := Vector (Code, "pc");
         Om   : constant Vec := Vector (Code, "omega");
         Cs   : constant N.Component_Array :=
           [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
         Z    : constant Vec := Vector (Code, "x");
         T    : constant Real := Real (Number (Rows, Row, 3));
         P    : constant Real := Real (Number (Rows, Row, 4));
         Ek   : constant Vec := Parse (Field (Rows, Row, 6));
         Ex   : constant Vec := Parse (Field (Rows, Row, 7));
         Ey   : constant Vec := Parse (Field (Rows, Row, 8));
         Want : constant Long_Float := Number (Rows, Row, 5);
         K    : Vec (Z'Range) := [others => 0.0];
         X    : Vec (Z'Range) := [others => 0.0];
         Y    : Vec (Z'Range) := [others => 0.0];
         K2   : Vec (Z'Range) := [others => 0.0];
         Low  : Boolean := False;
         High : Boolean := False;
      begin
         for V of Ek loop
            Low := Low or else V < 1.0;
            High := High or else V > 1.0;
         end loop;
         if not (Low and High) then
            return;
         end if;
         declare
            Got : constant N.Scalar_Result :=
              W.Wilson_Flash (Cs, Z, T, P, K, X, Y);
            Vf  : constant N.Scalar_Result :=
              W.Wilson_Vapor_Fraction (Cs, Z, T, P, K2);
         begin
            Assert (Got.Kind = Success, "flash row" & Row'Image);
            Assert (Vf.Kind = Success, "fraction row" & Row'Image);
            Assert (Near (Got.Value, Want, 32.0), "v row" & Row'Image);
            Assert (Near (Vf.Value, Want, 32.0), "v only row" & Row'Image);
            for I in Z'Range loop
               Assert
                 (Near (K (I), Ops.To_F64 (Ek (I)), 64.0),
                  "k row" & Row'Image);
               Assert
                 (Near (X (I), Ops.To_F64 (Ex (I)), 64.0),
                  "x row" & Row'Image);
               Assert
                 (Near (Y (I), Ops.To_F64 (Ey (I)), 64.0),
                  "y row" & Row'Image);
            end loop;
         end;
         Checked := Checked + 1;
      end Check;
      procedure Errors;
      procedure Errors is
         C  : constant N.Component := (190.564, 4.5992E6, 0.01142);
         D  : constant N.Component := (425.125, 3.796E6, 0.201);
         K  : Vec (1 .. 2) := [0.0, 0.0];
         X  : Vec (1 .. 2) := [0.0, 0.0];
         Y  : Vec (1 .. 2) := [0.0, 0.0];
         K1 : Vec (1 .. 1) := [0.0];
         E1 : constant N.Scalar_Result :=
           W.Wilson_Vapor_Fraction ([], [], 300.0, 1.0E5, K);
         E2 : constant N.Scalar_Result :=
           W.Wilson_Flash ([C, D], [0.4, 0.6], 0.0, 1.0E5, K, X, Y);
         E3 : constant N.Scalar_Result :=
           W.Wilson_Flash ([C, D], [0.4, 0.6], 300.0, -1.0, K, X, Y);
         E4 : constant N.Scalar_Result :=
           W.Wilson_Vapor_Fraction ([C, D], [0.4, 0.6], 300.0, 1.0E5, K1);
         E5 : constant N.Scalar_Result :=
           W.Wilson_Flash ([C, D], [0.0, 0.0], 300.0, 1.0E5, K, X, Y);
      begin
         Assert
           (E1.Kind = Invalid_Input and then E1.Fault.Name = "comps", "comps");
         Assert (E2.Kind = Invalid_Input and then E2.Fault.Name = "t", "t");
         Assert (E3.Kind = Invalid_Input and then E3.Fault.Name = "p", "p");
         Assert (E4.Kind = Invalid_Input and then E4.Fault.Name = "k", "k");
         Assert (E5.Kind = Invalid_Input and then E5.Fault.Name = "z", "z");
      end Errors;
   begin
      for Row in 1 .. Row_Count (Rows) loop
         if Field (Rows, Row, 1) = "wilson_flash" then
            Check (Row);
         end if;
      end loop;
      Assert (Checked > 0, "flash rows checked");
      Errors;
   end Run;
   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Long_Float);
   begin
      Check ("tests/data/wilson_flash.tsv");
   end Replay_F64;
   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Float);
   begin
      Check ("tests/data/wilson_flash_f32.tsv");
   end Replay_F32;
end Wilson_Flash_Tests;
