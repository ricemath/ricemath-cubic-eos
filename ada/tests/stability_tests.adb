with AUnit.Assertions;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Fugacity;

package body Stability_Tests is
   use Ricemath_Cubic_Eos;
   use AUnit.Assertions;
   --  Port of the replay of tests/stability.rs over stability*.tsv.
   generic
      type Real is digits <>;
   procedure Run (Path : String);
   procedure Run (Path : String) is
      package N is new Numerics (Real);
      package M is new Mixing (Real, N);
      package F is new Fugacity (Real, N);
      package Ops is new Float_Ops (Real);
      subtype Vec is N.Real_Array;
      use Fixture_Reader;
      Cases  : constant Table := Read ("tests/fixtures/cases.tsv");
      Rows   : constant Table := Read (Path);
      Counts : array (0 .. 2) of Natural := [others => 0];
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
      procedure Check (Row : Positive);
      procedure Check (Row : Positive) is
         Code  : constant Natural := Natural (Number (Rows, Row, 3));
         Tc    : constant Vec := Vector (Code, "tc");
         Pc    : constant Vec := Vector (Code, "pc");
         Om    : constant Vec := Vector (Code, "omega");
         Cs    : aliased constant N.Component_Array :=
           [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
         Ks    : aliased constant Vec := Vector (Code, "kij");
         Count : constant Positive := Tc'Length;
         Mix   : N.Mixture;
         Z     : Vec := Vector (Code, "x");
         W     : Vec (1 .. Count) :=
           [for I in 1 .. Count => Z (Count + 1 - I)];
         T     : Real := Real (Number (Rows, Row, 4));
         P     : Real := Real (Number (Rows, Row, 5));
         Kind  : constant String := Field (Rows, Row, 6);
         Test  : constant Boolean := Field (Rows, Row, 1) = "stability_test";
         Work  : Vec (1 .. 6 * Count + 1) := [others => 0.0];
         Dest  : Vec (1 .. Count + 1) := [others => -99.0];
         Wl    : Natural := 6 * Count;
         Ol    : Natural := Count;
      begin
         Assert
           (M.New_Mixture
              (Family'Val (Natural (Number (Rows, Row, 2)) - 1),
               Cs'Unchecked_Access,
               (if Ks'Length = 0 then null else Ks'Unchecked_Access),
               Mix).Kind
            = Success,
            "mixture row" & Row'Image);
         if Kind = "InvalidInput:z" then
            Z := [for V of Z => 0.0];
         elsif Kind = "InvalidInput:w" then
            W := [for V of W => 0.0];
         elsif Kind = "InvalidInput:t" then
            T := 0.0;
         elsif Kind = "InvalidInput:p" then
            P := 0.0;
         elsif Kind = "InvalidInput:work" then
            Wl := 0;
         elsif Kind = "InvalidInput:out" then
            Ol := 0;
         end if;
         declare
            Zc  : constant Vec := Z;
            Res : constant N.Scalar_Result :=
              (if Test
               then
                 F.Stability_Test
                   (Mix, Zc, T, P, Work (1 .. Wl), Dest (1 .. Ol))
               else
                 F.Tangent_Plane_Distance
                   (Mix, Zc, W, T, P, Work (1 .. Wl)));
         begin
            if Kind /= "-" then
               Counts (2) := Counts (2) + 1;
               Assert
                 (Res.Kind = Invalid_Input
                  and then "InvalidInput:" & Res.Fault.Name = Kind,
                  "error row" & Row'Image);
               return;
            end if;
            Counts (if Test then 1 else 0) :=
              Counts (if Test then 1 else 0) + 1;
            Assert (Res.Kind = Success, "value row" & Row'Image);
            declare
               Scale : constant Long_Float := Number (Rows, Row, 8);
               Bound : constant Long_Float :=
                 Number (Rows, Row, 9) * Long_Float (Ops.Epsilon) * Scale;
               Got   : constant Long_Float := Long_Float (Res.Value);
            begin
               Assert
                 (abs (Got - Number (Rows, Row, 7)) <= Bound,
                  "bound row" & Row'Image);
               Assert
                 (abs (Got - Number (Rows, Row, 10))
                  <= Bound + 1.0E-7 * Long_Float'Max (Scale, 1.0),
                  "x bound row" & Row'Image);
               if Test then
                  declare
                     Want : constant Vec := Parse (Field (Rows, Row, 11));
                     Tol  : constant Long_Float :=
                       (if Real'Machine_Mantissa = 53 then 1.0E-7 else 1.0E-3);
                  begin
                     for I in Want'Range loop
                        Assert
                          (abs (Long_Float (Dest (I)) - Long_Float (Want (I)))
                           < Tol,
                           "composition row" & Row'Image);
                     end loop;
                     Assert (Dest (Count + 1) = -99.0, "guard row");
                  end;
               end if;
               Assert (Work (6 * Count + 1) = 0.0, "work guard row");
            end;
         end;
      end Check;
   begin
      for Row in 1 .. Row_Count (Rows) loop
         Check (Row);
      end loop;
      Assert (Counts (0) > 0 and then Counts (1) > 0, "value rows");
      Assert (Counts (2) > 0, "error rows");
   end Run;
   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Long_Float);
   begin
      Check ("tests/data/stability.tsv");
   end Replay_F64;
   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Float);
   begin
      Check ("tests/data/stability_f32.tsv");
   end Replay_F32;
end Stability_Tests;
