with AUnit.Assertions;
with Fixture_Reader;
with Replay_Helper;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Rachford_Rice;
with Ricemath_Cubic_Eos.Float_Ops;

package body Mixing_Rr_Tests is
   use AUnit.Assertions;
   use Ricemath_Cubic_Eos;
   generic
      type Real is digits <>;
   procedure Run (Path, Second_Path : String);
   procedure Run (Path, Second_Path : String) is
      package N is new Numerics (Real);
      package M is new Mixing (Real, N);
      package Q is new Rachford_Rice (Real, N);
      package Ops is new Float_Ops (Real);
      package R is new Replay_Helper (Real, Ops.Epsilon);
      Cases    : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/cases.tsv");
      function Vector (Code : Natural; Name : String) return N.Real_Array;
      function Vector (Code : Natural; Name : String) return N.Real_Array is
         use Fixture_Reader;
      begin
         for Row in 1 .. Row_Count (Cases) loop
            if Natural (Number (Cases, Row, 1)) = Code
              and then Field (Cases, Row, 2) = Name
            then
               declare
                  Text  : constant String := Field (Cases, Row, 3);
                  Count : Natural := 1;
                  Start : Positive := Text'First;
               begin
                  if Text = "-" then
                     return [1 .. 0 => 0.0];
                  end if;
                  for C of Text loop
                     if C = ',' then
                        Count := Count + 1;
                     end if;
                  end loop;
                  declare
                     Values : N.Real_Array (1 .. Count);
                     J      : Positive := 1;
                  begin
                     for I in Text'Range loop
                        if Text (I) = ',' or else I = Text'Last then
                           Values (J) :=
                             Real
                               (Number
                                  (Text
                                     (Start
                                      .. (if Text (I) = ','
                                          then I - 1
                                          else I))));
                           Start := I + 1;
                           J := J + 1;
                        end if;
                     end loop;
                     return Values;
                  end;
               end;
            end if;
         end loop;
         return [1 .. 0 => 0.0];
      end Vector;
      Selected : Natural := 0;
      function Evaluate (Args : R.Real_Array) return N.Scalar_Result;
      function Evaluate (Args : R.Real_Array) return N.Scalar_Result is
         Code : constant Natural :=
           Natural (Args (if Selected < 2 then 2 else 1));
         X    : constant N.Real_Array := Vector (Code, "x");
         K    : constant N.Real_Array := Vector (Code, "k");
         W    : N.Real_Array (1 .. 3 * X'Length) := [others => 0.0];
      begin
         if Selected >= 2 then
            if Selected = 2 then
               return Q.Rachford_Rice (X, K);
            end if;
            declare
               L, V  : N.Real_Array (1 .. X'Length) := [others => 0.0];
               Fault : constant Error :=
                 Q.Phase_Compositions (X, K, Args (2), L, V);
               I     : constant Natural := Natural (Args (3));
            begin
               if Fault.Kind = No_Value then
                  return (No_Value, 0, Fault.Reason_Length, Fault);
               elsif Fault.Kind /= Success then
                  return
                    (Invalid_Input,
                     Fault.Name_Length,
                     Fault.Reason_Length,
                     Fault);
               end if;
               return
                 (Success,
                  0,
                  0,
                  (if I < X'Length then L (I + 1) else V (I - X'Length + 1)));
            end;
         end if;
         declare
            Tc : constant N.Real_Array := Vector (Code, "tc");
            Pc : constant N.Real_Array := Vector (Code, "pc");
            Om : constant N.Real_Array := Vector (Code, "omega");
            Cs : aliased N.Component_Array :=
              [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
            Ks : aliased constant N.Real_Array := Vector (Code, "kij");
            F  : constant Family := Family'Val (Integer (Args (1)));
         begin
            declare
               Built : constant M.Mixture_Result :=
                 M.New_Mixture (F, Cs'Unchecked_Access, Ks'Unchecked_Access);
            begin
               if Built.Kind /= Success then
                  return
                    (Invalid_Input,
                     Built.Name_Length,
                     Built.Reason_Length,
                     Built.Fault);
               elsif Selected = 1 then
                  return M.Mixture_D2a_Dt2 (Built.Value, X, Args (3), W);
               end if;
               declare
                  P : constant M.Params_Result :=
                    M.Mixture_Params (Built.Value, X, Args (3), W);
                  I : constant Natural := Natural (Args (4));
               begin
                  if P.Kind = Invalid_Input then
                     return
                       (Invalid_Input,
                        P.Name_Length,
                        P.Reason_Length,
                        P.Fault);
                  elsif P.Kind /= Success then
                     return
                       (No_Value, P.Name_Length, P.Reason_Length, P.Fault);
                  end if;
                  return
                    (Success,
                     0,
                     0,
                     (case I is
                        when 0      => P.Value.A,
                        when 1      => P.Value.B,
                        when 2      => P.Value.Da_Dt,
                        when others => W (2 * X'Length + I - 2)));
               end;
            end;
         end;
      end Evaluate;
      function Call (Args : R.Real_Array) return R.Outcome;
      function Call (Args : R.Real_Array) return R.Outcome is
         V : constant N.Scalar_Result := Evaluate (Args);
      begin
         if V.Kind = Success then
            return (0, V.Value, "");
         elsif V.Kind = Invalid_Input then
            declare
               Text : constant String := "InvalidInput:" & V.Fault.Name;
            begin
               return (Text'Length, 0.0, Text);
            end;
         end if;
         return (7, 0.0, "NoValue");
      end Call;
      procedure Replay
        (Id : Natural; Name : String; Rows, Errors, Xs : Natural);
      procedure Replay
        (Id : Natural; Name : String; Rows, Errors, Xs : Natural)
      is
         T : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      begin
         Selected := Id;
         declare
            Got : constant R.Report := R.Replay (T, Name, Call'Access);
         begin
            Assert
              (Got.Failures = 0,
               Path & " " & Name & " fault at" & Got.First_Fault'Image);
            Assert
              (Got.Rows = Rows and Got.Error_Rows = Errors and Got.X_Rows = Xs,
               Name & " coverage");
         end;
      end Replay;
      procedure Second_Replay;
      procedure Second_Replay is
         use Fixture_Reader;
         T              : constant Table := Read (Second_Path);
         Values, Errors : Natural := 0;
      begin
         Selected := 1;
         for Row in 1 .. Row_Count (T) loop
            declare
               A    : constant R.Real_Array :=
                 [Real (Number (T, Row, 2)),
                  Real (Number (T, Row, 3)),
                  Real (Number (T, Row, 4))];
               Got  : constant R.Outcome := Call (A);
               Want : constant String := Field (T, Row, 5);
            begin
               if Got.Error_Length > 0 then
                  Assert (Got.Error = Want, "second derivative error");
                  Errors := Errors + 1;
               else
                  Assert
                    (abs (Long_Float (Got.Value) - Number (Want))
                     <= Number (T, Row, 7)
                        * Long_Float (Ops.Epsilon)
                        * Number (T, Row, 6),
                     "second derivative bound");
                  Values := Values + 1;
               end if;
            end;
         end loop;
         Assert (Values = 160 and Errors = 5, "second derivative coverage");
      end Second_Replay;
   begin
      Replay (0, "mixture_params", 515, 11, 504);
      Replay (2, "rachford_rice", 10, 3, 7);
      Replay (3, "phase_compositions", 145, 7, 138);
      Second_Replay;
   end Run;
   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Long_Float);
   begin
      Check ("tests/fixtures/values.tsv", "tests/data/mixing_d2a.tsv");
   end Replay_F64;
   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Float);
   begin
      Check ("tests/fixtures/values_f32.tsv", "tests/data/mixing_d2a_f32.tsv");
   end Replay_F32;
end Mixing_Rr_Tests;
