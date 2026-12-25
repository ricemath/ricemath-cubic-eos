with AUnit.Test_Fixtures;

package Wilson_Saturation_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay_F64 (Object : in out Test);
   procedure Replay_F32 (Object : in out Test);
end Wilson_Saturation_Tests;
