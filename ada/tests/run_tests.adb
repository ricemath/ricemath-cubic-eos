with AUnit.Test_Fixtures;

package Foundation_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Version_Matches_Cargo (Object : in out Test);
   procedure Error_Texts (Object : in out Test);
   procedure Constants_And_Types (Object : in out Test);
   procedure Fixture_Reader (Object : in out Test);
   procedure Replay_Guards (Object : in out Test);
   procedure Float_Helpers (Object : in out Test);
end Foundation_Tests;

with Ada.Strings.Fixed;
with Ada.Exceptions;
with Ada.Containers;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Cubic_Eos;
with Fixture_Tables;
with Fixture_Replay;
with Ricemath_Cubic_Eos.Float_Helpers;

package body Foundation_Tests is
   use AUnit.Assertions;
   use type Ada.Containers.Count_Type;
   use Ricemath_Cubic_Eos;
   procedure Version_Matches_Cargo (Object : in out Test) is
      pragma Unreferenced (Object);
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Ada.Strings.Fixed.Index (Line, "version = ") = 1 then
               Assert
                 (Line = "version = """ & Version & """",
                  "Version differs from Cargo.toml");
               Found := True;
               exit;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Cargo version missing");
   end Version_Matches_Cargo;
   procedure Error_Texts (Object : in out Test) is
      pragma Unreferenced (Object);
   begin
      Assert
        (Display (Invalid ("t", "r")) = "invalid input t: r",
         "InvalidInput Display");
      Assert
        (Display (Failure (No_Value, "r")) = "no value: r", "NoValue Display");
      Assert
        (Display (Failure (No_Convergence, "r")) = "no convergence: r",
         "NoConvergence Display");
      Assert (Display (Invalid ("", "")) = "invalid input : ", "empty fields");
      Assert (Display (Failure (No_Value, "")) = "no value: ", "empty reason");
      Assert
        (Display
           (Error'
              (Kind          => Success,
               Name_Length   => 0,
               Reason_Length => 0,
               Reason        => ""))
         = "",
         "success has no error text");
      Assert
        (Display
           (Batch_Error'
              (Name_Length => 4, Name => "work", Expected => 6, Got => 2))
         = "slice work: length 2 (need 6)",
         "BatchError Display");
   end Error_Texts;
   generic
      type Real is digits <>;
   procedure Check_Numerics;
   procedure Check_Numerics is
      package N is new Ricemath_Cubic_Eos.Numerics (Real);
      use type N.Iteration_Count;
      C64 : constant Long_Float := 8.314_462_618_153_24;
      C   : constant N.Component := (Tc => 1.0, Pc => 2.0, Omega => 0.0);
      R   : constant N.Reduced := (A => 1.0, B => 2.0);
      M   : constant N.Mix_Params := (A => 1.0, B => 2.0, Da_Dt => -1.0);
      Z   : constant N.Roots := (Count => 1, Z => [1.0, 0.0, 0.0]);
      F   : constant N.Flash :=
        (Phase      => Two_Phase,
         V          => 0.5,
         Z_Liquid   => 0.1,
         Z_Vapor    => 0.9,
         Iterations => 2);
      V   : constant N.Scalar_Result :=
        (Kind => Success, Name_Length => 0, Reason_Length => 0, Value => 2.0);
      E   : constant N.Scalar_Result :=
        (Kind          => Invalid_Input,
         Name_Length   => 1,
         Reason_Length => 1,
         Fault         => Invalid ("t", "r"));
   begin
      Assert
        (N.Gas_Constant = Real'Machine (Real (C64)),
         "gas constant rounding: "
         & Real'Image (N.Gas_Constant)
         & " expected "
         & Real'Image (Real (C64)));
      Assert
        (C.Tc = R.A and M.B = R.B and Z.Z (1) = R.A,
         "public parameter and root fields");
      Assert (F.V = 0.5 and F.Iterations = 2, "flash fields");
      Assert
        (V.Value = 2.0 and Display (E.Fault) = "invalid input t: r",
         "result variants");
   end Check_Numerics;
   procedure Check_Count (Actual, Expected : Natural);
   procedure Check_Count (Actual, Expected : Natural) is
   begin
      Assert (Actual = Expected, "Rust work constant");
   end Check_Count;
   procedure Constants_And_Types (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check_Float is new Check_Numerics (Float);
      procedure Check_Long is new Check_Numerics (Long_Float);
   begin
      Check_Count (Mix_Work, 3);
      Check_Count (Flash_Work, 6);
      Check_Count (Saturation_Work, 6);
      Check_Count (Chunk, 64);
      Check_Float;
      Check_Long;
   end Constants_And_Types;
   procedure Fixture_Reader (Object : in out Test) is
      pragma Unreferenced (Object);
      use Fixture_Tables;
      use type Fixture_Tables.Fields.Vector;
      File : Ada.Text_IO.File_Type;
      Tab  : constant Character := Character'Val (9);
      procedure Compare (Name : String; Expected : Natural);
      procedure Compare (Name : String; Expected : Natural) is
         A : constant Table := Read ("tests/fixtures/" & Name);
         B : constant Table := Read ("go/testdata/fixtures/" & Name);
      begin
         Assert (A.Rows.Length = B.Rows.Length, Name & " row count");
         Assert (A.Columns = B.Columns, Name & " columns");
         Assert (Natural (A.Rows.Length) = Expected, Name & " Go count");
      end Compare;
   begin
      Compare ("values.tsv", 3153);
      Compare ("values_f32.tsv", 3153);
      Compare ("cases.tsv", 89);
      Ada.Text_IO.Create
        (File, Ada.Text_IO.Out_File, "target/ada/reader-test.tsv");
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & Tab & "b" & Tab & "c");
      Ada.Text_IO.Put_Line (File, Tab & "NaN" & Tab);
      Ada.Text_IO.Close (File);
      declare
         T : constant Table := Read ("target/ada/reader-test.tsv");
      begin
         Assert (Field (T.Rows.First_Element, 1) = "", "first empty");
         Assert (Field (T.Rows.First_Element, 3) = "", "last empty");
         Assert (Column (T, "b") = 2, "column lookup");
         Assert (Column (T, "absent") = 0, "missing column");
         Assert (Number ("NaN") /= Number ("NaN"), "NaN");
         Assert (Number ("inf") > Long_Float'Last, "infinity");
         Assert (Number ("-inf") < -Long_Float'Last, "negative infinity");
      end;
      Ada.Text_IO.Open
        (File, Ada.Text_IO.Append_File, "target/ada/reader-test.tsv");
      Ada.Text_IO.Put_Line (File, "bad");
      Ada.Text_IO.Close (File);
      begin
         declare
            T : constant Table := Read ("target/ada/reader-test.tsv");
         begin
            Assert (T.Rows.Is_Empty, "bad row accepted");
         end;
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), ":4:")
               > 0,
               "bad row must name physical line");
      end;
   end Fixture_Reader;
   generic
      type Real is digits <>;
   procedure Check_Replay;
   procedure Check_Replay is
      package R is new Fixture_Replay (Real);
      use Fixture_Tables;
      Data   : constant Table :=
        Read
          ("tests/fixtures/"
           & (if Real'Machine_Mantissa = 24
              then "values_f32.tsv"
              else "values.tsv"));
      Cursor : Natural := 0;
      Bad    : Boolean := False;
      function Oracle (Args : R.Real_Array) return R.Result;
      function Oracle (Args : R.Real_Array) return R.Result is
         pragma Unreferenced (Args);
      begin
         loop
            Cursor := Cursor + 1;
            exit when Field (Data.Rows (Cursor), 1) = "m_factor";
         end loop;
         declare
            Row_Data : constant Row := Data.Rows (Cursor);
            Want     : constant String := Field (Row_Data, 9);
         begin
            if Bad then
               return
                 (Kind          => Success,
                  Name_Length   => 0,
                  Reason_Length => 0,
                  Value         => Real (Number ("NaN")));
            elsif Want /= "-" then
               return
                 (Kind          => Invalid_Input,
                  Name_Length   => 5,
                  Reason_Length => 0,
                  Fault         => Invalid ("omega", ""));
            else
               return
                 (Kind          => Success,
                  Name_Length   => 0,
                  Reason_Length => 0,
                  Value         => Real (Number (Field (Row_Data, 10))));
            end if;
         end;
      end Oracle;
      Good   : constant R.Report := R.Replay ("m_factor", Oracle'Access);
      Stats  : R.Report;
   begin
      Assert
        (Good.Rows > 0 and Good.Error_Rows > 0 and Good.X_Rows > 0,
         "replay must cover O, X and error rows");
      Assert (Good.Failures = 0, "oracle values rejected");
      Cursor := 0;
      Bad := True;
      Stats := R.Replay ("m_factor", Oracle'Access);
      Assert (Stats.Failures > 0, "NaN and wrong errors accepted");
      Stats := R.Replay ("absent", Oracle'Access);
      Assert (Stats.Failures > 0, "absent function accepted");
      Assert (R.Within (0.0, 0.0), "zero bound");
      Assert (not R.Within (1.0, 0.0), "nonzero at zero bound");
      Assert (not R.Within (Number ("NaN"), 1.0), "NaN accepted");
   end Check_Replay;
   procedure Replay_Guards (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check_Float is new Check_Replay (Float);
      procedure Check_Long is new Check_Replay (Long_Float);
   begin
      Check_Float;
      Check_Long;
   end Replay_Guards;
   generic
      type Real is digits <>;
   procedure Check_Helpers;
   procedure Check_Helpers is
      package H is new Ricemath_Cubic_Eos.Float_Helpers (Real);
      procedure Check_Value (Actual, Expected : Real);
      procedure Check_Value (Actual, Expected : Real) is
      begin
         Assert (Actual = Expected, "exact Float constant");
      end Check_Value;
   begin
      Check_Value (H.Zero, 0.0);
      Check_Value (H.One, 1.0);
      Check_Value (H.Two, 2.0);
      Check_Value (H.Half, 0.5);
      Assert (H.Epsilon = Real'Model_Epsilon, "machine epsilon");
      Assert (H.Mantissa_Digits = Real'Machine_Mantissa, "mantissa");
      Assert (H.From_F64 (1.0) = 1.0 and H.To_F64 (1.0) = 1.0, "conversions");
      Assert (H.Abs_Value (-2.0) = 2.0, "absolute value");
      Assert (H.Is_Finite (H.Max) and H.Is_Finite (-H.Max), "finite limits");
      Assert
        (not H.Is_Finite (Real (Fixture_Tables.Number ("inf"))),
         "infinity is not finite");
      Assert
        (not H.Is_Finite (Real (Fixture_Tables.Number ("NaN"))),
         "NaN is not finite");
   end Check_Helpers;
   procedure Float_Helpers (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check_Float is new Check_Helpers (Float);
      procedure Check_Long is new Check_Helpers (Long_Float);
   begin
      Check_Float;
      Check_Long;
   end Float_Helpers;
end Foundation_Tests;

with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Foundation_Tests;

procedure Run_Tests is
   use type AUnit.Status;
   package Caller is new AUnit.Test_Caller (Foundation_Tests.Test);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create
           ("Given Cargo, when Version is read, then versions match",
            Foundation_Tests.Version_Matches_Cargo'Access));
      Result.Add_Test
        (Caller.Create
           ("Given Rust errors, when displayed, then texts match",
            Foundation_Tests.Error_Texts'Access));
      Result.Add_Test
        (Caller.Create
           ("Given both real types, when read, then constants match Rust",
            Foundation_Tests.Constants_And_Types'Access));
      Result.Add_Test
        (Caller.Create
           ("Given fixtures, when read, then row counts match",
            Foundation_Tests.Fixture_Reader'Access));
      Result.Add_Test
        (Caller.Create
           ("Given replay, when values are wrong, then comparisons fail",
            Foundation_Tests.Replay_Guards'Access));
      Result.Add_Test
        (Caller.Create
           ("Given real types, when exact helpers run, then results match",
            Foundation_Tests.Float_Helpers'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
