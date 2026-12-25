with AUnit.Assertions;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Flash;

package body Flash_Stable_Tests is
   use Ricemath_Cubic_Eos;
   use AUnit.Assertions;
   --  Port of tests/flash_stable.rs: the reference rows, the error order and
   --  the stable pure feed.
   generic
      type Real is digits <>;
   procedure Run (Path : String);
   procedure Run (Path : String) is
      package N is new Numerics (Real);
      package M is new Mixing (Real, N);
      package F is new Flash (Real, N);
      package Ops is new Float_Ops (Real);
      subtype Vec is N.Real_Array;
      use type Vec;
      use type N.Iteration_Count;
      use Fixture_Reader;
      Cases : constant Table := Read ("tests/fixtures/cases.tsv");
      Rows  : constant Table := Read (Path);
      Mine  : constant String :=
        (if Real'Machine_Mantissa = 53 then "64" else "32");
      Seen  : Natural := 0;
      function Parse (Text : String) return Vec;
      function Parse (Text : String) return Vec is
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
         Z     : constant Vec := Vector (Code, "x");
         Work  : Vec (1 .. Count * (Count + 12) + 1) := [others => 0.0];
         Dx    : Vec (1 .. Count + 1) := [others => 0.0];
         Dy    : Vec (1 .. Count + 1) := [others => 0.0];
         Res   : N.Flash;
      begin
         Assert
           (M.New_Mixture
              (Family'Val (Natural (Number (Rows, Row, 2))),
               Cs'Unchecked_Access,
               (if Ks'Length = 0 then null else Ks'Unchecked_Access),
               Mix)
              .Kind
            = Success,
            "mixture row" & Row'Image);
         declare
            Fault : constant Error :=
              F.Pt_Flash_Stable
                (Mix,
                 Z,
                 Real (Number (Rows, Row, 4)),
                 Real (Number (Rows, Row, 5)),
                 Work,
                 Dx (1 .. Count),
                 Dy (1 .. Count),
                 Res);
         begin
            Assert (Fault.Kind = Success, "flash row" & Row'Image);
         end;
         Assert (Res.Phase = Two_Phase, "phase row" & Row'Image);
         declare
            Got : constant Vec :=
              [Res.V, Res.Z_Liquid, Res.Z_Vapor]
              & Dx (1 .. Count)
              & Dy (1 .. Count);
            K   : constant Long_Float := Number (Rows, Row, 7);
            Eps : constant Long_Float := Ops.To_F64 (Ops.Epsilon);
         begin
            for Col in 8 .. 9 loop
               declare
                  Want : constant Vec := Parse (Field (Rows, Row, Col));
               begin
                  for I in Want'Range loop
                     Assert
                       (abs (Long_Float (Got (I)) - Long_Float (Want (I)))
                        <= K * Eps * abs Long_Float (Want (I)),
                        "bound row" & Row'Image & " col" & Col'Image);
                  end loop;
               end;
            end loop;
         end;
         Assert (Dx (Count + 1) = 0.0 and then Dy (Count + 1) = 0.0, "guard");
         Assert (Work (Work'Last) = 0.0, "work guard row");
         Seen := Seen + 1;
      end Check;
      procedure Errors;
      procedure Errors is
         Tc    : constant Vec := Vector (2, "tc");
         Pc    : constant Vec := Vector (2, "pc");
         Om    : constant Vec := Vector (2, "omega");
         Cs    : aliased constant N.Component_Array :=
           [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
         Mix   : N.Mixture;
         Names : constant array (1 .. 6) of String (1 .. 1) :=
           ["z", "t", "p", "w", "x", "y"];
         Full  : constant array (1 .. 6) of String (1 .. 4) :=
           ["z   ", "t   ", "p   ", "work", "x   ", "y   "];
      begin
         pragma Unreferenced (Names);
         Assert
           (M.New_Mixture (Pr, Cs'Unchecked_Access, null, Mix).Kind = Success,
            "error mixture");
         for Which in Full'Range loop
            declare
               Name : constant String :=
                 Ada.Strings.Fixed.Trim (Full (Which), Ada.Strings.Both);
               Z    : constant Vec :=
                 (if Which = 1 then [0.0, 0.0] else [0.5, 0.5]);
               T    : constant Real := (if Which = 2 then 0.0 else 300.0);
               P    : constant Real := (if Which = 3 then 0.0 else 1.0E6);
               Work : Vec (1 .. 28) := [others => 0.0];
               Dx   : Vec (1 .. 2) := [others => 0.0];
               Dy   : Vec (1 .. 2) := [others => 0.0];
               Res  : N.Flash;
               Last : constant Natural := (if Which = 4 then 0 else 28);
               Xl   : constant Natural := (if Which = 5 then 0 else 2);
               Yl   : constant Natural := (if Which = 6 then 0 else 2);
               Got  : constant Error :=
                 F.Pt_Flash_Stable
                   (Mix,
                    Z,
                    T,
                    P,
                    Work (1 .. Last),
                    Dx (1 .. Xl),
                    Dy (1 .. Yl),
                    Res);
            begin
               Assert
                 (Got.Kind = Invalid_Input and then Got.Name = Name,
                  "error order " & Name);
            end;
         end loop;
      end Errors;
      procedure Stable_Pure;
      procedure Stable_Pure is
         Tc   : constant Vec := Vector (2, "tc");
         Pc   : constant Vec := Vector (2, "pc");
         Om   : constant Vec := Vector (2, "omega");
         Cs   : aliased constant N.Component_Array :=
           [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
         Mix  : N.Mixture;
         Work : Vec (1 .. 28) := [others => 0.0];
         Dx   : Vec (1 .. 2) := [others => 0.0];
         Dy   : Vec (1 .. 2) := [others => 0.0];
         Res  : N.Flash;
      begin
         Assert
           (M.New_Mixture (Pr, Cs'Unchecked_Access, null, Mix).Kind = Success,
            "pure mixture");
         Assert
           (F.Pt_Flash_Stable
              (Mix, [2.0, 0.0], 300.0, 1.0E5, Work, Dx, Dy, Res)
              .Kind
            = Success,
            "pure flash");
         Assert (Res.Phase = Single, "single phase");
         Assert (Res.V /= Res.V, "v is not a number");
         Assert (Res.Iterations = 0, "no iterations");
         Assert (Dx = Dy and then Dx (1) = 1.0 and then Dx (2) = 0.0, "x = y");
      end Stable_Pure;
   begin
      for Row in 1 .. Row_Count (Rows) loop
         if Field (Rows, Row, 1) = "pt_flash_stable"
           and then Field (Rows, Row, 6) = Mine
         then
            Check (Row);
         end if;
      end loop;
      Assert (Seen = 17, "reference rows");
      Errors;
      Stable_Pure;
   end Run;
   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Long_Float);
   begin
      Check ("tests/data/flash_stable.tsv");
   end Replay_F64;
   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Float);
   begin
      Check ("tests/data/flash_stable.tsv");
   end Replay_F32;
end Flash_Stable_Tests;
