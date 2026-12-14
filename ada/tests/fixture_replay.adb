with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Strings.Hash;
with Fixture_Tables;

package body Fixture_Replay is
   use Ricemath_Cubic_Eos;
   use Fixture_Tables;
   type Previous is record
      Value, Bound : Long_Float;
   end record;
   package Groups is new
     Ada.Containers.Indefinite_Hashed_Maps
       (String,
        Previous,
        Ada.Strings.Hash,
        "=");
   function Within (Error, Bound : Long_Float) return Boolean
   is (Error <= Bound);

   type Replay_State is record
      Stats : Report;
      Last  : Groups.Map;
   end record;
   procedure Check (State : in out Replay_State; OK : Boolean);
   procedure Check (State : in out Replay_State; OK : Boolean) is
   begin
      if not OK then
         State.Stats.Failures := State.Stats.Failures + 1;
      end if;
   end Check;
   procedure Value_Check
     (State : in out Replay_State; Row_Data : Row; Y : Long_Float);
   procedure Value_Check
     (State : in out Replay_State; Row_Data : Row; Y : Long_Float)
   is
      function Num (I : Positive) return Long_Float
      is (Number (Field (Row_Data, I), Row_Data.Line));
      O     : constant Long_Float := Num (10);
      Unit  : constant Long_Float :=
        Long_Float (Real'Model_Epsilon) * Num (11);
      Bound : constant Long_Float := Num (12) * Unit;
      Mono  : constant String := Field (Row_Data, 14);
      Group : constant String := Field (Row_Data, 15);
   begin
      Check (State, Within (abs (Y - O), Bound));
      if Unit > 0.0 then
         State.Stats.Worst :=
           Long_Float'Max (State.Stats.Worst, abs (Y - O) / Unit);
      end if;
      if Field (Row_Data, 13) /= "-" then
         State.Stats.X_Rows := State.Stats.X_Rows + 1;
         Check
           (State, Within (abs (Y - Num (13)), Bound + abs (Num (13) - O)));
      end if;
      if Mono /= "-" then
         if State.Last.Contains (Group) then
            declare
               P    : constant Previous := State.Last (Group);
               Step : constant Long_Float :=
                 (if Mono = "up" then Y - P.Value else P.Value - Y);
            begin
               Check
                 (State,
                  Within (-Step, 2.0 * Long_Float'Max (Bound, P.Bound)));
            end;
         end if;
         State.Last.Include (Group, Previous'(Y, Bound));
      end if;
   end Value_Check;
   procedure Run_Row
     (State    : in out Replay_State;
      Row_Data : Row;
      Call     : not null access function (Args : Real_Array) return Result);
   procedure Run_Row
     (State    : in out Replay_State;
      Row_Data : Row;
      Call     : not null access function (Args : Real_Array) return Result)
   is
      Args  : Real_Array (1 .. 7);
      Count : Natural := 0;
      Want  : constant String := Field (Row_Data, 9);
   begin
      for I in 2 .. 8 loop
         if Field (Row_Data, I) /= "-" then
            Count := Count + 1;
            Args (Count) := Real (Number (Field (Row_Data, I), Row_Data.Line));
         end if;
      end loop;
      declare
         Got : constant Result := Call (Args (1 .. Count));
      begin
         if Want /= "-" then
            State.Stats.Error_Rows := State.Stats.Error_Rows + 1;
            if Want = "NoValue" then
               Check (State, Got.Kind = No_Value);
            else
               Check
                 (State,
                  Got.Kind = Invalid_Input
                  and then Want = "InvalidInput:" & Got.Fault.Name);
            end if;
         elsif Got.Kind /= Success then
            Check (State, False);
         else
            Value_Check (State, Row_Data, Long_Float (Got.Value));
         end if;
      end;
   end Run_Row;
   function Replay
     (Name : String;
      Call : not null access function (Args : Real_Array) return Result)
      return Report
   is
      Path  : constant String :=
        (if Real'Machine_Mantissa = 24
         then "values_f32.tsv"
         else "values.tsv");
      Data  : constant Table := Read ("tests/fixtures/" & Path);
      State : Replay_State;
   begin
      for R of Data.Rows loop
         if Field (R, 1) = Name then
            State.Stats.Rows := State.Stats.Rows + 1;
            Run_Row (State, R, Call);
         end if;
      end loop;
      Check (State, State.Stats.Rows > 0);
      return State.Stats;
   end Replay;
end Fixture_Replay;
