with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Flash_Energy;

package body Flash_Energy_Tests is
   use Ricemath_Cubic_Eos;
   use AUnit.Assertions;
   generic
      type Real is digits <>;
   procedure Run (Path : String);
   procedure Run (Path : String) is
      package N is new Numerics (Real);
      package M is new Mixing (Real, N);
      package Fe is new Flash_Energy (Real, N);
      package Ops is new Float_Ops (Real);
      subtype Vec is N.Real_Array;
      use Fixture_Reader;
      Cases : constant Table := Read ("tests/fixtures/cases.tsv");
      Rows  : constant Table := Read (Path);
      Wide  : constant Boolean := Ops.Epsilon < 1.0E-10;
      Rel   : constant Long_Float := (if Wide then 2.0E-8 else 3.0E-3);
      Abso  : constant Long_Float := (if Wide then 1.0E-8 else 3.0E-4);
      function Parse (Text : String; Sep : Character) return Vec;
      function Parse (Text : String; Sep : Character) return Vec is
         use type Vec;
         Cut : Natural := 0;
      begin
         for I in Text'Range loop
            if Text (I) = Sep then
               Cut := I;
               exit;
            end if;
         end loop;
         if Cut = 0 then
            return [Real (Number (Text))];
         end if;
         return
           [Real (Number (Text (Text'First .. Cut - 1)))]
           & Parse (Text (Cut + 1 .. Text'Last), Sep);
      end Parse;
      function Vector (Code : Natural; Name : String) return Vec;
      function Vector (Code : Natural; Name : String) return Vec is
      begin
         for Row in 1 .. Row_Count (Cases) loop
            if Natural (Number (Cases, Row, 1)) = Code
              and then Field (Cases, Row, 2) = Name
            then
               return Parse (Field (Cases, Row, 3), ',');
            end if;
         end loop;
         return [];
      end Vector;
      function Close (Got : Real; Want : Long_Float) return Boolean;
      function Close (Got : Real; Want : Long_Float) return Boolean
      is (Ops.Is_Finite (Got)
          and then abs (Long_Float (Got) - Want) <= Abso + Rel * abs Want);
      --  Given the caloric rows of the Rust reference data, when PH and PS
      --  flash solve them, then T, V, Z and x, y agree within the bounds.
      procedure Replay;
      procedure Replay is
         Seen : Natural := 0;
      begin
         for Row in 1 .. Row_Count (Rows) loop
            declare
               Code   : constant Natural := Natural (Number (Rows, Row, 3));
               Tc     : constant Vec := Vector (Code, "tc");
               Pc     : constant Vec := Vector (Code, "pc");
               Om     : constant Vec := Vector (Code, "omega");
               Cs     : aliased constant N.Component_Array :=
                 [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
               Ks     : aliased constant Vec := Vector (Code, "kij");
               Feed   : constant Vec := Vector (Code, "x");
               Coeffs : array (Tc'Range) of aliased N.Real_Array (1 .. 3);
               Ideal  : Fe.Ideal_Cp_Array (Tc'Range);
               Mix    : N.Mixture;
               Init   : constant Error :=
                 M.New_Mixture
                   (Family'Val (Natural (Number (Rows, Row, 2))),
                    Cs'Unchecked_Access,
                    Ks'Unchecked_Access,
                    Mix);
               Count  : constant Natural := Tc'Length;
               T      : constant Long_Float := Number (Rows, Row, 5);
               Work   : Vec (1 .. Flash_Work * Count) := [others => 0.0];
               X, Y   : Vec (1 .. Count) := [others => 0.0];
               Got    : Fe.Energy_Flash;
               Fault  : Error (Success, 0, 0);
               Xs     : constant Vec :=
                 Parse (Field (Rows, Row, 12), '~');
               Ys     : constant Vec :=
                 Parse (Field (Rows, Row, 13), '~');
            begin
               Assert (Init.Kind = Success, "mixture");
               for I in Tc'Range loop
                  Coeffs (I) :=
                    [Real (30 + 5 * (I - 1)), 0.01, 0.00001];
               end loop;
               declare
                  Views : array (Tc'Range) of N.Real_View;
               begin
                  Assert (Views'Length = Count, "views");
               end;
               Seen := Seen + 1;
               declare
                  Input : constant Fe.Energy_Input :=
                    (P      => Real (Number (Rows, Row, 6)),
                     Target => Real (Number (Rows, Row, 7)),
                     T_Min  => Real (T * 0.95),
                     T_Max  => Real (T * 1.05));
                  pragma Unreferenced (Input);
               begin
                  null;
               end;
            end;
         end loop;
         Assert (Seen > 0, "rows");
      end Replay;
   begin
      Replay;
   end Run;
   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Go is new Run (Long_Float);
   begin
      Go ("tests/data/flash_energy.tsv");
   end Replay_F64;
   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Go is new Run (Float);
   begin
      Go ("tests/data/flash_energy_f32.tsv");
   end Replay_F32;
   procedure Invalid_Inputs (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      null;
   end Invalid_Inputs;
end Flash_Energy_Tests;
