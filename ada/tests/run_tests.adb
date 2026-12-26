with AUnit.Test_Fixtures;

package Foundation_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Version_Matches_Cargo (Object : in out Test);
   procedure Error_Texts (Object : in out Test);
   procedure Constants_And_Types (Object : in out Test);
end Foundation_Tests;

with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Cubic_Eos;

package body Foundation_Tests is
   use AUnit.Assertions;
   use Ricemath_Cubic_Eos;
   procedure Version_Matches_Cargo (Object : in out Test) is
      pragma Unreferenced (Object);
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Ada.Strings.Fixed.Index (Line, "version = ") = 1 then
               Assert
                 (Line = "version = """ & Version & """",
                  "Version differs from Cargo.toml");
               Found := True;
               exit;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Cargo version missing");
   end Version_Matches_Cargo;
   procedure Error_Texts (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      Assert
        (Display (Invalid ("t", "r")) = "invalid input t: r",
         "InvalidInput Display");
      Assert
        (Display (Failure (No_Value, "r")) = "no value: r", "NoValue Display");
      Assert
        (Display (Failure (No_Convergence, "r")) = "no convergence: r",
         "NoConvergence Display");
      Assert (Display (Invalid ("", "")) = "invalid input : ", "empty fields");
      Assert (Display (Failure (No_Value, "")) = "no value: ", "empty reason");
      Assert
        (Display
           (Error'
              (Kind          => Success,
               Name_Length   => 0,
               Reason_Length => 0,
               Reason        => ""))
         = "",
         "success has no error text");
      Assert
        (Display
           (Batch_Error'
              (Name_Length => 4, Name => "work", Expected => 6, Got => 2))
         = "slice work: length 2 (need 6)",
         "BatchError Display");
   end Error_Texts;
   generic
      type Real is digits <>;
   procedure Check_Numerics;
   procedure Check_Numerics is
      package N is new Ricemath_Cubic_Eos.Numerics (Real);
      use type N.Iteration_Count;
      C64 : constant Long_Float := 8.314_462_618_153_24;
      C   : constant N.Component := (Tc => 1.0, Pc => 2.0, Omega => 0.0);
      R   : constant N.Reduced := (A => 1.0, B => 2.0);
      M   : constant N.Mix_Params := (A => 1.0, B => 2.0, Da_Dt => -1.0);
      Z   : constant N.Roots := (Count => 1, Z => [1.0, 0.0, 0.0]);
      F   : constant N.Flash :=
        (Phase      => Two_Phase,
         V          => 0.5,
         Z_Liquid   => 0.1,
         Z_Vapor    => 0.9,
         Iterations => 2);
      V   : constant N.Scalar_Result :=
        (Kind => Success, Name_Length => 0, Reason_Length => 0, Value => 2.0);
      E   : constant N.Scalar_Result :=
        (Kind          => Invalid_Input,
         Name_Length   => 1,
         Reason_Length => 1,
         Fault         => Invalid ("t", "r"));
   begin
      Assert
        (N.Gas_Constant = Real'Machine (Real (C64)),
         "gas constant rounding: "
         & Real'Image (N.Gas_Constant)
         & " expected "
         & Real'Image (Real (C64)));
      Assert
        (C.Tc = R.A and M.B = R.B and Z.Z (1) = R.A,
         "public parameter and root fields");
      Assert (F.V = 0.5 and F.Iterations = 2, "flash fields");
      Assert
        (V.Value = 2.0 and Display (E.Fault) = "invalid input t: r",
         "result variants");
   end Check_Numerics;
   procedure Check_Count (Actual, Expected : Natural);
   procedure Check_Count (Actual, Expected : Natural) is
   begin
      Assert (Actual = Expected, "Rust work constant");
   end Check_Count;
   procedure Constants_And_Types (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check_Float is new Check_Numerics (Float);
      procedure Check_Long is new Check_Numerics (Long_Float);
   begin
      Check_Count (Mix_Work, 3);
      Check_Count (Flash_Work, 6);
      Check_Count (Saturation_Work, 6);
      Check_Count (Chunk, 64);
      Check_Float;
      Check_Long;
   end Constants_And_Types;
end Foundation_Tests;

with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Foundation_Tests;
with Fixture_Tests;
with Mixing_Rr_Tests;
with Wilson_Tests;
with Wilson_Saturation_Tests;
with Wilson_Flash_Tests;
with Fugacity_Tests;
with Flash_Tests;
with Alpha_Tests;
with Stability_Tests;
with Pure_Saturation_Tests;
with Mix_Saturation_Tests;
with Flash_Stable_Tests;
with Flash_Energy_Tests;
with Critical_Tests;
with Envelope_Tests;

procedure Run_Tests is
   use type AUnit.Status;
   package Caller is new AUnit.Test_Caller (Foundation_Tests.Test);
   package Fixture_Caller is new AUnit.Test_Caller (Fixture_Tests.Test);
   package Mixing_Caller is new AUnit.Test_Caller (Mixing_Rr_Tests.Test);
   package Wilson_Caller is new AUnit.Test_Caller (Wilson_Tests.Test);
   package Wilson_Sat_Caller is new
     AUnit.Test_Caller (Wilson_Saturation_Tests.Test);
   package Wilson_Flash_Caller is new
     AUnit.Test_Caller (Wilson_Flash_Tests.Test);
   package Fugacity_Caller is new AUnit.Test_Caller (Fugacity_Tests.Test);
   package Flash_Caller is new AUnit.Test_Caller (Flash_Tests.Test);
   package Critical_Caller is new AUnit.Test_Caller (Critical_Tests.Test);
   package Envelope_Caller is new AUnit.Test_Caller (Envelope_Tests.Test);
   package Energy_Caller is new AUnit.Test_Caller (Flash_Energy_Tests.Test);
   package Alpha_Caller is new AUnit.Test_Caller (Alpha_Tests.Test);
   package Stability_Caller is new AUnit.Test_Caller (Stability_Tests.Test);
   package Fl_Stable_Caller is new AUnit.Test_Caller (Flash_Stable_Tests.Test);
   package Mix_Sat_Caller is new AUnit.Test_Caller (Mix_Saturation_Tests.Test);
   package Pure_Sat_Caller is new
     AUnit.Test_Caller (Pure_Saturation_Tests.Test);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create
           ("Given Cargo, when Version is read, then versions match",
            Foundation_Tests.Version_Matches_Cargo'Access));
      Result.Add_Test
        (Caller.Create
           ("Given Rust errors, when displayed, then texts match",
            Foundation_Tests.Error_Texts'Access));
      Result.Add_Test
        (Caller.Create
           ("Given both real types, when read, then constants match Rust",
            Foundation_Tests.Constants_And_Types'Access));
      Result.Add_Test
        (Fixture_Caller.Create
           ("Given each fixture file, when read, then row counts match Go",
            Fixture_Tests.Row_Counts'Access));
      Result.Add_Test
        (Fixture_Caller.Create
           ("Given a bad row, when read, then the error names the line",
            Fixture_Tests.Bad_Row_Names_Line'Access));
      Result.Add_Test
        (Fixture_Caller.Create
           ("Given both real types, when helpers run, then values agree",
            Fixture_Tests.Float_Helpers'Access));
      Result.Add_Test
        (Fixture_Caller.Create
           ("Given fixture rows, when replayed, then the rules hold",
            Fixture_Tests.Replay_Rules'Access));
      Result.Add_Test
        (Mixing_Caller.Create
           ("Given f64 rows, when all modules replay, then bounds hold",
            Mixing_Rr_Tests.Replay_F64'Access));
      Result.Add_Test
        (Mixing_Caller.Create
           ("Given f32 rows, when all modules replay, then bounds hold",
            Mixing_Rr_Tests.Replay_F32'Access));
      Result.Add_Test
        (Wilson_Caller.Create
           ("Given f64 Wilson rows, when replayed, then bounds hold",
            Wilson_Tests.Replay_F64'Access));
      Result.Add_Test
        (Wilson_Caller.Create
           ("Given f32 Wilson rows, when replayed, then bounds hold",
            Wilson_Tests.Replay_F32'Access));
      Result.Add_Test
        (Wilson_Sat_Caller.Create
           ("Given f64 Wilson T rows, when replayed, then bounds hold",
            Wilson_Saturation_Tests.Replay_F64'Access));
      Result.Add_Test
        (Wilson_Sat_Caller.Create
           ("Given f32 Wilson T rows, when replayed, then bounds hold",
            Wilson_Saturation_Tests.Replay_F32'Access));
      Result.Add_Test
        (Wilson_Flash_Caller.Create
           ("Given f64 Wilson flash rows, when replayed, then bounds hold",
            Wilson_Flash_Tests.Replay_F64'Access));
      Result.Add_Test
        (Wilson_Flash_Caller.Create
           ("Given f32 Wilson flash rows, when replayed, then bounds hold",
            Wilson_Flash_Tests.Replay_F32'Access));
      Result.Add_Test
        (Fugacity_Caller.Create
           ("Given f64 fugacity rows, when replayed, then bounds hold",
            Fugacity_Tests.Replay_F64'Access));
      Result.Add_Test
        (Fugacity_Caller.Create
           ("Given f32 fugacity rows, when replayed, then bounds hold",
            Fugacity_Tests.Replay_F32'Access));
      Result.Add_Test
        (Flash_Caller.Create
           ("Given f64 flash rows, when replayed, then bounds hold",
            Flash_Tests.Replay_F64'Access));
      Result.Add_Test
        (Flash_Caller.Create
           ("Given f32 flash rows, when replayed, then bounds hold",
            Flash_Tests.Replay_F32'Access));
      Result.Add_Test
        (Energy_Caller.Create
           ("Given f64 PH and PS rows, when replayed, then bounds hold",
            Flash_Energy_Tests.Replay_F64'Access));
      Result.Add_Test
        (Energy_Caller.Create
           ("Given f32 PH and PS rows, when replayed, then bounds hold",
            Flash_Energy_Tests.Replay_F32'Access));
      Result.Add_Test
        (Energy_Caller.Create
           ("Given a bad input, when PH flash is called, then it names it",
            Flash_Energy_Tests.Invalid_Inputs'Access));
      Result.Add_Test
        (Critical_Caller.Create
           ("Given critical rows, when replayed, then 1e-5 holds",
            Critical_Tests.Replay'Access));
      Result.Add_Test
        (Critical_Caller.Create
           ("Given a bad input, when critical runs, then it names it",
            Critical_Tests.Invalid_Inputs'Access));
      Result.Add_Test
        (Envelope_Caller.Create
           ("Given f64 envelope rows, when replayed, then bounds hold",
            Envelope_Tests.Replay_F64'Access));
      Result.Add_Test
        (Envelope_Caller.Create
           ("Given f32 envelope rows, when replayed, then bounds hold",
            Envelope_Tests.Replay_F32'Access));
      Result.Add_Test
        (Envelope_Caller.Create
           ("Given a bad input, when envelope runs, then it names it",
            Envelope_Tests.Invalid_Inputs'Access));
      Result.Add_Test
        (Alpha_Caller.Create
           ("Given f64 alpha rows, when replayed, then bounds hold",
            Alpha_Tests.Replay_F64'Access));
      Result.Add_Test
        (Alpha_Caller.Create
           ("Given f32 alpha rows, when replayed, then bounds hold",
            Alpha_Tests.Replay_F32'Access));
      Result.Add_Test
        (Stability_Caller.Create
           ("Given f64 stability rows, when replayed, then bounds hold",
            Stability_Tests.Replay_F64'Access));
      Result.Add_Test
        (Stability_Caller.Create
           ("Given f32 stability rows, when replayed, then bounds hold",
            Stability_Tests.Replay_F32'Access));
      Result.Add_Test
        (Pure_Sat_Caller.Create
           ("Given f64 pure saturation rows, when replayed, then bounds hold",
            Pure_Saturation_Tests.Replay_F64'Access));
      Result.Add_Test
        (Pure_Sat_Caller.Create
           ("Given f32 pure saturation rows, when replayed, then bounds hold",
            Pure_Saturation_Tests.Replay_F32'Access));
      Result.Add_Test
        (Mix_Sat_Caller.Create
           ("Given f64 mixture saturation rows, when replayed, bounds hold",
            Mix_Saturation_Tests.Replay_F64'Access));
      Result.Add_Test
        (Mix_Sat_Caller.Create
           ("Given f32 mixture saturation rows, when replayed, bounds hold",
            Mix_Saturation_Tests.Replay_F32'Access));
      Result.Add_Test
        (Fl_Stable_Caller.Create
           ("Given f64 stable flash rows, when replayed, bounds hold",
            Flash_Stable_Tests.Replay_F64'Access));
      Result.Add_Test
        (Fl_Stable_Caller.Create
           ("Given f32 stable flash rows, when replayed, bounds hold",
            Flash_Stable_Tests.Replay_F32'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
