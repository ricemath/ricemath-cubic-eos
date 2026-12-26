with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Cubic_Eos.Float_Ops;

package body Ricemath_Cubic_Eos.Uncertain_Eos
  with SPARK_Mode => Off
is
   package Ops is new Float_Ops (Real);
   package LF renames Ada.Numerics.Long_Elementary_Functions;

   Switch : constant Long_Float := 0.491;

   subtype Count_Range is Positive range 1 .. 4;
   type Vec is array (Count_Range) of Long_Float;
   type Names_Array is array (Count_Range) of String (1 .. 5);
   type Last_Array is array (Count_Range) of Positive;
   type Eval is record
      Val : Long_Float;
      G   : Vec;
   end record;

   Names_M : constant Names_Array := ["omega", "     ", "     ", "     "];
   Names_A : constant Names_Array := ["omega", "tr   ", "     ", "     "];
   Names_P : constant Names_Array := ["tc   ", "pc   ", "omega", "t    "];
   Last_M  : constant Last_Array := [5, 1, 1, 1];
   Last_A  : constant Last_Array := [5, 2, 1, 1];
   Last_P  : constant Last_Array := [2, 2, 5, 1];

   function Failed (Fault : Error) return Result;
   function Failed (Fault : Error) return Result
   is (case Fault.Kind is
         when Success        => raise Program_Error,
         when Invalid_Input  =>
           (Invalid_Input,
            0,
            Fault.Name_Length,
            Fault.Reason_Length,
            False,
            Fault),
         when No_Value       =>
           (No_Value, 0, Fault.Name_Length, Fault.Reason_Length, False, Fault),
         when No_Convergence =>
           (No_Convergence,
            0,
            Fault.Name_Length,
            Fault.Reason_Length,
            False,
            Fault));

   --  The m polynomial and its derivative in Long_Float, as in the Rust core.
   procedure M_Poly
     (Model : Family; W : Long_Float; Hi : Boolean; M, Dm : out Long_Float);
   procedure M_Poly
     (Model : Family; W : Long_Float; Hi : Boolean; M, Dm : out Long_Float) is
   begin
      if Model = Van_Der_Waals then
         M := 0.0;
         Dm := 0.0;
      elsif Model = Srk then
         M := (-0.176 * W + 1.574) * W + 0.480;
         Dm := -0.352 * W + 1.574;
      elsif Model = Pr78 and then Hi then
         M := ((0.016_666 * W - 0.164_423) * W + 1.485_03) * W + 0.379_642;
         Dm := (3.0 * 0.016_666 * W - 2.0 * 0.164_423) * W + 1.485_03;
      else
         M := (-0.269_92 * W + 1.542_26) * W + 0.374_64;
         Dm := -0.539_84 * W + 1.542_26;
      end if;
   end M_Poly;

   --  Value and full gradient in Long_Float. Which: 1 M_Factor,
   --  2 Alpha (omega, tr), 3 Pure_A (tc, pc, omega, t).
   function Evaluate
     (Which : Positive; Model : Family; X : Vec; Hi : Boolean) return Eval;
   function Evaluate
     (Which : Positive; Model : Family; X : Vec; Hi : Boolean) return Eval
   is
      Out_Eval : Eval := (0.0, [others => 0.0]);
      M, Dm    : Long_Float;
   begin
      case Which is
         when 1      =>
            M_Poly (Model, X (1), Hi, M, Dm);
            Out_Eval.Val := M;
            Out_Eval.G (1) := Dm;

         when 2      =>
            M_Poly (Model, X (1), Hi, M, Dm);
            declare
               St : constant Long_Float := LF.Sqrt (X (2));
               S  : constant Long_Float := 1.0 + M * (1.0 - St);
            begin
               Out_Eval.Val := S * S;
               Out_Eval.G (1) := 2.0 * S * (1.0 - St) * Dm;
               Out_Eval.G (2) := -S * M / St;
            end;

         when 5      =>
            Out_Eval.Val :=
              Ops.To_F64 (E.Omega_B (Model))
              * N.Gas_Constant_64
              * X (1)
              / X (2);
            Out_Eval.G (1) := Out_Eval.Val / X (1);
            Out_Eval.G (2) := -Out_Eval.Val / X (2);

         when 4      =>
            M_Poly (Model, X (3), Hi, M, Dm);
            declare
               Rtc  : constant Long_Float := N.Gas_Constant_64 * X (1);
               Ac   : constant Long_Float :=
                 Ops.To_F64 (E.Omega_A (Model)) * Rtc * Rtc / X (2);
               St   : constant Long_Float := LF.Sqrt (X (4) / X (1));
               Rt   : constant Long_Float := LF.Sqrt (X (1) * X (4));
               S    : constant Long_Float := 1.0 + M * (1.0 - St);
               D    : constant Long_Float := -Ac * M * S / Rt;
               S_Tc : constant Long_Float :=
                 M * X (4) / (2.0 * St * X (1) * X (1));
            begin
               Out_Eval.Val := D;
               Out_Eval.G (1) := 1.5 * D / X (1) + (-Ac * M / Rt) * S_Tc;
               Out_Eval.G (2) := -D / X (2);
               Out_Eval.G (3) := -Ac / Rt * (Dm * S + M * Dm * (1.0 - St));
               Out_Eval.G (4) :=
                 -D / (2.0 * X (4)) + Ac * M * M / (2.0 * X (1) * X (4));
            end;

         when others =>
            M_Poly (Model, X (3), Hi, M, Dm);
            declare
               R  : constant Long_Float := N.Gas_Constant_64;
               Oa : constant Long_Float := Ops.To_F64 (E.Omega_A (Model));
               Ac : constant Long_Float :=
                 Oa * (R * X (1)) * (R * X (1)) / X (2);
               St : constant Long_Float := LF.Sqrt (X (4) / X (1));
               S  : constant Long_Float := 1.0 + M * (1.0 - St);
               A  : constant Long_Float := Ac * (S * S);
            begin
               Out_Eval.Val := A;
               Out_Eval.G (1) := 2.0 * A / X (1) + Ac * S * M * St / X (1);
               Out_Eval.G (2) := -A / X (2);
               Out_Eval.G (3) := Ac * 2.0 * S * (1.0 - St) * Dm;
               Out_Eval.G (4) := -Ac * S * M / (X (1) * St);
            end;
      end case;
      return Out_Eval;
   end Evaluate;

   function Std_Of
     (Count : Positive; G, Sd : Vec; Corr : N.Real_Array) return Long_Float;
   function Std_Of
     (Count : Positive; G, Sd : Vec; Corr : N.Real_Array) return Long_Float
   is
      Sum : Long_Float := 0.0;
   begin
      for I in 1 .. Count loop
         for J in 1 .. Count loop
            Sum :=
              Sum
              + G (I)
                * G (J)
                * Sd (I)
                * Sd (J)
                * (if Corr'Length = 0
                   then (if I = J then 1.0 else 0.0)
                   else
                     Ops.To_F64
                       (Corr (Corr'First + (I - 1) * Count + (J - 1))));
         end loop;
      end loop;
      return (if Sum > 0.0 then LF.Sqrt (Sum) else 0.0);
   end Std_Of;

   function Near_Index
     (Count, Om_Index : Positive; X, U1 : Vec) return Natural;
   function Near_Index (Count, Om_Index : Positive; X, U1 : Vec) return Natural
   is
   begin
      for I in 1 .. Count loop
         declare
            Lo  : constant Long_Float := X (I) - 2.0 * U1 (I);
            Hi  : constant Long_Float := X (I) + 2.0 * U1 (I);
            Bad : constant Boolean :=
              (if I = Om_Index then Lo < -1.0 or else Hi > 3.0 else Lo <= 0.0);
         begin
            if U1 (I) > 0.0 and then Bad then
               return I;
            end if;
         end;
      end loop;
      return 0;
   end Near_Index;

   function Seam_Step_Failure return Result;
   function Seam_Step_Failure return Result is
      F : constant Error :=
        Failure
          (No_Value,
           "the formula changes within 2 standard "
           & "deviations and the output steps");
   begin
      return (No_Value, 0, F.Name_Length, F.Reason_Length, True, F);
   end Seam_Step_Failure;

   --  Seam: the PR78 polynomial switches within 2 std_dev of omega. Stepped
   --  is True when the output steps across the seam.
   procedure Seam_Adjust
     (Which    : Positive;
      Model    : Family;
      Om_Index : Positive;
      X, U1    : Vec;
      Corr     : N.Real_Array;
      Count    : Positive;
      G        : in out Vec;
      Sd       : in out Long_Float;
      Near     : in out Natural;
      Stepped  : out Boolean);
   procedure Seam_Adjust
     (Which    : Positive;
      Model    : Family;
      Om_Index : Positive;
      X, U1    : Vec;
      Corr     : N.Real_Array;
      Count    : Positive;
      G        : in out Vec;
      Sd       : in out Long_Float;
      Near     : in out Natural;
      Stepped  : out Boolean) is
   begin
      Stepped := False;
      if Which /= 5
        and then Model = Pr78
        and then U1 (Om_Index) > 0.0
        and then abs (X (Om_Index) - Switch) <= 2.0 * U1 (Om_Index)
      then
         declare
            Xs   : Vec := X;
            Lo_S : Eval;
            Hi_S : Eval;
         begin
            Xs (Om_Index) := Switch;
            Lo_S := Evaluate (Which, Model, Xs, False);
            Hi_S := Evaluate (Which, Model, Xs, True);
            declare
               G0   : constant Eval := Evaluate (Which, Model, X, False);
               G1   : constant Eval := Evaluate (Which, Model, X, True);
               S0   : constant Long_Float := Std_Of (Count, G0.G, U1, Corr);
               S1   : constant Long_Float := Std_Of (Count, G1.G, U1, Corr);
               Step : constant Long_Float := abs (Hi_S.Val - Lo_S.Val);
               Big  : constant Long_Float := Long_Float'Max (S0, S1);
            begin
               if Step > 0.01 * Big then
                  Stepped := True;
                  return;
               end if;
               declare
                  Chosen : constant Vec := (if S0 >= S1 then G0.G else G1.G);
                  Scale  : constant Long_Float :=
                    (if Big > 0.0 then (Big + Step) / Big else 1.0);
               begin
                  for I in 1 .. Count loop
                     G (I) := Chosen (I) * Scale;
                  end loop;
                  Sd := Big + Step;
                  Near := Om_Index;
               end;
            end;
         end;
      end if;
   end Seam_Adjust;

   function Compute
     (Which : Positive;
      Model : Family;
      Count : Positive;
      X, U1 : Vec;
      Names : Names_Array;
      Lasts : Last_Array;
      Corr  : N.Real_Array) return Result;
   function Compute
     (Which : Positive;
      Model : Family;
      Count : Positive;
      X, U1 : Vec;
      Names : Names_Array;
      Lasts : Last_Array;
      Corr  : N.Real_Array) return Result
   is
      Om_Index : constant Positive := (if Which >= 3 then 3 else 1);
   begin
      for I in 1 .. Count loop
         if not Ops.Is_Finite (Ops.From_F64 (U1 (I))) or else U1 (I) < 0.0 then
            return
              Failed
                (Invalid
                   ("std_dev",
                    "of input "
                    & Names (I) (1 .. Lasts (I))
                    & " must be finite and >= 0"));
         end if;
      end loop;
      declare
         Plain : constant N.Scalar_Result :=
           (case Which is
              when 1      => E.M_Factor (Model, Ops.From_F64 (X (1))),
              when 2      =>
                E.Alpha (Model, Ops.From_F64 (X (1)), Ops.From_F64 (X (2))),
              when 4      =>
                E.Pure_Da_Dt
                  (Model,
                   (Ops.From_F64 (X (1)),
                    Ops.From_F64 (X (2)),
                    Ops.From_F64 (X (3))),
                   Ops.From_F64 (X (4))),
              when 5      =>
                E.Pure_B
                  (Model,
                   (Ops.From_F64 (X (1)),
                    Ops.From_F64 (X (2)),
                    Ops.From_F64 (X (3)))),
              when others =>
                E.Pure_A
                  (Model,
                   (Ops.From_F64 (X (1)),
                    Ops.From_F64 (X (2)),
                    Ops.From_F64 (X (3))),
                   Ops.From_F64 (X (4))));
      begin
         if Plain.Kind /= Success then
            return Failed (Plain.Fault);
         end if;
         if Corr'Length /= 0 and then Corr'Length /= Count * Count then
            return
              Failed
                (Invalid
                   ("corr",
                    "must be empty or hold an n by n row-major matrix"));
         end if;
         declare
            Nominal : constant Eval :=
              Evaluate (Which, Model, X, X (Om_Index) > Switch);
            G       : Vec := Nominal.G;
            Sd      : Long_Float := Std_Of (Count, G, U1, Corr);
            Near    : Natural := 0;
            Stepped : Boolean;
         begin
            Near := Near_Index (Count, Om_Index, X, U1);
            Seam_Adjust
              (Which,
               Model,
               Om_Index,
               X,
               U1,
               Corr,
               Count,
               G,
               Sd,
               Near,
               Stepped);
            if Stepped then
               return Seam_Step_Failure;
            end if;
            declare
               Sd_R : constant Real := Ops.From_F64 (Sd);
               Grad : N.Real_Array (1 .. Count);
            begin
               for I in 1 .. Count loop
                  Grad (I) := Ops.From_F64 (G (I));
               end loop;
               if not Ops.Is_Finite (Sd_R) then
                  return
                    Failed
                      (Failure
                         (No_Value, "std_dev or gradient is not finite"));
               end if;
               for I in 1 .. Count loop
                  if not Ops.Is_Finite (Grad (I)) then
                     return
                       Failed
                         (Failure
                            (No_Value, "std_dev or gradient is not finite"));
                  end if;
               end loop;
               if Near = 0 then
                  return
                    (Success,
                     Count,
                     0,
                     0,
                     False,
                     Plain.Value,
                     Sd_R,
                     Grad,
                     Normal,
                     "");
               end if;
               return
                 (Success,
                  Count,
                  Lasts (Near),
                  0,
                  False,
                  Plain.Value,
                  Sd_R,
                  Grad,
                  Near_Limit,
                  Names (Near) (1 .. Lasts (Near)));
            end;
         end;
      end;
   end Compute;

   function M_Factor
     (Model : Family; Omega : Measured; Corr : N.Real_Array := No_Correlation)
      return Result
   is (Compute
         (1,
          Model,
          1,
          [Ops.To_F64 (Omega.Value), 0.0, 0.0, 0.0],
          [Ops.To_F64 (Omega.Std_Dev), 0.0, 0.0, 0.0],
          Names_M,
          Last_M,
          Corr));

   function Alpha
     (Model : Family;
      Omega : Measured;
      Tr    : Measured;
      Corr  : N.Real_Array := No_Correlation) return Result
   is (Compute
         (2,
          Model,
          2,
          [Ops.To_F64 (Omega.Value), Ops.To_F64 (Tr.Value), 0.0, 0.0],
          [Ops.To_F64 (Omega.Std_Dev), Ops.To_F64 (Tr.Std_Dev), 0.0, 0.0],
          Names_A,
          Last_A,
          Corr));

   function Pure_A
     (Model : Family;
      Comp  : Measured_Component;
      T     : Measured;
      Corr  : N.Real_Array := No_Correlation) return Result
   is (Compute
         (3,
          Model,
          4,
          [Ops.To_F64 (Comp.Tc.Value),
           Ops.To_F64 (Comp.Pc.Value),
           Ops.To_F64 (Comp.Omega.Value),
           Ops.To_F64 (T.Value)],
          [Ops.To_F64 (Comp.Tc.Std_Dev),
           Ops.To_F64 (Comp.Pc.Std_Dev),
           Ops.To_F64 (Comp.Omega.Std_Dev),
           Ops.To_F64 (T.Std_Dev)],
          Names_P,
          Last_P,
          Corr));

   function Pure_Da_Dt
     (Model : Family;
      Comp  : Measured_Component;
      T     : Measured;
      Corr  : N.Real_Array := No_Correlation) return Result
   is (Compute
         (4,
          Model,
          4,
          [Ops.To_F64 (Comp.Tc.Value),
           Ops.To_F64 (Comp.Pc.Value),
           Ops.To_F64 (Comp.Omega.Value),
           Ops.To_F64 (T.Value)],
          [Ops.To_F64 (Comp.Tc.Std_Dev),
           Ops.To_F64 (Comp.Pc.Std_Dev),
           Ops.To_F64 (Comp.Omega.Std_Dev),
           Ops.To_F64 (T.Std_Dev)],
          Names_P,
          Last_P,
          Corr));

   function Pure_B
     (Model : Family;
      Comp  : Measured_Component;
      Corr  : N.Real_Array := No_Correlation) return Result
   is (Compute
         (5,
          Model,
          3,
          [Ops.To_F64 (Comp.Tc.Value),
           Ops.To_F64 (Comp.Pc.Value),
           Ops.To_F64 (Comp.Omega.Value),
           0.0],
          [Ops.To_F64 (Comp.Tc.Std_Dev),
           Ops.To_F64 (Comp.Pc.Std_Dev),
           Ops.To_F64 (Comp.Omega.Std_Dev),
           0.0],
          Names_P,
          Last_P,
          Corr));

   function Image (R : Result) return String is
   begin
      if R.Kind /= Success then
         if R.Unavailable then
            return "unavailable";
         end if;
         return
           (case R.Kind is
              when Invalid_Input  => "invalid_input: " & R.Fault.Name,
              when No_Value       => "no_value",
              when No_Convergence => "no_convergence",
              when Success        => "");
      end if;
      declare
         Base : constant String :=
           Real'Image (R.Value) & " +/-" & Real'Image (R.Std_Dev);
      begin
         return
           (if R.Note = Near_Limit
            then Base & "; near_limit: " & R.Input
            else Base);
      end;
   end Image;
end Ricemath_Cubic_Eos.Uncertain_Eos;
