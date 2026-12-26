with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Cubic_Eos.Float_Ops;

package body Ricemath_Cubic_Eos.Uncertain_Alpha
  with SPARK_Mode => Off
is
   package Ops is new Float_Ops (Real);
   package LF renames Ada.Numerics.Long_Elementary_Functions;
   use type A.Form_Kind;

   subtype Count_Range is Positive range 1 .. 4;
   type Vec is array (Count_Range) of Long_Float;
   type Names_Array is array (Count_Range) of String (1 .. 5);
   type Last_Array is array (Count_Range) of Positive;
   type Eval is record
      Val : Long_Float;
      G   : Vec;
   end record;
   --  Side of the Mathias-Copeman switch: from the nominal point, or forced.
   type Side is (Nominal, Low, High);
   type Series is array (0 .. 3) of Long_Float;

   Names_T : constant Names_Array := ["tc   ", "t    ", "     ", "     "];
   Names_P : constant Names_Array := ["tc   ", "pc   ", "omega", "t    "];
   Last_T  : constant Last_Array := [2, 1, 1, 1];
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

   --  alpha(u) and its first three derivatives with respect to u = T / Tc.
   function Alpha_Series
     (Form : A.Alpha_Form; U : Long_Float; Hi : Boolean) return Series;
   function Alpha_Series
     (Form : A.Alpha_Form; U : Long_Float; Hi : Boolean) return Series is
   begin
      case Form.Kind is
         when A.Rk_1949         =>
            declare
               R : constant Long_Float := 1.0 / LF.Sqrt (U);
            begin
               return
                 [R,
                  -0.5 * R / U,
                  0.75 * R / (U * U),
                  -1.875 * R / (U * U * U)];
            end;

         when A.Twu             =>
            declare
               L  : constant Long_Float := Ops.To_F64 (Form.P1);
               M  : constant Long_Float := Ops.To_F64 (Form.P2);
               Nn : constant Long_Float := Ops.To_F64 (Form.P3);
               E1 : constant Long_Float := Nn * (M - 1.0);
               E2 : constant Long_Float := Nn * M;
               Pe : constant Long_Float := LF."**" (U, E2);
               Al : constant Long_Float :=
                 LF."**" (U, E1) * LF.Exp (L * (1.0 - Pe));
               G  : constant Long_Float := (E1 - L * E2 * Pe) / U;
               Gp : constant Long_Float :=
                 (-E1 - L * E2 * (E2 - 1.0) * Pe) / (U * U);
               Gq : constant Long_Float :=
                 (2.0 * E1 + L * E2 * (E2 - 1.0) * (2.0 - E2) * Pe)
                 / (U * U * U);
            begin
               return
                 [Al,
                  Al * G,
                  Al * (G * G + Gp),
                  Al * (G * G * G + 3.0 * G * Gp + Gq)];
            end;

         when A.Mathias_Copeman =>
            declare
               C1   : constant Long_Float := Ops.To_F64 (Form.P1);
               C2   : constant Long_Float :=
                 (if Hi then 0.0 else Ops.To_F64 (Form.P2));
               C3   : constant Long_Float :=
                 (if Hi then 0.0 else Ops.To_F64 (Form.P3));
               S    : constant Long_Float := LF.Sqrt (U);
               W    : constant Long_Float := 1.0 - S;
               F    : constant Long_Float :=
                 1.0 + W * (C1 + W * (C2 + W * C3));
               Fw   : constant Long_Float :=
                 C1 + W * (2.0 * C2 + W * 3.0 * C3);
               Fww  : constant Long_Float := 2.0 * C2 + 6.0 * C3 * W;
               Fwww : constant Long_Float := 6.0 * C3;
               W1   : constant Long_Float := -0.5 / S;
               W2   : constant Long_Float := 0.25 / (S * U);
               W3   : constant Long_Float := -0.375 / (S * U * U);
               F1   : constant Long_Float := Fw * W1;
               F2   : constant Long_Float := Fww * W1 * W1 + Fw * W2;
               F3   : constant Long_Float :=
                 Fwww * W1 * W1 * W1 + 3.0 * Fww * W1 * W2 + Fw * W3;
            begin
               return
                 [F * F,
                  2.0 * F * F1,
                  2.0 * (F1 * F1 + F * F2),
                  2.0 * (3.0 * F1 * F2 + F * F3)];
            end;
      end case;
   end Alpha_Series;

   --  Value and gradient of one output. X: [tc, t] or [tc, pc, omega, t].
   function Evaluate
     (Form  : A.Alpha_Form;
      Model : Family;
      Pure  : Boolean;
      Which : Output;
      X     : Vec;
      Mode  : Side) return Eval;
   function Evaluate
     (Form  : A.Alpha_Form;
      Model : Family;
      Pure  : Boolean;
      Which : Output;
      X     : Vec;
      Mode  : Side) return Eval
   is
      Tc  : constant Long_Float := X (1);
      T   : constant Long_Float := (if Pure then X (4) else X (2));
      U   : constant Long_Float := T / Tc;
      Hi  : constant Boolean :=
        (case Mode is
           when Nominal => U >= 1.0,
           when Low     => False,
           when High    => True);
      S   : constant Series := Alpha_Series (Form, U, Hi);
      H   : Long_Float;
      Gt  : Long_Float;
      Gtc : Long_Float;
      Res : Eval := (0.0, [others => 0.0]);
   begin
      case Which is
         when Value_Output =>
            H := S (0);
            Gt := S (1) / Tc;
            Gtc := -U * S (1) / Tc;

         when D1_Output    =>
            H := S (1) / Tc;
            Gt := S (2) / (Tc * Tc);
            Gtc := -(S (1) + U * S (2)) / (Tc * Tc);

         when D2_Output    =>
            H := S (2) / (Tc * Tc);
            Gt := S (3) / (Tc * Tc * Tc);
            Gtc := -(2.0 * S (2) + U * S (3)) / (Tc * Tc * Tc);
      end case;
      if not Pure then
         Res.Val := H;
         Res.G (1) := Gtc;
         Res.G (2) := Gt;
      else
         declare
            Rtc : constant Long_Float := N.Gas_Constant_64 * Tc;
            Ac  : constant Long_Float :=
              Ops.To_F64 (E.Omega_A (Model)) * Rtc * Rtc / X (2);
         begin
            Res.Val := Ac * H;
            Res.G (1) := 2.0 * Ac * H / Tc + Ac * Gtc;
            Res.G (2) := -Ac * H / X (2);
            Res.G (3) := 0.0;
            Res.G (4) := Ac * Gt;
         end;
      end if;
      return Res;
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
     (Count : Positive; Pure : Boolean; X, U1 : Vec) return Natural;
   function Near_Index
     (Count : Positive; Pure : Boolean; X, U1 : Vec) return Natural is
   begin
      for I in 1 .. Count loop
         declare
            Lo  : constant Long_Float := X (I) - 2.0 * U1 (I);
            Hi  : constant Long_Float := X (I) + 2.0 * U1 (I);
            Bad : constant Boolean :=
              (if Pure and then I = 3
               then Lo < -1.0 or else Hi > 3.0
               else Lo <= 0.0);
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

   --  Seam: Mathias-Copeman drops c2 and c3 at T >= Tc. Stepped is True when
   --  the output steps across the seam.
   procedure Seam_Adjust
     (Form    : A.Alpha_Form;
      Model   : Family;
      Pure    : Boolean;
      Which   : Output;
      X, U1   : Vec;
      Corr    : N.Real_Array;
      Count   : Positive;
      G       : in out Vec;
      Sd      : in out Long_Float;
      Near    : in out Natural;
      Stepped : out Boolean);
   procedure Seam_Adjust
     (Form    : A.Alpha_Form;
      Model   : Family;
      Pure    : Boolean;
      Which   : Output;
      X, U1   : Vec;
      Corr    : N.Real_Array;
      Count   : Positive;
      G       : in out Vec;
      Sd      : in out Long_Float;
      Near    : in out Natural;
      Stepped : out Boolean)
   is
      Ti : constant Positive := Count;
   begin
      Stepped := False;
      if Form.Kind = A.Mathias_Copeman then
         declare
            Rho : constant Long_Float :=
              (if Corr'Length = 0
               then 0.0
               else Ops.To_F64 (Corr (Corr'First + (Ti - 1) * Count)));
            Var : constant Long_Float :=
              U1 (Ti)
              * U1 (Ti)
              + U1 (1) * U1 (1)
              - 2.0 * Rho * U1 (Ti) * U1 (1);
         begin
            if Var > 0.0 and then abs (X (Ti) - X (1)) <= 2.0 * LF.Sqrt (Var)
            then
               declare
                  Xs      : Vec := X;
                  G0      : Eval;
                  G1      : Eval;
                  Seam_Hi : Eval;
                  Seam_Lo : Eval;
               begin
                  Xs (Ti) := X (1);
                  G0 := Evaluate (Form, Model, Pure, Which, X, Low);
                  G1 := Evaluate (Form, Model, Pure, Which, X, High);
                  Seam_Hi := Evaluate (Form, Model, Pure, Which, Xs, High);
                  Seam_Lo := Evaluate (Form, Model, Pure, Which, Xs, Low);
                  declare
                     S0     : constant Long_Float :=
                       Std_Of (Count, G0.G, U1, Corr);
                     S1     : constant Long_Float :=
                       Std_Of (Count, G1.G, U1, Corr);
                     Step   : constant Long_Float :=
                       abs (Seam_Hi.Val - Seam_Lo.Val);
                     Big    : constant Long_Float := Long_Float'Max (S0, S1);
                     Chosen : constant Vec :=
                       (if S0 >= S1 then G0.G else G1.G);
                     Scale  : constant Long_Float :=
                       (if Big > 0.0 then (Big + Step) / Big else 1.0);
                  begin
                     if Step > 0.01 * Big then
                        Stepped := True;
                        return;
                     end if;
                     for I in 1 .. Count loop
                        G (I) := Chosen (I) * Scale;
                     end loop;
                     Sd := Big + Step;
                     Near := Ti;
                  end;
               end;
            end if;
         end;
      end if;
   end Seam_Adjust;

   function Compute
     (Form  : A.Alpha_Form;
      Model : Family;
      Pure  : Boolean;
      Which : Output;
      X, U1 : Vec;
      Corr  : N.Real_Array;
      Plain : A.Derivs_Result) return Result;
   function Compute
     (Form  : A.Alpha_Form;
      Model : Family;
      Pure  : Boolean;
      Which : Output;
      X, U1 : Vec;
      Corr  : N.Real_Array;
      Plain : A.Derivs_Result) return Result
   is
      Count : constant Positive := (if Pure then 4 else 2);
      Names : constant Names_Array := (if Pure then Names_P else Names_T);
      Lasts : constant Last_Array := (if Pure then Last_P else Last_T);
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
      if Corr'Length /= 0 and then Corr'Length /= Count * Count then
         return
           Failed
             (Invalid
                ("corr", "must be empty or hold an n by n row-major matrix"));
      end if;
      if Plain.Kind /= Success then
         return Failed (Plain.Fault);
      end if;
      declare
         Plain_Value  : constant Real :=
           (case Which is
              when Value_Output => Plain.Item.Value,
              when D1_Output    => Plain.Item.D1,
              when D2_Output    => Plain.Item.D2);
         Nominal_Eval : constant Eval :=
           Evaluate (Form, Model, Pure, Which, X, Nominal);
         G            : Vec := Nominal_Eval.G;
         Sd           : Long_Float := Std_Of (Count, G, U1, Corr);
         Near         : Natural := 0;
         Stepped      : Boolean;
      begin
         Near := Near_Index (Count, Pure, X, U1);
         Seam_Adjust
           (Form,
            Model,
            Pure,
            Which,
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
                   (Failure (No_Value, "std_dev or gradient is not finite"));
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
                  Plain_Value,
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
               Plain_Value,
               Sd_R,
               Grad,
               Near_Limit,
               Names (Near) (1 .. Lasts (Near)));
         end;
      end;
   end Compute;

   function Alpha_Derivs
     (Form  : A.Alpha_Form;
      Tc    : Measured;
      T     : Measured;
      Which : Output := Value_Output;
      Corr  : N.Real_Array := No_Correlation) return Result
   is (Compute
         (Form,
          Srk,
          False,
          Which,
          [Ops.To_F64 (Tc.Value), Ops.To_F64 (T.Value), 0.0, 0.0],
          [Ops.To_F64 (Tc.Std_Dev), Ops.To_F64 (T.Std_Dev), 0.0, 0.0],
          Corr,
          A.Alpha_Derivs (Form, Tc.Value, T.Value)));

   function Pure_A_Derivs
     (Model : Family;
      Comp  : Measured_Component;
      T     : Measured;
      Form  : A.Alpha_Form;
      Which : Output := Value_Output;
      Corr  : N.Real_Array := No_Correlation) return Result
   is (Compute
         (Form,
          Model,
          True,
          Which,
          [Ops.To_F64 (Comp.Tc.Value),
           Ops.To_F64 (Comp.Pc.Value),
           Ops.To_F64 (Comp.Omega.Value),
           Ops.To_F64 (T.Value)],
          [Ops.To_F64 (Comp.Tc.Std_Dev),
           Ops.To_F64 (Comp.Pc.Std_Dev),
           Ops.To_F64 (Comp.Omega.Std_Dev),
           Ops.To_F64 (T.Std_Dev)],
          Corr,
          A.Pure_A_Derivs
            (Model,
             (Comp.Tc.Value, Comp.Pc.Value, Comp.Omega.Value),
             T.Value,
             Form)));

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
end Ricemath_Cubic_Eos.Uncertain_Alpha;
