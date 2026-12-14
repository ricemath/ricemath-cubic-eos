with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Foundation_Tests;

procedure Run_Tests is
   use type AUnit.Status;
   package Caller is new AUnit.Test_Caller (Foundation_Tests.Test);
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
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
