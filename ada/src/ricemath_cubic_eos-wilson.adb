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
        (if Fault.Kind /= Success
         then Fault
         else E.Check_Positive ("t", T));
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
end Ricemath_Cubic_Eos.Wilson;
