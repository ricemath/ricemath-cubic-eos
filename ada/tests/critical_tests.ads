with AUnit.Test_Fixtures;

package Critical_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay (Object : in out Test);
   procedure Invalid_Inputs (Object : in out Test);
end Critical_Tests;
