with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Mixing;

package body Ricemath_Cubic_Eos.Fugacity
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: the derivative form uses float arithmetic.
   package E is new Eos (Real, N);
   package M is new Mixing (Real, N);
   function Coefficient
     (Model              : Family;
      Comp               : N.Component;
      Params             : N.Mix_Params;
      Sxa, Q, Lzb, Ab, L : Real) return N.Scalar_Result;
   function Coefficient
     (Model              : Family;
      Comp               : N.Component;
      Params             : N.Mix_Params;
      Sxa, Q, Lzb, Ab, L : Real) return N.Scalar_Result
   is
      Pb : constant N.Scalar_Result := E.Pure_B (Model, Comp);
   begin
      if Pb.Kind /= Success then
         return Pb;
      end if;
      declare
         Bi : constant Real := Pb.Value / Params.B;
      begin
         return
           E.Value ((Bi * Q - Lzb) - Ab * ((2.0 * Sxa) / Params.A - Bi) * L);
      end;
   end Coefficient;
   function Ln_Phi
     (Mix          : N.Mixture;
      X            : N.Real_Array;
      T, P, Z      : Real;
      Work, Output : in out N.Real_Array) return Error
   is
      Count  : constant Natural := M.Count (Mix);
      Sum    : constant N.Scalar_Result := E.Check_Fractions ("x", X, Count);
      Params : N.Mix_Params;
   begin
      if Sum.Kind /= Success then
         return Sum.Fault;
      end if;
      declare
         Ct : constant Error := E.Check_Positive ("t", T);
         Cp : constant Error := E.Check_Positive ("p", P);
         Cz : constant Error := E.Check_Positive ("z", Z);
      begin
         if Ct.Kind /= Success then
            return Ct;
         elsif Cp.Kind /= Success then
            return Cp;
         elsif Cz.Kind /= Success then
            return Cz;
         end if;
      end;
      if Work'Length / Mix_Work < Count then
         return Invalid ("work", "the slice is too short");
      elsif Output'Length < Count then
         return Invalid ("out", "the slice is too short");
      end if;
      declare
         Fault : constant Error := M.Mixture_Params (Mix, X, T, Work, Params);
      begin
         if Fault.Kind /= Success then
            return Fault;
         end if;
      end;
      declare
         State : constant N.Reduced := M.Reduced (Params, T, P);
         Model : constant Family := M.Model (Mix);
         D     : constant E.Delta_Pair := E.Deltas (Model);
      begin
         if Z <= State.B then
            return Invalid ("z", "must be greater than B");
         end if;
         declare
            L   : constant Real := E.Log_Term (State, Model, Z);
            Lzb : constant Real := E.Ln_Z_Minus_B (State, Z);
            Q   : constant Real :=
              State.B
              / (Z - State.B)
              - (State.A * Z) / ((Z + D.D1 * State.B) * (Z + D.D2 * State.B));
            Ab  : constant Real := State.A / State.B;
         begin
            for I in 0 .. Count - 1 loop
               declare
                  V : constant N.Scalar_Result :=
                    Coefficient
                      (Model,
                       Mix.Components (Mix.Components'First + I),
                       Params,
                       Work (Work'First + 2 * Count + I),
                       Q,
                       Lzb,
                       Ab,
                       L);
               begin
                  if V.Kind /= Success then
                     return V.Fault;
                  end if;
                  Output (Output'First + I) := V.Value;
               end;
            end loop;
         end;
      end;
      return (Success, 0, 0, "");
   end Ln_Phi;
end Ricemath_Cubic_Eos.Fugacity;
