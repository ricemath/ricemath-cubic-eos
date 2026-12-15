with AUnit.Assertions;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Replay_Helper;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Flash;

package body Flash_Tests is
   use Ricemath_Cubic_Eos;
   use AUnit.Assertions;
   generic
      type Real is digits <>;
   procedure Run (Path : String);
   procedure Run (Path : String) is
      package N is new Numerics (Real);
      package M is new Mixing (Real, N);
      package Fl is new Flash (Real, N);
      package Ops is new Float_Ops (Real);
      package R is new Replay_Helper (Real, Ops.Epsilon);
      subtype Vec is N.Real_Array;
      use Fixture_Reader;
      Cases : constant Table := Read ("tests/fixtures/cases.tsv");
      Rows  : constant Table := Read (Path);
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
      function Outcome (Fault : Error) return R.Outcome;
      function Outcome (Fault : Error) return R.Outcome is
         Text : constant String :=
           (case Fault.Kind is
              when Success        => "",
              when Invalid_Input  => "InvalidInput:" & Fault.Name,
              when No_Value       => "NoValue",
              when No_Convergence => "NoConvergence");
      begin
         return (Text'Length, 0.0, Text);
      end Outcome;
      --  Build the mixture of a case and flash its scaled feed.
      procedure Solve
        (Code   : Natural;
         T, P   : Real;
         Scale  : Real;
         Bad    : out Boolean;
         Result : out N.Flash;
         X, Y   : in out Vec);
      procedure Solve
        (Code   : Natural;
         T, P   : Real;
         Scale  : Real;
         Bad    : out Boolean;
         Result : out N.Flash;
         X, Y   : in out Vec)
      is
         Tc   : constant Vec := Vector (Code, "tc");
         Pc   : constant Vec := Vector (Code, "pc");
         Om   : constant Vec := Vector (Code, "omega");
         Cs   : aliased constant N.Component_Array :=
           [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
         Ks   : aliased constant Vec := Vector (Code, "kij");
         Feed : constant Vec := [for V of Vector (Code, "x") => Scale * V];
         Mix  : N.Mixture;
         Init : constant Error :=
           M.New_Mixture (Pr, Cs'Unchecked_Access, Ks'Unchecked_Access, Mix);
         Work : Vec (1 .. Flash_Work * Tc'Length) := [others => 0.0];
      begin
         Bad := True;
         Result := (Single, 0.0, 0.0, 0.0, 0);
         if Init.Kind = Success then
            Bad :=
              Fl.Pt_Flash (Mix, Feed, T, P, Work, X, Y, Result).Kind
              /= Success;
         end if;
      end Solve;
      function Call (A : R.Real_Array) return R.Outcome;
      function Call (A : R.Real_Array) return R.Outcome is
         Code  : constant Natural := Natural (A (2));
         Tc    : constant Vec := Vector (Code, "tc");
         Pc    : constant Vec := Vector (Code, "pc");
         Om    : constant Vec := Vector (Code, "omega");
         Cs    : aliased constant N.Component_Array :=
           [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
         Ks    : aliased constant Vec := Vector (Code, "kij");
         Feed  : constant Vec := Vector (Code, "x");
         Mix   : N.Mixture;
         Init  : constant Error :=
           M.New_Mixture
             (Family'Val (Integer (A (1))),
              Cs'Unchecked_Access,
              Ks'Unchecked_Access,
              Mix);
         Work  : Vec (4 .. 3 + Flash_Work * Tc'Length) := [others => 0.0];
         X     : Vec (7 .. 6 + Tc'Length) := [others => 0.0];
         Y     : Vec (2 .. 1 + Tc'Length) := [others => 0.0];
         Out_F : N.Flash;
         Idx   : constant Natural := Natural (A (5));
         Count : constant Natural := Tc'Length;
      begin
         if Init.Kind /= Success then
            return Outcome (Init);
         end if;
         declare
            Fault : constant Error :=
              Fl.Pt_Flash (Mix, Feed, A (3), A (4), Work, X, Y, Out_F);
         begin
            if Fault.Kind /= Success then
               return Outcome (Fault);
            end if;
         end;
         return
           (0,
            (case Idx is
               when 0      => Out_F.V,
               when 1      => Real (Flash_Phase'Pos (Out_F.Phase)),
               when 2      => Out_F.Z_Liquid,
               when 3      => Out_F.Z_Vapor,
               when others =>
                 (if Idx < 4 + Count
                  then X (7 + Idx - 4)
                  else Y (2 + Idx - 4 - Count))),
            "");
      end Call;
      --  Given PR states of cases 2, 4, 8, when flashed, then x and y
      --  balance the feed and V stays under feed scaling.
      procedure Properties;
      procedure Properties is
         Checked : Natural := 0;
      begin
         for Row in 1 .. Row_Count (Rows) loop
            if Field (Rows, Row, 1) = "pt_flash"
              and then Number (Rows, Row, 2) = 2.0
              and then Number (Rows, Row, 6) = 0.0
              and then Natural (Number (Rows, Row, 3)) in 2 | 4 | 8
            then
               declare
                  Code   : constant Natural := Natural (Number (Rows, Row, 3));
                  Feed   : constant Vec := Vector (Code, "x");
                  T      : constant Real := Real (Number (Rows, Row, 4));
                  P      : constant Real := Real (Number (Rows, Row, 5));
                  X, Y   : Vec (1 .. Feed'Length) := [others => 0.0];
                  X3, Y3 : Vec (1 .. Feed'Length) := [others => 0.0];
                  F1, F3 : N.Flash;
                  Bad    : Boolean;
                  Sum    : constant Real := Feed'Reduce ("+", 0.0);
                  Sx, Sy : Real := 0.0;
               begin
                  Solve (Code, T, P, 1.0, Bad, F1, X, Y);
                  if not Bad and then F1.Phase = Two_Phase then
                     Checked := Checked + 1;
                     Assert (F1.Iterations in 1 .. 500, "iteration count");
                     for I in Feed'Range loop
                        Assert
                          (abs ((1.0 - F1.V)
                                * X (I)
                                + F1.V * Y (I)
                                - Feed (I) / Sum)
                           <= 64.0 * Ops.Epsilon * Feed (I) / Sum,
                           "balance");
                        Sx := Sx + X (I);
                        Sy := Sy + Y (I);
                     end loop;
                     Assert (abs (Sx - 1.0) <= 64.0 * Ops.Epsilon, "x sum");
                     Assert (abs (Sy - 1.0) <= 64.0 * Ops.Epsilon, "y sum");
                     Solve (Code, T, P, 3.0, Bad, F3, X3, Y3);
                     Assert (not Bad and then F3.Phase = F1.Phase, "scaled");
                     Assert (abs (F3.V - F1.V) <= 1.0E-3, "scaled V");
                  end if;
               end;
            end if;
         end loop;
         Assert (Checked >= 3, "two-phase states checked");
      end Properties;
      --  Given a feed above its dew point, when flashed, then V is 1 and
      --  x = y = z / sum(z); short work, x or y name the input.
      procedure Vapor_And_Slices;
      procedure Vapor_And_Slices is
         Tc    : constant Vec := Vector (2, "tc");
         Pc    : constant Vec := Vector (2, "pc");
         Om    : constant Vec := Vector (2, "omega");
         Cs    : aliased constant N.Component_Array :=
           [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
         Feed  : constant Vec := Vector (2, "x");
         Mix   : N.Mixture;
         Init  : constant Error :=
           M.New_Mixture (Pr, Cs'Unchecked_Access, null, Mix);
         Count : constant Natural := Tc'Length;
         Work  : Vec (1 .. Flash_Work * Count) := [others => 0.0];
         X, Y  : Vec (1 .. Count + 1) := [others => -1.0];
         Out_F : N.Flash;
         Sum   : constant Real := Feed'Reduce ("+", 0.0);
         Short : constant String := "the slice is too short";
         Nan   : constant Real := Real (Number ("nan"));
      begin
         Assert (Init.Kind = Success, "mixture");
         Assert
           (Fl.Pt_Flash (Mix, Feed, 450.0, 1.0E5, Work, X, Y, Out_F).Kind
            = Success,
            "vapor flash");
         Assert
           (Out_F.Phase = Vapor
            and Out_F.V = 1.0
            and Out_F.Z_Liquid = Out_F.Z_Vapor,
            "vapor result");
         for I in 1 .. Count loop
            Assert (X (I) = Feed (I) / Sum and X (I) = Y (I), "x = y = z");
         end loop;
         Assert (X (Count + 1) = -1.0 and Y (Count + 1) = -1.0, "tails");
         Assert
           (Fl.Pt_Flash
              (Mix,
               Feed,
               450.0,
               1.0E5,
               Work (1 .. Flash_Work * Count - 1),
               X,
               Y,
               Out_F)
            = Invalid ("work", Short),
            "short work");
         Assert
           (Fl.Pt_Flash
              (Mix, Feed, 450.0, 1.0E5, Work, X (1 .. Count - 1), Y, Out_F)
            = Invalid ("x", Short),
            "short x");
         Assert
           (Fl.Pt_Flash
              (Mix, Feed, 450.0, 1.0E5, Work, X, Y (1 .. Count - 1), Out_F)
            = Invalid ("y", Short),
            "short y");
         Assert
           (Fl.Pt_Flash (Mix, Feed, Nan, Nan, Work, X, Y, Out_F).Kind
            = Invalid_Input,
            "t checked first");
      end Vapor_And_Slices;
      Got   : constant R.Report :=
        R.Replay (Rows, "pt_flash", Call'Unrestricted_Access);
   begin
      Assert
        (Got.Failures = 0,
         "pt_flash first failed line" & Got.First_Fault'Image);
      Assert
        (Got.Rows = 293 and Got.Error_Rows = 13 and Got.X_Rows = 233,
         "pt_flash row counts");
      Properties;
      Vapor_And_Slices;
   end Run;
   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Replay is new Run (Long_Float);
   begin
      Replay ("tests/fixtures/values.tsv");
   end Replay_F64;
   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Replay is new Run (Float);
   begin
      Replay ("tests/fixtures/values_f32.tsv");
   end Replay_F32;
end Flash_Tests;
