with AUnit.Test_Fixtures;

package Envelope_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay_F64 (Object : in out Test);
   procedure Replay_F32 (Object : in out Test);
   procedure Invalid_Inputs (Object : in out Test);
   procedure Full_Invalid_Inputs (Object : in out Test);
end Envelope_Tests;
