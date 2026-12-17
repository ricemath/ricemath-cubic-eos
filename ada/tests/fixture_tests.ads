with AUnit.Test_Fixtures;

package Fixture_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Row_Counts (Object : in out Test);
   procedure Bad_Row_Names_Line (Object : in out Test);
   procedure Float_Helpers (Object : in out Test);
   procedure Replay_Rules (Object : in out Test);
end Fixture_Tests;
