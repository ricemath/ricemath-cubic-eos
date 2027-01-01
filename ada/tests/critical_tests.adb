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
               Code    : constant Natural := Natural (Number (Rows, Row, 3));
               Tc      : constant Vec := Vector (Code, "tc");
               Pc      : constant Vec := Vector (Code, "pc");
               Om      : constant Vec := Vector (Code, "omega");
               Cs      : aliased constant N.Component_Array :=
                 [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
               Ks      : aliased constant Vec := Vector (Code, "kij");
               Z       : constant Vec := Vector (Code, "x");
               Mix     : N.Mixture;
               Init    : constant Error :=
                 M.New_Mixture
                   (Family'Val (Natural (Number (Rows, Row, 2))),
                    Cs'Unchecked_Access,
                    Ks'Unchecked_Access,
                    Mix);
               Work    : Vec (1 .. C.Work_Size (Tc'Length)) := [others => 0.0];
               Want    : constant Vec :=
                 [Number (Rows, Row, 4),
                  Number (Rows, Row, 5),
                  Number (Rows, Row, 6)];
               Pts     : Ev.Point_Array (1 .. 801);
               Inc     : Vec (1 .. 801 * Tc'Length) := [others => 0.0];
               Summary : Ev.Full_Envelope_Summary;
               Got     : C.Critical_Result := (0.0, 0.0, 0.0);
            begin
               if Field (Rows, Row, 1) = "full_phase_envelope" then
                  declare
                     Scratch :
                       Vec
                         (1
                          .. Natural'Max
                               (Ev.Work_Size (Tc'Length),
                                C.Work_Size (Tc'Length))) := [others => 0.0];
                     Fault   : constant Error :=
                       Ev.Full_Phase_Envelope
                         (Mix,
                          Z,
                          Want (1) * 0.7,
                          (1.0 / 32.0, 400),
                          Scratch,
                          Pts,
                          Inc,
                          Summary);
                  begin
                     Assert
                       (Fault.Kind = Success,
                        "full envelope row"
                        & Row'Image
                        & " written"
                        & Summary.Written'Image
                        & " "
                        & Display (Fault));
                     Got :=
                       (Summary.Critical.T,
                        Summary.Critical.P,
                        Summary.Critical.V);
                     Assert
                       (Summary.Written > Summary.Critical_Index + 1,
                        "both branches");
                     Assert
                       (Summary.Max_Temperature.T >= Got.T
                        and then Summary.Max_Pressure.P >= Got.P,
                        "extrema include critical");
                  end;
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
