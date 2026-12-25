with AUnit.Assertions;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Fugacity;

package body Mix_Saturation_Tests is
   use Ricemath_Cubic_Eos;
   use AUnit.Assertions;
   --  Port of the replay of tests/mix_saturation.rs over mix_saturation*.tsv.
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
      Lows   : constant array (0 .. 3) of Positive := [1, 2, 3, 2];
      Highs  : constant array (0 .. 3) of Positive := [2, 3, 4, 4];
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
      function Vector (Name : String) return Vec;
      function Vector (Name : String) return Vec is
      begin
         for Row in 1 .. Row_Count (Cases) loop
            if Natural (Number (Cases, Row, 1)) = 3
              and then Field (Cases, Row, 2) = Name
            then
               return Parse (Field (Cases, Row, 3));
            end if;
         end loop;
         return [];
      end Vector;
      Tc : constant Vec := Vector ("tc");
      Pc : constant Vec := Vector ("pc");
      Om : constant Vec := Vector ("omega");
      procedure Check (Row : Positive);
      procedure Check (Row : Positive) is
         Dew   : constant Boolean :=
           Field (Rows, Row, 1) = "dew_pressure";
         Part  : constant Natural := Natural (Number (Rows, Row, 3));
         Lo    : constant Positive := Lows (Part);
         Hi    : constant Positive := Highs (Part);
         Count : constant Positive := Hi - Lo + 1;
         Cs    : aliased constant N.Component_Array :=
           [for I in 1 .. Count
             => (Tc (Lo + I - 1), Pc (Lo + I - 1), Om (Lo + I - 1))];
         Mix   : N.Mixture;
         Feed  : Vec (1 .. Count) := [others => 1.0];
         T     : Real := Real (Number (Rows, Row, 4));
         Kind  : constant String := Field (Rows, Row, 5);
         Work  : Vec (1 .. Saturation_Work * Count + 1) := [others => 0.0];
         Dest  : Vec (1 .. Count + 1) := [others => -99.0];
         Wl    : Natural := Saturation_Work * Count;
         Ol    : Natural := Count;
      begin
         Assert
           (M.New_Mixture
              (Family'Val (Natural (Number (Rows, Row, 2))),
               Cs'Unchecked_Access,
               null,
               Mix).Kind
            = Success,
            "mixture row" & Row'Image);
         if Kind = "InvalidInput:x" then
            Feed (1) := -1.0;
         elsif Kind = "InvalidInput:t" then
            T := 0.0;
         elsif Kind = "InvalidInput:work" then
            Wl := Wl - 1;
         elsif Kind = "InvalidInput:y" then
            Ol := Count - 1;
         elsif Kind = "NoValue" then
            T := 1000.0;
         end if;
         declare
            Fc  : constant Vec := Feed;
            Res : constant N.Scalar_Result :=
              (if Dew
               then
                 F.Dew_Pressure
                   (Mix, Fc, T, Work (1 .. Wl), Dest (1 .. Ol))
               else
                 F.Bubble_Pressure
                   (Mix, Fc, T, Work (1 .. Wl), Dest (1 .. Ol)));
         begin
            if Kind /= "-" then
               Counts (2) := Counts (2) + 1;
               if Kind = "NoValue" then
                  Assert (Res.Kind = No_Value, "no value row" & Row'Image);
               else
                  Assert
                    (Res.Kind = Invalid_Input
                     and then "InvalidInput:" & Res.Fault.Name = Kind,
                     "error row" & Row'Image);
               end if;
               return;
            end if;
            Counts (if Dew then 1 else 0) :=
              Counts (if Dew then 1 else 0) + 1;
            Assert (Res.Kind = Success, "value row" & Row'Image);
            declare
               Want : constant Vec := Parse (Field (Rows, Row, 6));
               Alt  : constant Vec := Parse (Field (Rows, Row, 8));
               K    : constant Long_Float := Number (Rows, Row, 7);
               Eps  : constant Long_Float := Ops.To_F64 (Ops.Epsilon);
               Got  : Vec (1 .. Count + 1);
            begin
               Got (1) := Res.Value;
               Got (2 .. Count + 1) := Dest (1 .. Count);
               Assert
                 (Want'Length <= Count + 1 and then Alt'Length = Want'Length,
                  "length row" & Row'Image);
               for I in Want'Range loop
                  declare
                     O     : constant Long_Float := Long_Float (Want (I));
                     Bound : constant Long_Float := K * Eps * abs O;
                     X     : constant Long_Float := Long_Float (Alt (I));
                     G     : constant Long_Float := Long_Float (Got (I));
                  begin
                     Assert (abs (G - O) <= Bound, "bound row" & Row'Image);
                     Assert
                       (abs (X - O) <= 1.0E-8 * abs O,
                        "x bound row" & Row'Image);
                     Assert
                       (abs (G - X) <= Bound + abs (X - O),
                        "x compare row" & Row'Image);
                  end;
               end loop;
               Assert (Dest (Count + 1) = -99.0, "guard row");
               Assert (Work (Work'Last) = 0.0, "work guard row");
               declare
                  Back : constant N.Scalar_Result :=
                    (if Dew
                     then
                       F.Bubble_Pressure
                         (Mix, Fc, T, Work (1 .. Wl), Dest (1 .. Count))
                     else
                       F.Dew_Pressure
                         (Mix, Fc, T, Work (1 .. Wl), Dest (1 .. Count)));
               begin
                  Assert (Back.Kind = Success, "opposite row" & Row'Image);
                  Assert
                    ((if Dew then Res.Value <= Back.Value
                      else Back.Value <= Res.Value),
                     "order row" & Row'Image);
               end;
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
      Check ("tests/data/mix_saturation.tsv");
   end Replay_F64;
   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Float);
   begin
      Check ("tests/data/mix_saturation_f32.tsv");
   end Replay_F32;
end Mix_Saturation_Tests;
