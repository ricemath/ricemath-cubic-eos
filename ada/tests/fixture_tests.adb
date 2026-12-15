with Ada.Characters.Latin_1;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Fixture_Reader;
with Replay_Helper;
with Ricemath_Cubic_Eos.Float_Ops;

package body Fixture_Tests is
   use AUnit.Assertions;
   use Fixture_Reader;

   Tab : constant Character := Ada.Characters.Latin_1.HT;
   LF  : constant Character := Ada.Characters.Latin_1.LF;

   procedure Row_Counts (Object : in out Test) is
      pragma Unreferenced (Object);
      F64 : constant Table := Read ("tests/fixtures/values.tsv");
      F32 : constant Table := Read ("tests/fixtures/values_f32.tsv");
      Cas : constant Table := Read ("tests/fixtures/cases.tsv");
   begin
      --  The Go reader gives these counts for the same files.
      Assert (Row_Count (F64) = 3153, "values.tsv rows");
      Assert (Row_Count (F32) = 3153, "values_f32.tsv rows");
      Assert (Row_Count (Cas) = 89, "cases.tsv rows");
      Assert (Column_Count (F64) = 15, "values.tsv columns");
      Assert (Column_Index (F64, "group") = 15, "group column");
      Assert (Field (F64, 1, 1)'Length > 0, "first cell");
   end Row_Counts;

   function Fails (Content : String; Line : String) return Boolean;
   function Fails (Content : String; Line : String) return Boolean is
   begin
      return Row_Count (Parse ("t.tsv", Content)) = Natural'Last;
   exception
      when E : Fixture_Error =>
         return
           Ada.Strings.Fixed.Index
             (Ada.Exceptions.Exception_Message (E), "t.tsv:" & Line & ":")
           = 1;
   end Fails;

   procedure Bad_Row_Names_Line (Object : in out Test) is
      pragma Unreferenced (Object);
      Head : constant String := "# c" & LF & "a" & Tab & "b" & LF;
   begin
      Assert
        (Fails (Head & "1" & Tab & "2" & LF & "3" & LF, "4"),
         "short row names line 4");
      Assert (Fails ("# c" & LF & LF, "2"), "empty header names line 2");
      Assert (Fails ("", "0"), "no header");
      Assert
        (Row_Count
           (Parse
              ("t", Head & "1" & Tab & "2" & Ada.Characters.Latin_1.CR & LF))
         = 1
         and then Field (Parse ("t", Head & "1" & Tab & "2" & LF), 1, 2) = "2",
         "good rows");
      declare
         T : constant Table := Parse ("t.tsv", Head & "1" & Tab & "x" & LF);
         V : Long_Float;
      begin
         V := Number (T, 1, 2);
         Assert (False, "bad number accepted" & Long_Float'Image (V));
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "t.tsv:3:")
               = 1,
               "bad number names line 3");
      end;
      Assert
        (Number ("inf") > Long_Float'Last
         and then Number ("-inf") < -Long_Float'Last
         and then Number ("nan") /= Number ("nan")
         and then Number ("1e-05") = 1.0E-5
         and then Is_Absent ("-"),
         "special values");
   end Bad_Row_Names_Line;

   generic
      type Real is digits <>;
   procedure Check_Helpers;
   procedure Check_Helpers is
      package Ops is new Ricemath_Cubic_Eos.Float_Ops (Real);
      use Ops;
      Eps  : constant Real := Epsilon;
      function Near (A, B : Real; K : Real) return Boolean
      is (abs (A - B) <= K * Eps * abs B);
      Zero : constant Real := Real (Long_Float (0.0));
      Inf  : constant Real := Real (Number ("inf"));
   begin
      Assert (Exp (0.0) = 1.0 and Cbrt (-27.0) = -3.0, "exp, cbrt");
      Assert (Cos (0.0) = 1.0 and Acos (1.0) = 0.0, "cos, acos");
      Assert (Mul_Add (2.0, 3.0, 1.0) = 7.0, "mul_add");
      Assert (Near (Ln (3.0), 1.098_612_288_668_109_7, 4.0), "ln");
      Assert (Near (Ln_1p (0.5), Ln (1.5), 4.0), "ln_1p");
      Assert
        (Near (Ln_1p (1.0E-5), 9.999_950_000_333_33E-6, 8.0), "ln_1p small");
      Assert (Near (Sqrt (2.0), 1.414_213_562_373_095_1, 4.0), "sqrt");
      Assert (Near (Exp (1.0), 2.718_281_828_459_045, 4.0), "exp 1");
      Assert (Near (Cbrt (2.0), 1.259_921_049_894_873_2, 4.0), "cbrt 2");
      Assert (Near (Acos (0.5), 1.047_197_551_196_597_7, 4.0), "acos");
      Assert (Epsilon = Real'Epsilon / 2.0, "epsilon");
      Assert
        (Abs_Of (-2.0) = 2.0 and To_F64 (From_F64 (0.5)) = 0.5, "abs, f64");
      Assert
        (Is_Finite (1.0) and not Is_Finite (Inf) and not Is_Finite (Inf - Inf),
         "is_finite");
      Assert (Ln (Zero) = -Inf and Exp (1.0E4) = Inf, "limits");
      Assert
        (not Is_Finite (Sqrt (-1.0)) and not Is_Finite (Acos (2.0)), "domain");
   end Check_Helpers;

   procedure Float_Helpers (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check_Float is new Check_Helpers (Float);
      procedure Check_Long is new Check_Helpers (Long_Float);
   begin
      Check_Float;
      Check_Long;
   end Float_Helpers;

   package R is new Replay_Helper (Long_Float, 2.0**(-52));

   function Exact (Args : R.Real_Array) return R.Outcome;
   function Exact (Args : R.Real_Array) return R.Outcome is
   begin
      return (Error_Length => 0, Value => Args (1) * 2.0, Error => "");
   end Exact;
   function Wrong (Args : R.Real_Array) return R.Outcome;
   function Wrong (Args : R.Real_Array) return R.Outcome is
   begin
      return
        (Error_Length => 0, Value => Args (1) * 2.0 * 1.000_001, Error => "");
   end Wrong;
   function Not_A_Number (Args : R.Real_Array) return R.Outcome;
   function Not_A_Number (Args : R.Real_Array) return R.Outcome is
      Inf : constant Long_Float := Number ("inf");
   begin
      return
        (Error_Length => 0, Value => Inf - Inf + Args (1) * 0.0, Error => "");
   end Not_A_Number;
   function Bad_Input (Args : R.Real_Array) return R.Outcome;
   function Bad_Input (Args : R.Real_Array) return R.Outcome is
      pragma Unreferenced (Args);
   begin
      return (Error_Length => 7, Value => 0.0, Error => "NoValue");
   end Bad_Input;

   procedure Replay_Rules (Object : in out Test) is
      pragma Unreferenced (Object);
      Head      : constant String :=
        "function"
        & Tab
        & "a1"
        & Tab
        & "error"
        & Tab
        & "o"
        & Tab
        & "scale"
        & Tab
        & "k"
        & Tab
        & "x"
        & Tab
        & "mono"
        & Tab
        & "group"
        & LF;
      Body_Text : constant String :=
        "f"
        & Tab
        & "1.0"
        & Tab
        & "-"
        & Tab
        & "2.0"
        & Tab
        & "2.0"
        & Tab
        & "16"
        & Tab
        & "2.0"
        & Tab
        & "up"
        & Tab
        & "g"
        & LF
        & "f"
        & Tab
        & "2.0"
        & Tab
        & "-"
        & Tab
        & "4.0"
        & Tab
        & "4.0"
        & Tab
        & "16"
        & Tab
        & "-"
        & Tab
        & "up"
        & Tab
        & "g"
        & LF
        & "e"
        & Tab
        & "1.0"
        & Tab
        & "NoValue"
        & Tab
        & "-"
        & Tab
        & "-"
        & Tab
        & "-"
        & Tab
        & "-"
        & Tab
        & "-"
        & Tab
        & "-"
        & LF;
      T         : constant Table := Parse ("r.tsv", Head & Body_Text);
      Good      : constant R.Report := R.Replay (T, "f", Exact'Access);
   begin
      Assert
        (Good.Rows = 2 and Good.Failures = 0 and Good.X_Rows = 1,
         "exact passes");
      Assert
        (R.Replay (T, "f", Wrong'Access).Failures > 0, "wrong value fails");
      Assert
        (R.Replay (T, "f", Not_A_Number'Access).Failures > 0, "NaN fails");
      Assert
        (R.Replay (T, "absent", Exact'Access).Failures = 1,
         "missing function fails");
      Assert
        (R.Replay (T, "e", Bad_Input'Access).Failures = 0
         and R.Replay (T, "e", Bad_Input'Access).Error_Rows = 1,
         "error row matches");
      Assert
        (R.Replay (T, "e", Exact'Access).Failures = 1,
         "error row needs error");
   end Replay_Rules;
end Fixture_Tests;
