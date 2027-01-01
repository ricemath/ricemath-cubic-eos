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
with Ge_Tests;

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
   package Ge_Caller is new AUnit.Test_Caller (Ge_Tests.Test);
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
      Result.Add_Test
        (Ge_Caller.Create
           ("Given GE rows, when replayed, then bounds hold",
            Ge_Tests.Replay'Access));
      Result.Add_Test
        (Ge_Caller.Create
           ("Given invalid GE inputs, when called, then errors name inputs",
            Ge_Tests.Invalid_Inputs'Access));
      Result.Add_Test
        (Envelope_Caller.Create
           ("Given bad full-envelope inputs, when called, then errors return",
            Envelope_Tests.Full_Invalid_Inputs'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
