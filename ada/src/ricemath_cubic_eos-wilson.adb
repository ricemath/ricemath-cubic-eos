with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Rachford_Rice;

package body Ricemath_Cubic_Eos.Wilson
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: the unit uses float arithmetic and library math.
   subtype Result is N.Scalar_Result;
   Ok : constant Error := (Success, 0, 0, "");
   package E is new Eos (Real, N);
   package Ops is new Float_Ops (Real);
   package RR is new Rachford_Rice (Real, N);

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

   function Check_Temperature_Inputs
     (Comps : N.Component_Array;
      F     : N.Real_Array;
      P     : Real;
      Name  : String;
      Total : out Real) return Result;
   function Check_Temperature_Inputs
     (Comps : N.Component_Array;
      F     : N.Real_Array;
      P     : Real;
      Name  : String;
      Total : out Real) return Result is
   begin
      Total := 0.0;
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
      return E.Value (0.0);
   end Check_Temperature_Inputs;

   --  Pressure floor from the components with omega <= -1.
   function Pressure_Floor
     (Comps : N.Component_Array; F : N.Real_Array; Total : Real) return Real;
   function Pressure_Floor
     (Comps : N.Component_Array; F : N.Real_Array; Total : Real) return Real
   is
      Floor : Real := 0.0;
   begin
      for I in Comps'Range loop
         if Comps (I).Omega <= -1.0 then
            Floor := Floor + (F (F'First + I - 1) / Total) * Comps (I).Pc;
         end if;
      end loop;
      return Floor;
   end Pressure_Floor;

   --  Largest 1/Tc over the present components with omega > -1.
   function Largest_Inverse_Tc
     (Comps : N.Component_Array; F : N.Real_Array) return Real;
   function Largest_Inverse_Tc
     (Comps : N.Component_Array; F : N.Real_Array) return Real
   is
      Hi : Real := 0.0;
      U  : Real;
   begin
      for I in Comps'Range loop
         if F (F'First + I - 1) > 0.0 and then Comps (I).Omega > -1.0 then
            U := 1.0 / Comps (I).Tc;
            if U > Hi then
               Hi := U;
            end if;
         end if;
      end loop;
      return Hi;
   end Largest_Inverse_Tc;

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
      declare
         Checked : constant Result :=
           Check_Temperature_Inputs (Comps, F, P, Name, Total);
      begin
         if Checked.Kind /= Success then
            return Checked;
         end if;
      end;
      Floor := Pressure_Floor (Comps, F, Total);
      if not Dew and then P <= Floor then
         return Missing;
      end if;
      Oriented (0.0, R, D);
      if R <= 0.0 then
         return Missing;
      end if;
      Hi := Largest_Inverse_Tc (Comps, F);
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

   function Saturation_Pressure
     (Comps : N.Component_Array; F : N.Real_Array; T : Real; Dew : Boolean)
      return Result;
   function Saturation_Pressure
     (Comps : N.Component_Array; F : N.Real_Array; T : Real; Dew : Boolean)
      return Result
   is
      Total : Real;
      Sum   : Real := 0.0;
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
         Fr : constant Result :=
           E.Check_Fractions ((if Dew then "y" else "x"), F, Comps'Length);
         Ft : constant Error := E.Check_Positive ("t", T);
      begin
         if Fr.Kind /= Success then
            return Fr;
         elsif Ft.Kind /= Success then
            return E.From_Error (Ft);
         end if;
         Total := Fr.Value;
      end;
      for I in Comps'Range loop
         if F (F'First + I - 1) > 0.0 then
            declare
               P : constant Result := Wilson_Pressure (Comps (I), T);
               A : constant Real := F (F'First + I - 1) / Total;
            begin
               if P.Kind /= Success then
                  return P;
               end if;
               Sum := Sum + (if Dew then A / P.Value else A * P.Value);
            end;
         end if;
      end loop;
      return E.Value (if Dew then 1.0 / Sum else Sum);
   end Saturation_Pressure;

   function Wilson_Bubble_Pressure
     (Comps : N.Component_Array; X : N.Real_Array; T : Real) return Result
   is (Saturation_Pressure (Comps, X, T, False));

   function Wilson_Dew_Pressure
     (Comps : N.Component_Array; Y : N.Real_Array; T : Real) return Result
   is (Saturation_Pressure (Comps, Y, T, True));

   --  Shared checks of the flash pair: comps, z, t, p, then k length.
   function Flash_Inputs
     (Comps : N.Component_Array;
      Z     : N.Real_Array;
      T, P  : Real;
      K_Len : Natural) return Error;
   function Flash_Inputs
     (Comps : N.Component_Array;
      Z     : N.Real_Array;
      T, P  : Real;
      K_Len : Natural) return Error is
   begin
      if Comps'Length = 0 then
         return Invalid ("comps", "must not be empty");
      end if;
      declare
         Fr : constant Result := E.Check_Fractions ("z", Z, Comps'Length);
      begin
         if Fr.Kind /= Success then
            return Fr.Fault;
         end if;
      end;
      declare
         Ft : constant Error := E.Check_Positive ("t", T);
         Fp : constant Error := E.Check_Positive ("p", P);
      begin
         if Ft.Kind /= Success then
            return Ft;
         elsif Fp.Kind /= Success then
            return Fp;
         end if;
      end;
      if K_Len < Comps'Length then
         return Invalid ("k", "needs one entry per component");
      end if;
      return Ok;
   end Flash_Inputs;

   function Wilson_Vapor_Fraction
     (Comps : N.Component_Array;
      Z     : N.Real_Array;
      T, P  : Real;
      K     : in out N.Real_Array) return Result
   is
      Fault : constant Error := Flash_Inputs (Comps, Z, T, P, K'Length);
   begin
      if Fault.Kind /= Success then
         return E.From_Error (Fault);
      end if;
      for I in Comps'Range loop
         declare
            Item : constant Result := Wilson_K (Comps (I), T, P);
         begin
            if Item.Kind /= Success then
               return Item;
            end if;
            K (K'First + I - 1) := Item.Value;
         end;
      end loop;
      return RR.Rachford_Rice (Z, K (K'First .. K'First + Comps'Length - 1));
   end Wilson_Vapor_Fraction;

   function Wilson_Flash
     (Comps   : N.Component_Array;
      Z       : N.Real_Array;
      T, P    : Real;
      K, X, Y : in out N.Real_Array) return Result
   is
      Fault : constant Error := Flash_Inputs (Comps, Z, T, P, K'Length);
   begin
      if Fault.Kind /= Success then
         return E.From_Error (Fault);
      elsif X'Length < Comps'Length then
         return E.From_Error (Invalid ("x", "needs one entry per component"));
      elsif Y'Length < Comps'Length then
         return E.From_Error (Invalid ("y", "needs one entry per component"));
      end if;
      declare
         V : constant Result := Wilson_Vapor_Fraction (Comps, Z, T, P, K);
         F : Error := Ok;
      begin
         if V.Kind /= Success then
            return V;
         end if;
         F :=
           RR.Phase_Compositions
             (Z, K (K'First .. K'First + Comps'Length - 1), V.Value, X, Y);
         return (if F.Kind /= Success then E.From_Error (F) else V);
      end;
   end Wilson_Flash;
end Ricemath_Cubic_Eos.Wilson;
