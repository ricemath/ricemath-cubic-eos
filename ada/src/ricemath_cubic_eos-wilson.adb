with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Eos;

package body Ricemath_Cubic_Eos.Wilson
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: the unit uses float arithmetic and library math.
   subtype Result is N.Scalar_Result;
   package E is new Eos (Real, N);
   package Ops is new Float_Ops (Real);

   --  5.373 (1 + omega) in Long_Float, rounded once to Real.
   function Factor (Omega : Real) return Real
   is (Ops.From_F64 (5.373 * (1.0 + Ops.To_F64 (Omega))));

   --  e = (5.373 (1 + omega)) (1 - tc / t), left to right.
   function Exponent (Comp : N.Component; T : Real) return Real
   is (Factor (Comp.Omega) * (1.0 - Comp.Tc / T));

   function Checked (Comp : N.Component; T : Real) return Error;
   function Checked (Comp : N.Component; T : Real) return Error is
      Fault : constant Error := E.Check_Component (Comp);
   begin
      return
        (if Fault.Kind /= Success then Fault else E.Check_Positive ("t", T));
   end Checked;

   function Wilson_K (Comp : N.Component; T, P : Real) return Result is
      Fault : constant Error := Checked (Comp, T);
      Last  : constant Error := E.Check_Positive ("p", P);
   begin
      if Fault.Kind /= Success then
         return E.From_Error (Fault);
      elsif Last.Kind /= Success then
         return E.From_Error (Last);
      end if;
      return E.Value ((Comp.Pc / P) * Ops.Exp (Exponent (Comp, T)));
   end Wilson_K;

   function Wilson_Ln_K (Comp : N.Component; T, P : Real) return Result is
      Fault : constant Error := Checked (Comp, T);
      Last  : constant Error := E.Check_Positive ("p", P);
   begin
      if Fault.Kind /= Success then
         return E.From_Error (Fault);
      elsif Last.Kind /= Success then
         return E.From_Error (Last);
      end if;
      return E.Value (Ops.Ln (Comp.Pc / P) + Exponent (Comp, T));
   end Wilson_Ln_K;

   function Wilson_Pressure (Comp : N.Component; T : Real) return Result is
      Fault : constant Error := Checked (Comp, T);
   begin
      if Fault.Kind /= Success then
         return E.From_Error (Fault);
      end if;
      return E.Value (Comp.Pc * Ops.Exp (Exponent (Comp, T)));
   end Wilson_Pressure;

   --  Log-sum-exp and its derivative in inverse temperature U.
   procedure Residual
     (Comps : N.Component_Array;
      F     : N.Real_Array;
      Total : Real;
      P, U  : Real;
      Dew   : Boolean;
      Value : out Real;
      Slope : out Real);
   procedure Residual
     (Comps : N.Component_Array;
      F     : N.Real_Array;
      Total : Real;
      P, U  : Real;
      Dew   : Boolean;
      Value : out Real;
      Slope : out Real)
   is
      Sign     : constant Real := (if Dew then -1.0 else 1.0);
      Peak     : Real := -Real'Last;
      Sum      : Real := 0.0;
      Der      : Real := 0.0;
      procedure Term (I : Positive; Z, D : out Real);
      procedure Term (I : Positive; Z, D : out Real) is
         C : constant N.Component := Comps (I);
         B : constant Real := Factor (C.Omega);
      begin
         Z :=
           Ops.Ln (F (F'First + I - 1) / Total)
           + Sign * (Ops.Ln (C.Pc) - Ops.Ln (P) + B * (1.0 - C.Tc * U));
         D := -Sign * B * C.Tc;
      end Term;
      Z, D, Wt : Real;
   begin
      for I in Comps'Range loop
         if F (F'First + I - 1) > 0.0 then
            Term (I, Z, D);
            if Z > Peak then
               Peak := Z;
            end if;
         end if;
      end loop;
      for I in Comps'Range loop
         if F (F'First + I - 1) > 0.0 then
            Term (I, Z, D);
            Wt := Ops.Exp (Z - Peak);
            Sum := Sum + Wt;
            Der := Der + Wt * D;
         end if;
      end loop;
      Value := Peak + Ops.Ln (Sum);
      Slope := Der / Sum;
   end Residual;

   function Saturation_Temperature
     (Comps : N.Component_Array; F : N.Real_Array; P : Real; Dew : Boolean)
      return Result;
   function Saturation_Temperature
     (Comps : N.Component_Array; F : N.Real_Array; P : Real; Dew : Boolean)
      return Result
   is
      Name                 : constant String := (if Dew then "y" else "x");
      Missing              : constant Result :=
        E.From_Error
          (Failure
             (No_Value, "no finite positive Wilson saturation temperature"));
      Floor                : Real := 0.0;
      Hi                   : Real := 0.0;
      Lo                   : Real := 0.0;
      U, Next, R, D, Total : Real;
      Bracketed            : Boolean := False;
      procedure Oriented (V : Real; Val, Slope : out Real);
      procedure Oriented (V : Real; Val, Slope : out Real) is
      begin
         Residual (Comps, F, Total, P, V, Dew, Val, Slope);
         if Dew then
            Val := -Val;
            Slope := -Slope;
         end if;
      end Oriented;
   begin
      for C of Comps loop
         declare
            Fault : constant Error := E.Check_Component (C);
         begin
            if Fault.Kind /= Success then
               return E.From_Error (Fault);
            end if;
         end;
      end loop;
      declare
         Sum : constant Result := E.Check_Fractions (Name, F, Comps'Length);
      begin
         if Sum.Kind /= Success then
            return Sum;
         end if;
         Total := Sum.Value;
      end;
      declare
         Fault : constant Error := E.Check_Positive ("p", P);
      begin
         if Fault.Kind /= Success then
            return E.From_Error (Fault);
         end if;
      end;
      for I in Comps'Range loop
         if Comps (I).Omega <= -1.0 then
            Floor := Floor + (F (F'First + I - 1) / Total) * Comps (I).Pc;
         end if;
      end loop;
      if not Dew and then P <= Floor then
         return Missing;
      end if;
      Oriented (0.0, R, D);
      if R <= 0.0 then
         return Missing;
      end if;
      for I in Comps'Range loop
         if F (F'First + I - 1) > 0.0 and then Comps (I).Omega > -1.0 then
            U := 1.0 / Comps (I).Tc;
            if U > Hi then
               Hi := U;
            end if;
         end if;
      end loop;
      if Hi <= 0.0 then
         return Missing;
      end if;
      for Step in 1 .. 100 loop
         Oriented (Hi, R, D);
         if R <= 0.0 then
            Bracketed := True;
            exit;
         end if;
         Hi := Hi * 2.0;
         if not Ops.Is_Finite (Hi) then
            return Missing;
         end if;
      end loop;
      if not Bracketed then
         return Missing;
      end if;
      U := Hi * 0.5;
      for Step in 1 .. 100 loop
         Oriented (U, R, D);
         if R > 0.0 then
            Lo := U;
         else
            Hi := U;
         end if;
         Next := U - R / D;
         if abs R <= Ops.Epsilon or else (Hi - Lo) <= 4.0 * Ops.Epsilon * U
         then
            return E.Value (1.0 / U);
         end if;
         U :=
           (if Ops.Is_Finite (Next) and then Next > Lo and then Next < Hi
            then Next
            else Lo + (Hi - Lo) * 0.5);
      end loop;
      return
        E.From_Error
          (Failure
             (No_Convergence, "Wilson saturation temperature: 100 steps"));
   end Saturation_Temperature;

   function Wilson_Bubble_Temperature
     (Comps : N.Component_Array; X : N.Real_Array; P : Real) return Result
   is (Saturation_Temperature (Comps, X, P, False));

   function Wilson_Dew_Temperature
     (Comps : N.Component_Array; Y : N.Real_Array; P : Real) return Result
   is (Saturation_Temperature (Comps, Y, P, True));
end Ricemath_Cubic_Eos.Wilson;
