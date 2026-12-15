--  Replay of one function over its rows of a fixture file.
--  Rules of the Rust replay: route O bounds |y - o| by k * eps * scale;
--  route X adds |x - o|; route P allows a step against the direction of at
--  most twice the larger adjacent bound. A NaN result fails.
with Fixture_Reader;

generic
   type Real is digits <>;
   Epsilon : Real;
package Replay_Helper is
   type Real_Array is array (Positive range <>) of Real;

   type Outcome (Error_Length : Natural) is record
      Value : Real := 0.0;
      --  Empty when the call gave a value; else "NoValue" or
      --  "InvalidInput:<name>".
      Error : String (1 .. Error_Length) := (others => ' ');
   end record;

   type Function_Access is
     access function (Args : Real_Array) return Outcome;

   type Report is record
      Rows        : Natural := 0;
      Error_Rows  : Natural := 0;
      X_Rows      : Natural := 0;
      Failures    : Natural := 0;
      Worst       : Long_Float := 0.0;
      First_Fault : Natural := 0;
      --  Row line of the first failure; 0 when none.
   end record;

   function Replay
     (Table : Fixture_Reader.Table;
      Name  : String;
      Call  : Function_Access) return Report;
end Replay_Helper;
