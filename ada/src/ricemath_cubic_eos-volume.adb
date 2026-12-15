with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Float_Ops;

package body Ricemath_Cubic_Eos.Volume
  with SPARK_Mode => Off
is
   package E is new Eos (Real, N);
   package M is new Mixing (Real, N);
   package Ops is new Float_Ops (Real);
   function Pressure
     (Mix  : N.Mixture;
      X    : N.Real_Array;
      T, V : Real;
      Work : in out N.Real_Array) return N.Scalar_Result
   is
      Sum    : constant N.Scalar_Result :=
        E.Check_Fractions ("x", X, M.Count (Mix));
      Params : N.Mix_Params;
      D      : constant E.Delta_Pair := E.Deltas (Mix.Model);
   begin
      if Sum.Kind /= Success then
         return Sum;
      elsif not Ops.Is_Finite (T) or else T <= 0.0 then
         return
           E.From_Error (Invalid ("t", "must be finite and greater than 0"));
      elsif not Ops.Is_Finite (V) or else V <= 0.0 then
         return
           E.From_Error (Invalid ("v", "must be finite and greater than 0"));
      elsif Work'Length < Mix_Work * M.Count (Mix) then
         return E.From_Error (Invalid ("work", "the slice is too short"));
      end if;
      declare
         F : constant Error := M.Mixture_Params (Mix, X, T, Work, Params);
      begin
         if F.Kind /= Success then
            return E.From_Error (F);
         end if;
      end;
      if V <= Params.B then
         return E.From_Error (Invalid ("v", "must be greater than b"));
      end if;
      return
        E.Value
          ((N.Gas_Constant * T)
           / (V - Params.B)
           - Params.A / ((V + D.D1 * Params.B) * (V + D.D2 * Params.B)));
   end Pressure;
   function Translated_Volume
     (X, C : N.Real_Array; V : Real) return N.Scalar_Result
   is
      Sum : constant N.Scalar_Result := E.Check_Fractions ("x", X, X'Length);
      Acc : Real := 0.0;
   begin
      if Sum.Kind /= Success then
         return Sum;
      elsif C'Length /= X'Length then
         return
           E.From_Error
             (Invalid
                ("c", "needs one finite volume shift for each component"));
      end if;
      for Shift of C loop
         if not Ops.Is_Finite (Shift) then
            return E.From_Error (Invalid ("c", "must be finite"));
         end if;
      end loop;
      if not Ops.Is_Finite (V) then
         return E.From_Error (Invalid ("v", "must be finite"));
      end if;
      for I in 0 .. X'Length - 1 loop
         Acc := Acc + (X (X'First + I) / Sum.Value) * C (C'First + I);
      end loop;
      return E.Value (V - Acc);
   end Translated_Volume;
   function Ln_Phi_Shift (C, T, P : Real) return N.Scalar_Result is
   begin
      if not Ops.Is_Finite (C) then
         return E.From_Error (Invalid ("c", "must be finite"));
      elsif not Ops.Is_Finite (T) or else T <= 0.0 then
         return
           E.From_Error (Invalid ("t", "must be finite and greater than 0"));
      elsif not Ops.Is_Finite (P) or else P <= 0.0 then
         return
           E.From_Error (Invalid ("p", "must be finite and greater than 0"));
      end if;
      return E.Value (-(C * P) / (N.Gas_Constant * T));
   end Ln_Phi_Shift;
end Ricemath_Cubic_Eos.Volume;
