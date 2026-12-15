package body Ricemath_Cubic_Eos.Eos
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: EOS formulas use float arithmetic and library math.
   Ok          : constant Error := (Success, 0, 0, "");
   Root_Reason : constant String :=
     "1 + m (1 - sqrt(T / Tc)) must be > 0 "
     & "(far above the critical temperature)";

   function Deltas (Model : Family) return Delta_Pair is
   begin
      case Model is
         when Van_Der_Waals =>
            return (0.0, 0.0);

         when Srk           =>
            return (1.0, 0.0);

         when Pr | Pr78     =>
            return
              (Ops.From_F64 (2.414_213_562_373_095),
               Ops.From_F64 (-0.414_213_562_373_095_05));
      end case;
   end Deltas;

   function Delta_Diff (Model : Family) return Real is
   begin
      case Model is
         when Van_Der_Waals =>
            return 0.0;

         when Srk           =>
            return 1.0;

         when Pr | Pr78     =>
            return Ops.From_F64 (2.828_427_124_746_19);
      end case;
   end Delta_Diff;

   function Omega_A (Model : Family) return Real is
   begin
      case Model is
         when Van_Der_Waals =>
            return Ops.From_F64 (0.421_875);

         when Srk           =>
            return Ops.From_F64 (0.427_480_233_540_341_4);

         when Pr | Pr78     =>
            return Ops.From_F64 (0.457_235_528_921_382_2);
      end case;
   end Omega_A;

   function Omega_B (Model : Family) return Real is
   begin
      case Model is
         when Van_Der_Waals =>
            return Ops.From_F64 (0.125);

         when Srk           =>
            return Ops.From_F64 (0.086_640_349_964_957_72);

         when Pr | Pr78     =>
            return Ops.From_F64 (0.077_796_073_903_888_46);
      end case;
   end Omega_B;

   function From_Error (Fault : Error) return N.Scalar_Result;
   function From_Error (Fault : Error) return N.Scalar_Result is
   begin
      case Fault.Kind is
         when Success        =>
            return (Success, 0, 0, 0.0);

         when Invalid_Input  =>
            return
              (Invalid_Input, Fault.Name_Length, Fault.Reason_Length, Fault);

         when No_Value       =>
            return (No_Value, Fault.Name_Length, Fault.Reason_Length, Fault);

         when No_Convergence =>
            return
              (No_Convergence, Fault.Name_Length, Fault.Reason_Length, Fault);
      end case;
   end From_Error;

   function Value (V : Real) return N.Scalar_Result;
   function Value (V : Real) return N.Scalar_Result is
   begin
      if Ops.Is_Finite (V) then
         return (Success, 0, 0, V);
      end if;
      return
        From_Error
          (Failure (No_Value, "the result is not a finite value of the type"));
   end Value;

   function Check_Positive (Name : String; V : Real) return Error;
   function Check_Positive (Name : String; V : Real) return Error is
   begin
      if Ops.Is_Finite (V) and then V > 0.0 then
         return Ok;
      end if;
      return Invalid (Name, "must be finite and greater than 0");
   end Check_Positive;

   function Check_Omega (W : Real) return Error;
   function Check_Omega (W : Real) return Error is
   begin
      if Ops.Is_Finite (W) and then W >= -1.0 and then W <= 3.0 then
         return Ok;
      end if;
      return Invalid ("omega", "must be finite and in [-1, 3]");
   end Check_Omega;

   function Check_Component (Comp : N.Component) return Error;
   function Check_Component (Comp : N.Component) return Error is
      Tc_Check : constant Error := Check_Positive ("tc", Comp.Tc);
   begin
      if Tc_Check.Kind /= Success then
         return Tc_Check;
      end if;
      declare
         Pc_Check : constant Error := Check_Positive ("pc", Comp.Pc);
      begin
         if Pc_Check.Kind /= Success then
            return Pc_Check;
         end if;
      end;
      return Check_Omega (Comp.Omega);
   end Check_Component;

   function M_Of (Model : Family; W : Real) return Real;
   function M_Of (Model : Family; W : Real) return Real is
      V : constant Long_Float := Long_Float (W);
      M : Long_Float;
   begin
      case Model is
         when Van_Der_Waals =>
            M := 0.0;

         when Srk           =>
            M := (-0.176 * V + 1.574) * V + 0.480;

         when Pr | Pr78     =>
            if Model = Pr78 and then V > 0.491 then
               M :=
                 ((0.016_666 * V - 0.164_423) * V + 1.485_03) * V + 0.379_642;
            else
               M := (-0.269_92 * V + 1.542_26) * V + 0.374_64;
            end if;
      end case;
      return Real (M);
   end M_Of;

   function M_Factor (Model : Family; Omega : Real) return N.Scalar_Result is
      Check : constant Error := Check_Omega (Omega);
   begin
      if Check.Kind /= Success then
         return From_Error (Check);
      end if;
      return (Success, 0, 0, M_Of (Model, Omega));
   end M_Factor;

   type Root_Data is record
      S, St, M : Real;
   end record;
   function Root_Factor (Model : Family; Omega, Tr : Real) return Root_Data;
   function Root_Factor (Model : Family; Omega, Tr : Real) return Root_Data is
      M  : constant Real := M_Of (Model, Omega);
      St : constant Real := Ops.Sqrt (Tr);
   begin
      return (1.0 + M * (1.0 - St), St, M);
   end Root_Factor;

   function Alpha (Model : Family; Omega, Tr : Real) return N.Scalar_Result is
      Check : constant Error := Check_Omega (Omega);
   begin
      if Check.Kind /= Success then
         return From_Error (Check);
      end if;
      declare
         Tr_Check : constant Error := Check_Positive ("tr", Tr);
      begin
         if Tr_Check.Kind /= Success then
            return From_Error (Tr_Check);
         end if;
      end;
      declare
         R : constant Root_Data := Root_Factor (Model, Omega, Tr);
      begin
         if not (R.S > 0.0) then
            return From_Error (Invalid ("tr", Root_Reason));
         end if;
         return (Success, 0, 0, R.S * R.S);
      end;
   end Alpha;

   function Critical_A (Model : Family; Comp : N.Component) return Real;
   function Critical_A (Model : Family; Comp : N.Component) return Real is
      Rtc : constant Real := N.Gas_Constant * Comp.Tc;
   begin
      return Omega_A (Model) * Rtc * Rtc / Comp.Pc;
   end Critical_A;

   function Pure
     (Model : Family; Comp : N.Component; T : Real; Derivative : Boolean)
      return N.Scalar_Result;
   function Pure
     (Model : Family; Comp : N.Component; T : Real; Derivative : Boolean)
      return N.Scalar_Result
   is
      Check : constant Error := Check_Component (Comp);
   begin
      if Check.Kind /= Success then
         return From_Error (Check);
      end if;
      declare
         T_Check : constant Error := Check_Positive ("t", T);
      begin
         if T_Check.Kind /= Success then
            return From_Error (T_Check);
         end if;
      end;
      declare
         R : constant Root_Data :=
           Root_Factor (Model, Comp.Omega, T / Comp.Tc);
      begin
         if not (R.S > 0.0) then
            return From_Error (Invalid ("t", Root_Reason));
         end if;
         if Derivative then
            return
              Value
                (-(Critical_A (Model, Comp) * R.M * R.S) / (Comp.Tc * R.St));
         end if;
         return Value (Critical_A (Model, Comp) * (R.S * R.S));
      end;
   end Pure;

   function Pure_A
     (Model : Family; Comp : N.Component; T : Real) return N.Scalar_Result
   is (Pure (Model, Comp, T, False));

   function Pure_Da_Dt
     (Model : Family; Comp : N.Component; T : Real) return N.Scalar_Result
   is (Pure (Model, Comp, T, True));

   function Pure_B (Model : Family; Comp : N.Component) return N.Scalar_Result
   is
      Check : constant Error := Check_Component (Comp);
   begin
      if Check.Kind /= Success then
         return From_Error (Check);
      end if;
      return Value (Omega_B (Model) * N.Gas_Constant * Comp.Tc / Comp.Pc);
   end Pure_B;

   function Log_Term (State : N.Reduced; Model : Family; Z : Real) return Real
   is
      D  : constant Real := Delta_Diff (Model);
      Ds : constant Delta_Pair := Deltas (Model);
   begin
      if Model = Van_Der_Waals then
         return State.B / Z;
      end if;
      return Ops.Ln_1p (D * State.B / (Z + Ds.D2 * State.B)) / D;
   end Log_Term;

   function Ln_Z_Minus_B (State : N.Reduced; Z : Real) return Real is
      W : constant Real := (Z - 1.0) - State.B;
   begin
      return (if abs W < 0.5 then Ops.Ln_1p (W) else Ops.Ln (Z - State.B));
   end Ln_Z_Minus_B;
end Ricemath_Cubic_Eos.Eos;
