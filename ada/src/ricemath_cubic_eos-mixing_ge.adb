with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Roots;

package body Ricemath_Cubic_Eos.Mixing_Ge is
   package E is new Eos (Real, N);
   package Ops is new Float_Ops (Real);
   package M is new Mixing (Real, N);
   package Rt is new Roots (Real, N);
   Done : constant Error := (Success, 0, 0, "");
   function Check_Matrix
     (Values : N.Real_Array; Count : Positive; Name : String) return Error;
   function Check_Matrix
     (Values : N.Real_Array; Count : Positive; Name : String) return Error is
   begin
      if Values'Length /= 0
        and then (Values'Length / Count /= Count
                  or Values'Length mod Count /= 0)
      then
         return Invalid (Name, "needs 0 or n * n entries");
      end if;
      for I in Values'Range loop
         if not Ops.Is_Finite (Values (I)) then
            return Invalid (Name, "must be finite");
         elsif (I - Values'First) / Count = (I - Values'First) mod Count
           and then Values (I) /= 0.0
         then
            return Invalid (Name, "the diagonal must be 0");
         end if;
      end loop;
      return Done;
   end Check_Matrix;
   function Prepare
     (Model      : Family;
      Comps      : N.Component_Array;
      Ka, Kb, Kc : N.Real_Array;
      T          : Real;
      Ai, Bi     : out N.Real_Array) return Error;
   function Prepare
     (Model      : Family;
      Comps      : N.Component_Array;
      Ka, Kb, Kc : N.Real_Array;
      T          : Real;
      Ai, Bi     : out N.Real_Array) return Error
   is
      Count : constant Natural := Comps'Length;
   begin
      if Count = 0 then
         return Invalid ("comps", "needs at least one component");
      end if;
      for I in 1 .. Count loop
         declare
            A : constant N.Scalar_Result :=
              E.Pure_A (Model, Comps (Comps'First + I - 1), T);
            B : constant N.Scalar_Result :=
              E.Pure_B (Model, Comps (Comps'First + I - 1));
         begin
            if A.Kind /= Success then
               return A.Fault;
            elsif B.Kind /= Success then
               return B.Fault;
            end if;
            Ai (I) := A.Value;
            Bi (I) := B.Value;
         end;
      end loop;
      declare
         A : constant Error := Check_Matrix (Ka, Count, "kij_a");
         B : constant Error := Check_Matrix (Kb, Count, "kij_b");
         C : constant Error := Check_Matrix (Kc, Count, "kij_c");
      begin
         if A.Kind /= Success then
            return A;
         elsif B.Kind /= Success then
            return B;
         end if;
         return C;
      end;
   end Prepare;
   function Ge_Params
     (Method        : Method_Kind;
      Model         : Family;
      Comps         : N.Component_Array;
      Ka, Kb, Kc, X : N.Real_Array;
      T, Ge         : Real;
      Ln_Gamma      : N.Real_Array;
      Work          : in out N.Real_Array;
      Params        : out N.Mix_Params) return Error
   is
      Count      : constant Natural := Comps'Length;
      Ai, Bi     : N.Real_Array (1 .. Count);
      Sum        : constant N.Scalar_Result :=
        E.Check_Fractions ("x", X, Count);
      Deltas     : constant E.Delta_Pair := E.Deltas (Model);
      Diff       : constant Real := E.Delta_Diff (Model);
      L          : constant Real :=
        (if Diff = 0.0
         then 1.0
         else Ops.Ln_1p (Diff / (1.0 + Deltas.D2)) / Diff);
      Rtemp      : constant Real := N.Gas_Constant * T;
      A, B, D, Q : Real := 0.0;
      function Fraction (I : Positive) return Real
      is (X (X'First + I - 1) / Sum.Value);
      function Cross (I, J : Positive) return Real
      is ((1.0 - M.Kij_Value (Ka, Kb, Kc, Count, I - 1, J - 1, T))
          * (if Method = Vdw
             then Ops.Sqrt (Ai (I)) * Ops.Sqrt (Ai (J))
             else
               0.5 * ((Bi (I) - Ai (I) / Rtemp) + (Bi (J) - Ai (J) / Rtemp))));
      function Check_Inputs return Error;
      function Check_Inputs return Error is
      begin
         if Method /= Vdw then
            if not Ops.Is_Finite (Ge) then
               return Invalid ("ge", "must be finite");
            elsif Ln_Gamma'Length /= Count then
               return
                 Invalid ("ln_gamma", "needs one entry for each component");
            end if;
            for V of Ln_Gamma loop
               if not Ops.Is_Finite (V) then
                  return Invalid ("ln_gamma", "must be finite");
               end if;
            end loop;
         end if;
         if Work'Length / 4 < Count then
            return Invalid ("work", "the slice is too short");
         end if;
         return Done;
      end Check_Inputs;
      function Calculate return Error;
      function Calculate return Error is
      begin
         D := (if Method = Vdw then 0.0 else -Ge / L);
         for I in 1 .. Count loop
            B := B + Fraction (I) * Bi (I);
            D := D + Fraction (I) * Ai (I) / Bi (I);
            for J in 1 .. Count loop
               if Method /= Huron_Vidal then
                  declare
                     K : constant Real :=
                       M.Kij_Value (Ka, Kb, Kc, Count, I - 1, J - 1, T);
                  begin
                     if not Ops.Is_Finite (K) or else K >= 1.0 then
                        return
                          Invalid ("kij", "k_ij(t) must be finite and < 1");
                     end if;
                  end;
                  Q := Q + Fraction (I) * Fraction (J) * Cross (I, J);
               end if;
            end loop;
         end loop;
         if Method = Wong_Sandler then
            D := D / Rtemp;
            if not Ops.Is_Finite (D) or else D = 1.0 then
               return E.Nonfinite;
            end if;
            B := Q / (1.0 - D);
            A := D * B * Rtemp;
         else
            A := (if Method = Vdw then Q else B * D);
         end if;
         if not Ops.Is_Finite (A)
           or else not Ops.Is_Finite (B)
           or else A <= 0.0
           or else B <= 0.0
         then
            return E.Nonfinite;
         end if;
         return Done;
      end Calculate;
      function Partials return Error;
      function Partials return Error is
      begin
         for I in 1 .. Count loop
            declare
               Ab : Real := 0.0;
               Bb : Real := Bi (I);
            begin
               if Method = Vdw then
                  for J in 1 .. Count loop
                     Ab :=
                       Ab
                       + Fraction (J)
                         * (Cross (I, J) + Cross (I => J, J => I));
                  end loop;
               else
                  declare
                     Di : constant Real :=
                       Ai (I)
                       / Bi (I)
                       - Rtemp * Ln_Gamma (Ln_Gamma'First + I - 1) / L;
                     Qi : Real := -Q;
                  begin
                     if Method = Wong_Sandler then
                        for J in 1 .. Count loop
                           Qi :=
                             Qi
                             + Fraction (J)
                               * (Cross (I, J) + Cross (I => J, J => I));
                        end loop;
                        Bb := B + (Qi - B * (1.0 - Di / Rtemp)) / (1.0 - D);
                        Ab := Di * B + Rtemp * D * Bb;
                     else
                        Ab := Bi (I) * D + B * Di;
                     end if;
                  end;
               end if;
               if not Ops.Is_Finite (Ab) or else not Ops.Is_Finite (Bb) then
                  return E.Nonfinite;
               end if;
               Work (Work'First + I - 1) := Ab;
               Work (Work'First + Count + I - 1) := Bb;
            end;
         end loop;
         return Done;
      end Partials;
   begin
      Params := (0.0, 0.0, 0.0);
      if Sum.Kind /= Success then
         return Sum.Fault;
      end if;
      declare
         Fault : constant Error :=
           Prepare (Model, Comps, Ka, Kb, Kc, T, Ai, Bi);
      begin
         if Fault.Kind /= Success then
            return Fault;
         end if;
      end;
      declare
         Fault : constant Error := Check_Inputs;
      begin
         if Fault.Kind /= Success then
            return Fault;
         end if;
      end;
      declare
         Fault : constant Error := Calculate;
      begin
         if Fault.Kind /= Success then
            return Fault;
         end if;
      end;
      declare
         Fault : constant Error := Partials;
      begin
         if Fault.Kind /= Success then
            return Fault;
         end if;
      end;
      Params := (A, B, 0.0);
      return Done;
   end Ge_Params;
   function Ge_Ln_Phi
     (Method        : Method_Kind;
      Model         : Family;
      Comps         : N.Component_Array;
      Ka, Kb, Kc, X : N.Real_Array;
      T, P          : Real;
      Which         : Phase;
      Ge            : Real;
      Ln_Gamma      : N.Real_Array;
      Work, Output  : in out N.Real_Array;
      Z             : out Real) return Error
   is
      Params : N.Mix_Params;
      Fault  : constant Error :=
        Ge_Params
          (Method, Model, Comps, Ka, Kb, Kc, X, T, Ge, Ln_Gamma, Work, Params);
   begin
      Z := 0.0;
      if Fault.Kind /= Success then
         return Fault;
      end if;
      declare
         Check : constant Error := E.Check_Positive ("p", P);
         R     : constant N.Reduced := M.Reduced (Params, T, P);
      begin
         if Check.Kind /= Success then
            return Check;
         elsif Output'Length < Comps'Length then
            return Invalid ("out", "the slice is too short");
         end if;
         declare
            Root : constant N.Scalar_Result :=
              Rt.Z_Phase (Model, R.A, R.B, Which);
            Ds   : constant E.Delta_Pair := E.Deltas (Model);
         begin
            if Root.Kind /= Success then
               return Root.Fault;
            end if;
            for I in 0 .. Comps'Length - 1 loop
               declare
                  Br : constant Real :=
                    Work (Work'First + Comps'Length + I) / Params.B;
                  Qv : constant Real :=
                    R.B
                    / (Root.Value - R.B)
                    - R.A
                      * Root.Value
                      / ((Root.Value + Ds.D1 * R.B)
                         * (Root.Value + Ds.D2 * R.B));
                  V  : constant Real :=
                    Br
                    * Qv
                    - E.Ln_Z_Minus_B (R, Root.Value)
                    - R.A
                      / R.B
                      * (Work (Work'First + I) / Params.A - Br)
                      * E.Log_Term (R, Model, Root.Value);
               begin
                  if not Ops.Is_Finite (V) then
                     return E.Nonfinite;
                  end if;
                  Output (Output'First + I) := V;
               end;
            end loop;
            Z := Root.Value;
         end;
      end;
      return Done;
   end Ge_Ln_Phi;
end Ricemath_Cubic_Eos.Mixing_Ge;
