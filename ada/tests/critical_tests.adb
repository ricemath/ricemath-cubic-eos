with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Cubic_Eos.Critical;
with Ricemath_Cubic_Eos.Envelope;
with Ricemath_Cubic_Eos.Mixing;

package body Critical_Tests is
   use Ricemath_Cubic_Eos;
   use AUnit.Assertions;
   use Fixture_Reader;
   package N is new Numerics (Long_Float);
   package M is new Mixing (Long_Float, N);
   package Ev is new Envelope (Long_Float, N);
   package C is new Critical (Long_Float, N);
   use type C.Critical_Result;
   subtype Vec is N.Real_Array;
   use type Vec;
   Cases : constant Table := Read ("tests/fixtures/cases.tsv");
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
         return [Number (Text)];
      end if;
      return
        [Number (Text (Text'First .. Comma - 1))]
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
   function Near (Got, Want : Long_Float) return Boolean
   is (abs (Got - Want) <= 1.0E-5 * abs Want);
   --  Given full-envelope reference rows, when branches join, then the
   --  critical endpoint, ordering, normalized fractions and maxima agree.
   procedure Replay_Full
     (Mix : N.Mixture; Z, Want : Vec; Got : out C.Critical_Result);
   procedure Replay_Full
     (Mix : N.Mixture; Z, Want : Vec; Got : out C.Critical_Result)
   is
      Scratch :
        Vec
          (1
           .. Natural'Max (Ev.Work_Size (Z'Length), C.Work_Size (Z'Length))) :=
          [others => 0.0];
      Pts     : Ev.Point_Array (1 .. 2401);
      Inc     : Vec (1 .. 2401 * Z'Length) := [others => 0.0];
      Summary : Ev.Full_Envelope_Summary;
      Fault   : constant Error :=
        Ev.Full_Phase_Envelope
          (Mix,
           Z,
           Want (1) * 0.5,
           (1.0 / 32.0, 1200),
           Scratch,
           Pts,
           Inc,
           Summary);
      Total   : Long_Float := 0.0;
   begin
      Assert (Fault.Kind = Success, "full envelope " & Display (Fault));
      Got := (Summary.Critical.T, Summary.Critical.P, Summary.Critical.V);
      Assert
        (Summary.Critical_Index > 0
         and then Summary.Written > Summary.Critical_Index + 1,
         "both branches");
      for V of Z loop
         Total := Total + V;
      end loop;
      for J in 0 .. Z'Length - 1 loop
         Assert
           (abs (Inc (1 + Summary.Critical_Index * Z'Length + J)
                 - Z (Z'First + J) / Total)
            <= Long_Float'Model_Epsilon,
            "critical fractions equal normalized feed");
      end loop;
      Assert
        (Pts (1 + Summary.Critical_Index).T = Got.T
         and then Pts (1 + Summary.Critical_Index).Z_Liquid
                  = Pts (1 + Summary.Critical_Index).Z_Vapor,
         "joined critical sample");
      for I in 1 .. Summary.Written loop
         Assert
           (Pts (I).T <= Summary.Max_Temperature.T
            and then Pts (I).P <= Summary.Max_Pressure.P,
            "refined maxima bound samples");
      end loop;
   end Replay_Full;
   --  Given the critical rows of the reference data, when Critical_Point
   --  and Critical_Point_From run, then T, P and V agree at 1e-5 relative.
   procedure Replay (Object : in out Test) is
      pragma Unreferenced (Object);
      Rows  : constant Table := Read ("tests/data/critical_replay.tsv");
      Count : Natural := 0;
   begin
      for Row in 1 .. Row_Count (Rows) loop
         if Field (Rows, Row, 1)
            in "critical_point" | "critical_point_from" | "full_phase_envelope"
         then
            declare
               Code : constant Natural := Natural (Number (Rows, Row, 3));
               Tc   : constant Vec := Vector (Code, "tc");
               Pc   : constant Vec := Vector (Code, "pc");
               Om   : constant Vec := Vector (Code, "omega");
               Cs   : aliased constant N.Component_Array :=
                 [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
               Ks   : aliased constant Vec := Vector (Code, "kij");
               Z    : constant Vec := Vector (Code, "x");
               Mix  : N.Mixture;
               Init : constant Error :=
                 M.New_Mixture
                   (Family'Val (Natural (Number (Rows, Row, 2))),
                    Cs'Unchecked_Access,
                    Ks'Unchecked_Access,
                    Mix);
               Work : Vec (1 .. C.Work_Size (Tc'Length)) := [others => 0.0];
               Want : constant Vec :=
                 [Number (Rows, Row, 4),
                  Number (Rows, Row, 5),
                  Number (Rows, Row, 6)];
               Got  : C.Critical_Result := (0.0, 0.0, 0.0);
            begin
               if Field (Rows, Row, 1) = "full_phase_envelope" then
                  Replay_Full (Mix, Z, Want, Got);
               else
                  declare
                     Fault : constant Error :=
                       (if Field (Rows, Row, 1) = "critical_point"
                        then C.Critical_Point (Mix, Z, Work, Got)
                        else
                          C.Critical_Point_From
                            (Mix,
                             Z,
                             Want (1) * 1.01,
                             Want (3) * 1.01,
                             Work,
                             Got));
                  begin
                     Assert (Fault.Kind = Success, "solve row" & Row'Image);
                  end;
               end if;
               Assert (Init.Kind = Success, "mixture");
               Assert
                 (Near (Got.T, Want (1))
                  and Near (Got.P, Want (2))
                  and Near (Got.V, Want (3)),
                  "values row" & Row'Image);
               Count := Count + 1;
            end;
         end if;
      end loop;
      Assert (Count = 18, "row count");
   end Replay;
   --  Given bad input, when the critical functions run, then the caller
   --  gets Invalid_Input.
   procedure Invalid_Inputs (Object : in out Test) is
      pragma Unreferenced (Object);
      Tc   : constant Vec := Vector (2, "tc");
      Pc   : constant Vec := Vector (2, "pc");
      Om   : constant Vec := Vector (2, "omega");
      Cs   : aliased constant N.Component_Array :=
        [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
      Z    : constant Vec := Vector (2, "x");
      Mix  : N.Mixture;
      Init : constant Error :=
        M.New_Mixture (Srk, Cs'Unchecked_Access, null, Mix);
      Work : Vec (1 .. C.Work_Size (Tc'Length)) := [others => 0.0];
      Got  : C.Critical_Result := (0.0, 0.0, 0.0);
      Zero : constant Vec := [0.0] & Z (Z'First + 1 .. Z'Last);
   begin
      Assert (Init.Kind = Success, "mixture");
      Assert
        (C.Critical_Point_From (Mix, Z, -1.0, 1.0E-4, Work, Got).Kind
         = Invalid_Input,
         "guess");
      Assert (Got = (0.0, 0.0, 0.0), "no result on a bad guess");
      Assert
        (C.Critical_Point (Mix, Z, Work (1 .. 3), Got)
         = Invalid ("work", "the slice is too short"),
         "short work");
      Assert (Got = (0.0, 0.0, 0.0), "no result on short work");
      Assert
        (C.Critical_Point_From (Mix, Zero, 300.0, 1.0E-4, Work, Got)
         = Invalid ("z", "critical point needs positive amounts"),
         "zero amount");
      Assert (Got = (0.0, 0.0, 0.0), "no result on error");
      Assert (C.Work_Size (Natural'Last) = Natural'Last, "overflow");
   end Invalid_Inputs;
end Critical_Tests;
