with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Fugacity;

package body Pure_Saturation_Tests is
   use Ricemath_Cubic_Eos;
   use AUnit.Assertions;
   --  Port of the replay of tests/pure_saturation.rs.
   generic
      type Real is digits <>;
   procedure Run (Path : String);
   procedure Run (Path : String) is
      package N is new Numerics (Real);
      package F is new Fugacity (Real, N);
      package Ops is new Float_Ops (Real);
      use Fixture_Reader;
      Rows  : constant Table := Read (Path);
      Seen  : Natural := 0;
      Fails : Natural := 0;
      procedure Check (Row : Positive);
      procedure Check (Row : Positive) is
         Name   : constant String := Field (Rows, Row, 1);
         Model  : constant Family :=
           Family'Val (Natural (Number (Rows, Row, 2)));
         Comp   : constant N.Component :=
           (Real (Number (Rows, Row, 3)),
            Real (Number (Rows, Row, 4)),
            Real (Number (Rows, Row, 5)));
         Arg    : constant Real := Real (Number (Rows, Row, 6));
         Kind   : constant String := Field (Rows, Row, 8);
         Zl, Zv : Real;
         Kd     : Status_Kind := Success;
         Text   : String (1 .. 80) := [others => ' '];
         Len    : Natural := 0;
         Got    : Real := 0.0;
         procedure Keep (Fault : Error);
         procedure Keep (Fault : Error) is
            Label : constant String :=
              (if Fault.Kind = Invalid_Input
               then "InvalidInput:" & Fault.Name
               else "");
         begin
            Kd := Fault.Kind;
            Len := Label'Length;
            Text (1 .. Len) := Label;
         end Keep;
      begin
         if Name = "saturation_pressure" then
            declare
               R : constant N.Scalar_Result :=
                 F.Saturation_Pressure (Model, Comp, Arg);
            begin
               if R.Kind = Success then
                  Got := R.Value;
               else
                  Keep (R.Fault);
               end if;
            end;
         elsif Name = "saturation_temperature" then
            declare
               R : constant N.Scalar_Result :=
                 F.Saturation_Temperature (Model, Comp, Arg);
            begin
               if R.Kind = Success then
                  Got := R.Value;
               else
                  Keep (R.Fault);
               end if;
            end;
         else
            Keep (F.Saturation_Z (Model, Comp, Arg, Zl, Zv));
            Got := (if Number (Rows, Row, 7) = 0.0 then Zl else Zv);
         end if;
         Seen := Seen + 1;
         if Kind = "-" then
            Assert (Kd = Success, "value row" & Row'Image);
            declare
               Bound : constant Long_Float :=
                 Number (Rows, Row, 11)
                 * Long_Float (Ops.Epsilon)
                 * Number (Rows, Row, 10);
            begin
               if abs (Long_Float (Got) - Number (Rows, Row, 9)) > Bound then
                  Fails := Fails + 1;
               end if;
            end;
         elsif Kind = "NoValue" then
            Assert (Kd = No_Value, "no value row" & Row'Image);
         else
            Assert
              (Kd = Invalid_Input and then Text (1 .. Len) = Kind,
               "error row" & Row'Image);
         end if;
      end Check;
   begin
      for Row in 1 .. Row_Count (Rows) loop
         Check (Row);
      end loop;
      Assert (Seen = 519, "row count");
      Assert (Fails = 0, "bound failures" & Fails'Image);
   end Run;
   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Long_Float);
   begin
      Check ("tests/data/pure_saturation.tsv");
   end Replay_F64;
   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Float);
   begin
      Check ("tests/data/pure_saturation_f32.tsv");
   end Replay_F32;
end Pure_Saturation_Tests;
