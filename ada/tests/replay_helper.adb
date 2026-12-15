with Ada.Containers.Indefinite_Ordered_Maps;

package body Replay_Helper is
   use Fixture_Reader;

   type Last_Step is record
      Y     : Long_Float;
      Bound : Long_Float;
   end record;
   package Group_Maps is new
     Ada.Containers.Indefinite_Ordered_Maps (String, Last_Step);

   function Replay
     (Table : Fixture_Reader.Table; Name : String; Call : Function_Access)
      return Report
   is
      Result : Report;
      Last   : Group_Maps.Map;

      procedure Check (Ok : Boolean; Line : Positive);
      procedure Check (Ok : Boolean; Line : Positive) is
      begin
         if not Ok then
            Result.Failures := Result.Failures + 1;
            if Result.First_Fault = 0 then
               Result.First_Fault := Line;
            end if;
         end if;
      end Check;

      function Col (Item : String) return Positive;
      function Col (Item : String) return Positive is
      begin
         return Column_Index (Table, Item);
      end Col;

      procedure Row_Replay (R : Positive);
      procedure Row_Replay (R : Positive) is
         Line  : constant Positive := Line_Of (Table, R);
         Want  : constant String := Field (Table, R, Col ("error"));
         Args  : Real_Array (1 .. 7);
         Count : Natural := 0;
      begin
         for I in 1 .. 7 loop
            declare
               F : constant String :=
                 Field (Table, R, Col ("a" & Character'Val (48 + I)));
            begin
               if not Is_Absent (F) then
                  Count := Count + 1;
                  Args (Count) :=
                    Real
                      (Number (Table, R, Col ("a" & Character'Val (48 + I))));
               end if;
            end;
         end loop;
         declare
            Got : constant Outcome := Call (Args (1 .. Count));
         begin
            if Want /= "-" then
               Result.Error_Rows := Result.Error_Rows + 1;
               Check (Got.Error = Want, Line);
               return;
            end if;
            Check (Got.Error_Length = 0, Line);
            if Got.Error_Length /= 0 then
               return;
            end if;
            declare
               Y      : constant Long_Float := Long_Float (Got.Value);
               O      : constant Long_Float := Number (Table, R, Col ("o"));
               Unit   : constant Long_Float :=
                 Long_Float (Epsilon) * Number (Table, R, Col ("scale"));
               Bound  : constant Long_Float :=
                 Number (Table, R, Col ("k")) * Unit;
               Mono   : constant String := Field (Table, R, Col ("mono"));
               Group  : constant String := Field (Table, R, Col ("group"));
               X_Text : constant String := Field (Table, R, Col ("x"));
            begin
               if Unit > 0.0 then
                  Result.Worst :=
                    Long_Float'Max (Result.Worst, abs (Y - O) / Unit);
               end if;
               --  A NaN fails every comparison.
               Check (abs (Y - O) <= Bound, Line);
               if not Is_Absent (X_Text) then
                  Result.X_Rows := Result.X_Rows + 1;
                  declare
                     X : constant Long_Float := Number (X_Text);
                  begin
                     Check (abs (Y - X) <= Bound + abs (X - O), Line);
                  end;
               end if;
               if Mono /= "-" then
                  if Last.Contains (Group) then
                     declare
                        Prev : constant Last_Step := Last (Group);
                        Step : constant Long_Float :=
                          (if Mono = "up" then Y - Prev.Y else Prev.Y - Y);
                     begin
                        Check
                          (-Step <= 2.0 * Long_Float'Max (Bound, Prev.Bound),
                           Line);
                     end;
                  end if;
                  Last.Include (Group, (Y, Bound));
               end if;
            end;
         end;
      end Row_Replay;
   begin
      for R in 1 .. Row_Count (Table) loop
         if Field (Table, R, Col ("function")) = Name then
            Result.Rows := Result.Rows + 1;
            Row_Replay (R);
         end if;
      end loop;
      if Result.Rows = 0 then
         Result.Failures := Result.Failures + 1;
      end if;
      return Result;
   end Replay;
end Replay_Helper;
