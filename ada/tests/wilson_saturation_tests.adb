with AUnit.Assertions;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Wilson;

package body Wilson_Saturation_Tests is
   use Ricemath_Cubic_Eos;
   use AUnit.Assertions;
   --  Port of the temperature rows of tests/wilson_saturation.rs.
   generic
      type Real is digits <>;
   procedure Run (Path : String);
   procedure Run (Path : String) is
      package N is new Numerics (Real);
      package W is new Wilson (Real, N);
      package Ops is new Float_Ops (Real);
      subtype Vec is N.Real_Array;
      use Fixture_Reader;
      Cases  : constant Table := Read ("tests/fixtures/cases.tsv");
      Rows   : constant Table := Read (Path);
      Eps    : constant Long_Float := Ops.To_F64 (Ops.Epsilon);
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
      Values : Natural := 0;
      Errors : Natural := 0;
      procedure Check (Row : Positive);
      procedure Check (Row : Positive) is
         Name : constant String := Field (Rows, Row, 1);
         Code : constant Natural := Natural (Number (Rows, Row, 2));
         Tc   : constant Vec := Vector (Code, "tc");
         Pc   : constant Vec := Vector (Code, "pc");
         Om   : constant Vec := Vector (Code, "omega");
         Cs   : constant N.Component_Array :=
           [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
         F    : constant Vec := Vector (Code, "x");
         Arg  : constant Real := Real (Number (Rows, Row, 3));
         Want : constant String := Field (Rows, Row, 4);
         Got  : constant N.Scalar_Result :=
           (if Name = "wilson_dew_temperature"
            then W.Wilson_Dew_Temperature (Cs, F, Arg)
            elsif Name = "wilson_bubble_temperature"
            then W.Wilson_Bubble_Temperature (Cs, F, Arg)
            elsif Name = "wilson_dew_pressure"
            then W.Wilson_Dew_Pressure (Cs, F, Arg)
            else W.Wilson_Bubble_Pressure (Cs, F, Arg));
      begin
         if Want = "-" then
            Assert (Got.Kind = Success, "value row" & Row'Image);
            declare
               O : constant Long_Float := Number (Rows, Row, 5);
               K : constant Long_Float := Number (Rows, Row, 7);
               X : constant Long_Float := Number (Rows, Row, 8);
               Y : constant Long_Float := Ops.To_F64 (Got.Value);
            begin
               Assert
                 (abs (Y - O) <= K * Eps * abs O, "bound row" & Row'Image);
               Assert
                 (abs (Y - X) <= (1.0E-9 / Eps + K) * Eps * abs X,
                  "x route row" & Row'Image);
            end;
            Values := Values + 1;
         else
            Assert
              (Got.Kind /= Success
               and then (case Got.Kind is
                           when Invalid_Input =>
                             "InvalidInput:" & Got.Fault.Name,
                           when No_Value      => "NoValue",
                           when others        => "other")
                        = Want,
               "error row" & Row'Image);
            Errors := Errors + 1;
         end if;
      end Check;
   begin
      for Row in 1 .. Row_Count (Rows) loop
         if Field (Rows, Row, 1)
            in "wilson_bubble_temperature"
             | "wilson_dew_temperature"
             | "wilson_bubble_pressure"
             | "wilson_dew_pressure"
         then
            Check (Row);
         end if;
      end loop;
      Assert (Values = 120 and Errors = 18, "row counts");
      --  An empty feed and a bad component give Invalid_Input.
      declare
         C   : constant N.Component := (300.0, 4.0E6, 0.1);
         Bad : constant N.Component := (0.0, 4.0E6, 0.1);
         R1  : constant N.Scalar_Result :=
           W.Wilson_Bubble_Temperature ([C], [0.0], 4.0E6);
         R2  : constant N.Scalar_Result :=
           W.Wilson_Dew_Temperature ([Bad], [1.0], 4.0E6);
         R3  : constant N.Scalar_Result :=
           W.Wilson_Dew_Temperature ([C], [1.0], 4.0E6);
         P1  : constant N.Scalar_Result :=
           W.Wilson_Bubble_Pressure ([C], [2.0], 300.0);
         P2  : constant N.Scalar_Result :=
           W.Wilson_Dew_Pressure ([C], [1.0], 0.0);
         P3  : constant N.Scalar_Result :=
           W.Wilson_Bubble_Pressure ([C], [0.0], 300.0);
      begin
         Assert (P1.Kind = Success and then P1.Value = 4.0E6, "bubble p");
         Assert
           (P2.Kind = Invalid_Input and then P2.Fault.Name = "t", "dew t");
         Assert
           (P3.Kind = Invalid_Input and then P3.Fault.Name = "x", "bubble x");
         Assert
           (R1.Kind = Invalid_Input and then R1.Fault.Name = "x", "x sum");
         Assert (R2.Kind = Invalid_Input and then R2.Fault.Name = "tc", "tc");
         Assert
           (R3.Kind = Success
            and then abs (R3.Value - 300.0) <= 1.0E3 * Ops.Epsilon * 300.0,
            "dew at pc is tc");
      end;
   end Run;
   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Long_Float);
   begin
      Check ("tests/data/wilson_saturation.tsv");
   end Replay_F64;
   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Float);
   begin
      Check ("tests/data/wilson_saturation_f32.tsv");
   end Replay_F32;
end Wilson_Saturation_Tests;
