with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Cubic_Eos.Envelope;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Mixing;

package body Envelope_Tests is
   use Ricemath_Cubic_Eos;
   use AUnit.Assertions;
   use Fixture_Reader;
   generic
      type Real is digits <>;
      Precision : String;
   procedure Run;
   procedure Run is
      package N is new Numerics (Real);
      package M is new Mixing (Real, N);
      package Ev is new Envelope (Real, N);
      package Ops is new Float_Ops (Real);
      subtype Vec is N.Real_Array;
      use type Vec;
      Cases : constant Table := Read ("tests/fixtures/cases.tsv");
      Rows  : constant Table := Read ("tests/data/envelope.tsv");
      function Parse (Text : String) return Vec;
      function Parse (Text : String) return Vec is
         Comma : Natural := 0;
      begin
         for I in Text'Range loop
            if Text (I) = ',' then
               Comma := I;
               exit;
            end if;
         end loop;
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
      Tc    : constant Vec := Vector (2, "tc");
      Pc    : constant Vec := Vector (2, "pc");
      Om    : constant Vec := Vector (2, "omega");
      Cs    : aliased constant N.Component_Array :=
        [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
      Ks    : aliased constant Vec := Vector (2, "kij");
      Z     : constant Vec := Vector (2, "x");
      Count : constant Natural := Tc'Length;
      --  Given the envelope rows of the reference data, when both
      --  functions run, then each sample meets 32768 eps relative.
      procedure Replay_Group (Family_Code, Branch : Natural; Plain : Boolean);
      procedure Replay_Group (Family_Code, Branch : Natural; Plain : Boolean)
      is
         Mix  : N.Mixture;
         Init : constant Error :=
           M.New_Mixture
             (Family'Val (Family_Code),
              Cs'Unchecked_Access,
              Ks'Unchecked_Access,
              Mix);
         Work : constant Vec (1 .. Ev.Work_Size (Count)) := [others => 0.0];
         Pts  : Ev.Point_Array (1 .. 8) := [others => (0.0, 0.0, 0.0, 0.0)];
         Inc  : Vec (1 .. 8 * Count) := [others => 0.0];
         Sum  : Ev.Envelope_Summary;
         Opts : Ev.Envelope_Options := Ev.Default_Options (8);
         Seen : Natural := 0;
         Name : constant String :=
           (if Plain then "phase_envelope" else "phase_envelope_with_options");
      begin
         Assert (Init.Kind = Success, "mixture");
         if Branch = 1 then
            Opts.Branch := Ev.Dew;
         end if;
         declare
            Fault : constant Error :=
              (if Plain
               then Ev.Phase_Envelope (Mix, Z, 180.0, Work, Pts, Inc, Sum)
               else
                 Ev.Phase_Envelope_With_Options
                   (Mix, Z, 180.0, Opts, Work, Pts, Inc, Sum));
         begin
            Assert (Fault.Kind = Success, Name & " solve " & Fault.Kind'Image);
         end;
         Assert (Sum.Written = 8, "written");
         for Row in 1 .. Row_Count (Rows) loop
            if Field (Rows, Row, 1) = Name
              and then Natural (Number (Rows, Row, 2)) = Family_Code
              and then Natural (Number (Rows, Row, 4)) = Branch
              and then Field (Rows, Row, 5) = Precision
            then
               declare
                  Index  : constant Natural := Natural (Number (Rows, Row, 6));
                  Oracle : constant Vec := Parse (Field (Rows, Row, 8));
                  Actual : constant Vec :=
                    [Pts (1 + Index).T, Pts (1 + Index).P]
                    & Inc (1 + Index * Count .. (Index + 1) * Count);
               begin
                  for I in Oracle'Range loop
                     Assert
                       (abs (Long_Float (Actual (I)) - Long_Float (Oracle (I)))
                        <= 32768.0
                           * Long_Float (Ops.Epsilon)
                           * abs Long_Float (Oracle (I)),
                        Name & " row" & Row'Image & " col" & I'Image);
                  end loop;
                  Seen := Seen + 1;
               end;
            end if;
         end loop;
         Assert (Seen = 8, "rows seen" & Seen'Image);
      end Replay_Group;
   begin
      for Fam in 1 .. 3 loop
         for Branch in 0 .. 1 loop
            Replay_Group (Fam, Branch, False);
            if Branch = 0 then
               Replay_Group (Fam, 0, True);
            end if;
         end loop;
      end loop;
   end Run;
   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Go is new Run (Long_Float, "64");
   begin
      Go;
   end Replay_F64;
   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Go is new Run (Float, "32");
   begin
      Go;
   end Replay_F32;
   --  Given a bad input, when an envelope function runs, then the caller
   --  gets Invalid_Input and nothing is written.
   procedure Invalid_Inputs (Object : in out Test) is
      pragma Unreferenced (Object);
      package N is new Numerics (Long_Float);
      package M is new Mixing (Long_Float, N);
      package Ev is new Envelope (Long_Float, N);
      Cs   : aliased constant N.Component_Array :=
        [(190.564, 4.5992E6, 0.011), (425.125, 3.796E6, 0.201)];
      Z    : constant N.Real_Array := [0.4, 0.6];
      Mix  : N.Mixture;
      Init : constant Error :=
        M.New_Mixture (Srk, Cs'Unchecked_Access, null, Mix);
      Work : constant N.Real_Array (1 .. Ev.Work_Size (2)) := [others => 0.0];
      Pts  : Ev.Point_Array (1 .. 2) := [others => (0.0, 0.0, 0.0, 0.0)];
      Inc  : N.Real_Array (1 .. 4) := [others => 0.0];
      Sum  : Ev.Envelope_Summary;
      Bad  : Ev.Envelope_Options := Ev.Default_Options (2);
   begin
      Assert (Init.Kind = Success, "mixture");
      Bad.Step := 2.0;
      Assert
        (Ev.Phase_Envelope_With_Options
           (Mix, Z, 180.0, Bad, Work, Pts, Inc, Sum)
           .Kind
         = Invalid_Input,
         "step");
      Assert (Sum.Written = 0, "nothing written on a bad step");
      Assert
        (Ev.Phase_Envelope (Mix, Z, -1.0, Work, Pts, Inc, Sum).Kind
         = Invalid_Input,
         "t");
      Assert
        (Ev.Phase_Envelope (Mix, Z, 180.0, Work (1 .. 4), Pts, Inc, Sum)
         = Invalid ("work", "the slice is too short"),
         "work");
      Assert
        (Ev.Phase_Envelope (Mix, Z, 180.0, Work, Pts, Inc (1 .. 1), Sum)
         = Invalid ("incipient", "the slice is too short"),
         "incipient");
      Assert
        (Ev.Phase_Envelope (Mix, Z (1 .. 1), 180.0, Work, Pts, Inc, Sum).Kind
         = Invalid_Input,
         "z");
      Assert (Ev.Work_Size (Natural'Last) = Natural'Last, "overflow");
   end Invalid_Inputs;
   procedure Full_Invalid_Inputs (Object : in out Test) is
      pragma Unreferenced (Object);
      package N is new Numerics (Long_Float);
      package M is new Mixing (Long_Float, N);
      package Ev is new Envelope (Long_Float, N);
      Cs      : aliased constant N.Component_Array :=
        [(190.564, 4.5992E6, 0.011), (425.125, 3.796E6, 0.201)];
      Mix     : N.Mixture;
      Init    : constant Error :=
        M.New_Mixture (Pr, Cs'Unchecked_Access, null, Mix);
      Work    : N.Real_Array (1 .. 100) := [others => 0.0];
      Pts     : Ev.Point_Array (1 .. 3);
      Inc     : N.Real_Array (1 .. 6) := [others => 0.0];
      Summary : Ev.Full_Envelope_Summary;
      function Check
        (Z                : N.Real_Array;
         T, Step          : Long_Float;
         Points           : Natural;
         Wlen, Plen, Ilen : Natural) return Error;
      function Check
        (Z                : N.Real_Array;
         T, Step          : Long_Float;
         Points           : Natural;
         Wlen, Plen, Ilen : Natural) return Error is
      begin
         return
           Ev.Full_Phase_Envelope
             (Mix,
              Z,
              T,
              (Step, Points),
              Work (1 .. Wlen),
              Pts (1 .. Plen),
              Inc (1 .. Ilen),
              Summary);
      end Check;
   begin
      Assert (Init.Kind = Success, "mixture");
      Assert
        (Check ([0.4], 250.0, 0.1, 1, 100, 3, 6).Kind = Invalid_Input, "z");
      Assert
        (Check ([0.4, 0.6], 0.0, 0.1, 1, 100, 3, 6).Kind = Invalid_Input, "t");
      Assert
        (Check ([0.4, 0.6], 250.0, -0.1, 1, 100, 3, 6).Kind = Invalid_Input,
         "step");
      Assert
        (Check ([0.4, 0.6], 250.0, 0.1, 0, 100, 3, 6).Kind = Invalid_Input,
         "points");
      Assert
        (Check ([0.4, 0.6], 250.0, 0.1, 1, 1, 3, 6).Kind = Invalid_Input,
         "work");
      Assert
        (Check ([0.4, 0.6], 250.0, 0.1, 1, 100, 2, 6).Kind = Invalid_Input,
         "out");
      Assert
        (Check ([0.4, 0.6], 250.0, 0.1, 1, 100, 3, 1).Kind = Invalid_Input,
         "incipient");
      Assert (Summary.Written = 0, "no output on invalid inputs");
      Assert
        (Check ([0.4, 0.6], 250.0, 0.01, 1, 100, 3, 6).Kind = No_Convergence,
         "one sample cannot reach critical target");
   end Full_Invalid_Inputs;
end Envelope_Tests;
