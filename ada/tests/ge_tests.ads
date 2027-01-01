with AUnit.Test_Fixtures;

package Ge_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay (Object : in out Test);
   procedure Invalid_Inputs (Object : in out Test);
end Ge_Tests;
