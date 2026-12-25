with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Roots;

package body Ricemath_Cubic_Eos.Alpha
  with SPARK_Mode => Off
is
   package Ops is new Float_Ops (Real);
   package E is new Eos (Real, N);
   package R is new Roots (Real, N);
   package M is new Mixing (Real, N);
   function Fail (Fault : Error) return Derivs_Result;
   function Fail (Fault : Error) return Derivs_Result is
   begin
      case Fault.Kind is
         when Success        =>
            raise Program_Error;

         when Invalid_Input  =>
            return
              (Kind          => Invalid_Input,
               Name_Length   => Fault.Name_Length,
               Reason_Length => Fault.Reason_Length,
               Fault         => Fault);

         when No_Value       =>
            return
              (Kind          => No_Value,
               Name_Length   => Fault.Name_Length,
               Reason_Length => Fault.Reason_Length,
               Fault         => Fault);

         when No_Convergence =>
            return
              (Kind          => No_Convergence,
               Name_Length   => Fault.Name_Length,
               Reason_Length => Fault.Reason_Length,
               Fault         => Fault);
      end case;
   end Fail;
   function Finite (D : Derivs) return Derivs_Result;
   function Finite (D : Derivs) return Derivs_Result is
   begin
      if Ops.Is_Finite (D.Value)
        and then Ops.Is_Finite (D.D1)
        and then Ops.Is_Finite (D.D2)
      then
         return
           (Kind => Success, Name_Length => 0, Reason_Length => 0, Item => D);
      end if;
      return Fail (E.Nonfinite);
   end Finite;
   function Power (U, Exponent : Real) return Real
   is (Ops.Exp (Exponent * Ops.Ln (U)));
   function Check_Param (Name : String; P : Real) return Error
   is (if Ops.Is_Finite (P)
       then (Success, 0, 0, "")
       else Invalid (Name, "must be finite"));
   function First_Bad (Form : Alpha_Form) return Error;
   function First_Bad (Form : Alpha_Form) return Error is
      Names : constant array (1 .. 3) of Character :=
        (if Form.Kind = Twu then "lmn" else "123");
      Ps    : constant array (1 .. 3) of Real := [Form.P1, Form.P2, Form.P3];
   begin
      for I in Ps'Range loop
         declare
            Name  : constant String :=
              (if Form.Kind = Twu then [Names (I)] else "c" & Names (I));
            Check : constant Error := Check_Param (Name, Ps (I));
         begin
            if Check.Kind /= Success then
               return Check;
            end if;
         end;
      end loop;
      return (Success, 0, 0, "");
   end First_Bad;
   function Alpha_Derivs (Form : Alpha_Form; Tc, T : Real) return Derivs_Result
   is
      Tc_Check : constant Error := E.Check_Positive ("tc", Tc);
      T_Check  : constant Error := E.Check_Positive ("t", T);
   begin
      if Tc_Check.Kind /= Success then
         return Fail (Tc_Check);
      elsif T_Check.Kind /= Success then
         return Fail (T_Check);
      end if;
      declare
         U         : constant Real := T / Tc;
         Half      : constant Real := 0.5;
         Bad       : constant Error :=
           (if Form.Kind = Rk_1949
            then (Success, 0, 0, "")
            else First_Bad (Form));
         V, D1, D2 : Real;
      begin
         if Bad.Kind /= Success then
            return Fail (Bad);
         end if;
         case Form.Kind is
            when Rk_1949         =>
               declare
                  R : constant Real := 1.0 / Ops.Sqrt (U);
               begin
                  V := R;
                  D1 := -Half * R / U;
                  D2 := 0.75 * R / (U * U);
               end;

            when Twu             =>
               declare
                  L  : constant Real := Form.P1;
                  E1 : constant Real := Form.P3 * (Form.P2 - 1.0);
                  E2 : constant Real := Form.P3 * Form.P2;
                  Pe : constant Real := Power (U, E2);
                  Al : constant Real :=
                    Power (U, E1) * Ops.Exp (L * (1.0 - Pe));
                  G  : constant Real := (E1 - L * E2 * Pe) / U;
                  Gp : constant Real :=
                    (-E1 - L * E2 * (E2 - 1.0) * Pe) / (U * U);
               begin
                  V := Al;
                  D1 := Al * G;
                  D2 := Al * (G * G + Gp);
               end;

            when Mathias_Copeman =>
               declare
                  C1  : constant Real := Form.P1;
                  C2  : constant Real := (if U < 1.0 then Form.P2 else 0.0);
                  C3  : constant Real := (if U < 1.0 then Form.P3 else 0.0);
                  S   : constant Real := Ops.Sqrt (U);
                  W   : constant Real := 1.0 - S;
                  F   : constant Real := 1.0 + W * (C1 + W * (C2 + W * C3));
                  Q   : constant Real := C1 + W * (2.0 * C2 + W * 3.0 * C3);
                  Fp  : constant Real := -Q / (2.0 * S);
                  Fpp : constant Real :=
                    (2.0 * C2 + 6.0 * C3 * W) / (4.0 * U) + Q / (4.0 * S * U);
               begin
                  if F <= 0.0 or else not Ops.Is_Finite (F) then
                     return
                       Fail
                         (Invalid
                            ("t", "the Mathias-Copeman base must be > 0"));
                  end if;
                  V := F * F;
                  D1 := 2.0 * F * Fp;
                  D2 := 2.0 * (Fp * Fp + F * Fpp);
               end;
         end case;
         return Finite ((V, D1 / Tc, D2 / (Tc * Tc)));
      end;
   end Alpha_Derivs;
   function Pure_A_Derivs
     (Model : Family; Comp : N.Component; T : Real; Form : Alpha_Form)
      return Derivs_Result
   is
      Check : constant Error := E.Check_Component (Comp);
   begin
      if Check.Kind /= Success then
         return Fail (Check);
      end if;
      declare
         Al  : constant Derivs_Result := Alpha_Derivs (Form, Comp.Tc, T);
         Rtc : constant Real := N.Gas_Constant * Comp.Tc;
         Ac  : constant Real := E.Omega_A (Model) * Rtc * Rtc / Comp.Pc;
      begin
         if Al.Kind /= Success then
            return Al;
         end if;
         return
           Finite ((Ac * Al.Item.Value, Ac * Al.Item.D1, Ac * Al.Item.D2));
      end;
   end Pure_A_Derivs;
   function Pure_B_Of (Model : Family; Comp : N.Component) return Real
   is (E.Omega_B (Model) * N.Gas_Constant * Comp.Tc / Comp.Pc);
   function Pressure_Alpha
     (Model : Family;
      Comp  : N.Component;
      T, V  : Real;
      Form  : Alpha_Form) return N.Scalar_Result
   is
      Al : constant Derivs_Result := Pure_A_Derivs (Model, Comp, T, Form);
   begin
      if Al.Kind /= Success then
         return E.From_Error (Al.Fault);
      end if;
      declare
         Cv : constant Error := E.Check_Positive ("v", V);
         B  : constant Real := Pure_B_Of (Model, Comp);
         D  : constant E.Delta_Pair := E.Deltas (Model);
      begin
         if Cv.Kind /= Success then
            return E.From_Error (Cv);
         elsif V <= B then
            return E.From_Error (Invalid ("v", "must be greater than b"));
         end if;
         return
           E.Value
             ((N.Gas_Constant * T)
              / (V - B)
              - Al.Item.Value / ((V + D.D1 * B) * (V + D.D2 * B)));
      end;
   end Pressure_Alpha;
   function Reduced_Pure
     (Model : Family;
      Comp  : N.Component;
      T, P  : Real;
      Form  : Alpha_Form;
      State : out N.Reduced) return Error;
   function Reduced_Pure
     (Model : Family;
      Comp  : N.Component;
      T, P  : Real;
      Form  : Alpha_Form;
      State : out N.Reduced) return Error
   is
      Cp : constant Error := E.Check_Positive ("p", P);
   begin
      State := (0.0, 0.0);
      if Cp.Kind /= Success then
         return Cp;
      end if;
      declare
         Al : constant Derivs_Result := Pure_A_Derivs (Model, Comp, T, Form);
      begin
         if Al.Kind /= Success then
            return Al.Fault;
         end if;
         declare
            Rt : constant Real := N.Gas_Constant * T;
         begin
            State :=
              (A => Al.Item.Value * P / (Rt * Rt),
               B => Pure_B_Of (Model, Comp) * P / Rt);
         end;
      end;
      return (Success, 0, 0, "");
   end Reduced_Pure;
   function Z_Alpha
     (Model : Family;
      Comp  : N.Component;
      T, P  : Real;
      Which : Phase;
      Form  : Alpha_Form) return N.Scalar_Result
   is
      State : N.Reduced;
      Fault : constant Error := Reduced_Pure (Model, Comp, T, P, Form, State);
   begin
      if Fault.Kind /= Success then
         return E.From_Error (Fault);
      end if;
      return R.Z_Phase (Model, State.A, State.B, Which);
   end Z_Alpha;
   function Ln_Phi_Alpha
     (Model : Family;
      Comp  : N.Component;
      T, P  : Real;
      Which : Phase;
      Form  : Alpha_Form;
      Z     : out Real) return N.Scalar_Result
   is
      State : N.Reduced;
      Fault : constant Error := Reduced_Pure (Model, Comp, T, P, Form, State);
   begin
      Z := 0.0;
      if Fault.Kind /= Success then
         return E.From_Error (Fault);
      end if;
      declare
         Zr : constant N.Scalar_Result :=
           R.Z_Phase (Model, State.A, State.B, Which);
      begin
         if Zr.Kind /= Success then
            return Zr;
         end if;
         declare
            Zv  : constant Real := Zr.Value;
            D   : constant E.Delta_Pair := E.Deltas (Model);
            L   : constant Real := E.Log_Term (State, Model, Zv);
            Lzb : constant Real := E.Ln_Z_Minus_B (State, Zv);
            Q   : constant Real :=
              State.B
              / (Zv - State.B)
              - (State.A * Zv)
                / ((Zv + D.D1 * State.B) * (Zv + D.D2 * State.B));
            Ab  : constant Real := State.A / State.B;
            Res : constant N.Scalar_Result :=
              E.Value ((Q - Lzb) - Ab * (2.0 - 1.0) * L);
         begin
            if Res.Kind = Success then
               Z := Zv;
            end if;
            return Res;
         end;
      end;
   end Ln_Phi_Alpha;
   --  Mixture a and b; Work (1 .. n) gets a_i, Work (n+1 .. 2n) gets
   --  sum_j xn_j (1 - kij) sqrt(a_i a_j).
   function Mixture_Terms
     (Mix   : N.Mixture;
      Forms : Form_Array;
      X     : N.Real_Array;
      T     : Real;
      Work  : in out N.Real_Array;
      A, B  : out Real) return Error;
   function Mixture_Terms
     (Mix   : N.Mixture;
      Forms : Form_Array;
      X     : N.Real_Array;
      T     : Real;
      Work  : in out N.Real_Array;
      A, B  : out Real) return Error
   is
      Count : constant Natural := M.Count (Mix);
      Sum   : constant N.Scalar_Result := E.Check_Fractions ("x", X, Count);
      Ct    : constant Error := E.Check_Positive ("t", T);
   begin
      A := 0.0;
      B := 0.0;
      if Sum.Kind /= Success then
         return Sum.Fault;
      elsif Ct.Kind /= Success then
         return Ct;
      elsif Forms'Length < Count then
         return Invalid ("forms", "the slice is too short");
      elsif Work'Length / Alpha_Work < Count then
         return Invalid ("work", "the slice is too short");
      end if;
      for I in 0 .. Count - 1 loop
         declare
            Al : constant Derivs_Result :=
              Pure_A_Derivs
                (M.Model (Mix),
                 Mix.Components (Mix.Components'First + I),
                 T,
                 Forms (Forms'First + I));
         begin
            if Al.Kind /= Success then
               return Al.Fault;
            end if;
            Work (Work'First + I) := Al.Item.Value;
         end;
      end loop;
      for I in 0 .. Count - 1 loop
         declare
            Acc : Real := 0.0;
            Ai  : constant Real := Work (Work'First + I);
         begin
            for J in 0 .. Count - 1 loop
               Acc :=
                 Acc
                 + (X (X'First + J) / Sum.Value)
                   * (1.0 - M.Kij (Mix, I, J))
                   * Ops.Sqrt (Ai * Work (Work'First + J));
            end loop;
            Work (Work'First + Count + I) := Acc;
            A := A + (X (X'First + I) / Sum.Value) * Acc;
            B :=
              B
              + (X (X'First + I) / Sum.Value)
                * Pure_B_Of
                    (M.Model (Mix), Mix.Components (Mix.Components'First + I));
         end;
      end loop;
      if not Ops.Is_Finite (A) then
         return E.Nonfinite;
      end if;
      return (Success, 0, 0, "");
   end Mixture_Terms;
   function Mixture_Pressure_Alpha
     (Mix   : N.Mixture;
      Forms : Form_Array;
      X     : N.Real_Array;
      T, V  : Real;
      Work  : in out N.Real_Array) return N.Scalar_Result
   is
      Am, Bm : Real;
      Fault  : constant Error :=
        Mixture_Terms (Mix, Forms, X, T, Work, Am, Bm);
   begin
      if Fault.Kind /= Success then
         return E.From_Error (Fault);
      end if;
      declare
         Cv : constant Error := E.Check_Positive ("v", V);
         D  : constant E.Delta_Pair := E.Deltas (M.Model (Mix));
      begin
         if Cv.Kind /= Success then
            return E.From_Error (Cv);
         elsif V <= Bm then
            return E.From_Error (Invalid ("v", "must be greater than b"));
         end if;
         return
           E.Value
             ((N.Gas_Constant * T)
              / (V - Bm)
              - Am / ((V + D.D1 * Bm) * (V + D.D2 * Bm)));
      end;
   end Mixture_Pressure_Alpha;
   function Mixture_Reduced
     (Mix   : N.Mixture;
      Forms : Form_Array;
      X     : N.Real_Array;
      T, P  : Real;
      Work  : in out N.Real_Array;
      State : out N.Reduced;
      Am    : out Real) return Error;
   function Mixture_Reduced
     (Mix   : N.Mixture;
      Forms : Form_Array;
      X     : N.Real_Array;
      T, P  : Real;
      Work  : in out N.Real_Array;
      State : out N.Reduced;
      Am    : out Real) return Error
   is
      Cp : constant Error := E.Check_Positive ("p", P);
      Bm : Real;
   begin
      State := (0.0, 0.0);
      Am := 0.0;
      if Cp.Kind /= Success then
         return Cp;
      end if;
      declare
         Fault : constant Error :=
           Mixture_Terms (Mix, Forms, X, T, Work, Am, Bm);
         Rt    : constant Real := N.Gas_Constant * T;
      begin
         if Fault.Kind /= Success then
            return Fault;
         end if;
         State := (A => Am * P / (Rt * Rt), B => Bm * P / Rt);
      end;
      return (Success, 0, 0, "");
   end Mixture_Reduced;
   function Mixture_Z_Alpha
     (Mix   : N.Mixture;
      Forms : Form_Array;
      X     : N.Real_Array;
      T, P  : Real;
      Which : Phase;
      Work  : in out N.Real_Array) return N.Scalar_Result
   is
      State : N.Reduced;
      Am    : Real;
      Fault : constant Error :=
        Mixture_Reduced (Mix, Forms, X, T, P, Work, State, Am);
   begin
      if Fault.Kind /= Success then
         return E.From_Error (Fault);
      end if;
      return R.Z_Phase (M.Model (Mix), State.A, State.B, Which);
   end Mixture_Z_Alpha;
   function Mixture_Ln_Phi_Alpha
     (Mix    : N.Mixture;
      Forms  : Form_Array;
      X      : N.Real_Array;
      T, P   : Real;
      Which  : Phase;
      Work   : in out N.Real_Array;
      Output : in out N.Real_Array;
      Z      : out Real) return Error
   is
      Count : constant Natural := M.Count (Mix);
      State : N.Reduced;
      Am    : Real;
   begin
      Z := 0.0;
      if Output'Length < Count then
         return Invalid ("out", "the slice is too short");
      end if;
      declare
         Fault : constant Error :=
           Mixture_Reduced (Mix, Forms, X, T, P, Work, State, Am);
      begin
         if Fault.Kind /= Success then
            return Fault;
         end if;
      end;
      declare
         Model : constant Family := M.Model (Mix);
         Zr    : constant N.Scalar_Result :=
           R.Z_Phase (Model, State.A, State.B, Which);
      begin
         if Zr.Kind /= Success then
            return Zr.Fault;
         end if;
         declare
            Zv  : constant Real := Zr.Value;
            D   : constant E.Delta_Pair := E.Deltas (Model);
            Bm  : constant Real := State.B * N.Gas_Constant * T / P;
            L   : constant Real := E.Log_Term (State, Model, Zv);
            Lzb : constant Real := E.Ln_Z_Minus_B (State, Zv);
            Q   : constant Real :=
              State.B
              / (Zv - State.B)
              - (State.A * Zv)
                / ((Zv + D.D1 * State.B) * (Zv + D.D2 * State.B));
            Ab  : constant Real := State.A / State.B;
         begin
            for I in 0 .. Count - 1 loop
               declare
                  Bi : constant Real :=
                    Pure_B_Of
                      (Model, Mix.Components (Mix.Components'First + I))
                    / Bm;
                  S  : constant Real := Work (Work'First + Count + I);
                  V  : constant N.Scalar_Result :=
                    E.Value
                      ((Bi * Q - Lzb) - Ab * ((2.0 * S) / Am - Bi) * L);
               begin
                  if V.Kind /= Success then
                     return V.Fault;
                  end if;
                  Output (Output'First + I) := V.Value;
               end;
            end loop;
            Z := Zv;
         end;
      end;
      return (Success, 0, 0, "");
   end Mixture_Ln_Phi_Alpha;
end Ricemath_Cubic_Eos.Alpha;
