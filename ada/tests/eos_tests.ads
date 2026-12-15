with AUnit.Test_Fixtures;

package Eos_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Properties (Object : in out Test);
end Eos_Tests;
