with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Roots;
with Ricemath_Cubic_Eos.Wilson;

package body Ricemath_Cubic_Eos.Fugacity
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: the derivative form uses float arithmetic.
   package E is new Eos (Real, N);
   package M is new Mixing (Real, N);
   package R is new Roots (Real, N);
   package W is new Wilson (Real, N);
   package Ops is new Float_Ops (Real);
   function Coefficient
     (Model              : Family;
      Comp               : N.Component;
      Params             : N.Mix_Params;
      Sxa, Q, Lzb, Ab, L : Real) return N.Scalar_Result;
   pragma No_Inline (Coefficient);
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
   --  ln phi at the stable root of the composition X.
   function Stable_Phi
     (Mix          : N.Mixture;
      X            : N.Real_Array;
      T, P         : Real;
      Work, Output : in out N.Real_Array) return Error;
   function Stable_Phi
     (Mix          : N.Mixture;
      X            : N.Real_Array;
      T, P         : Real;
      Work, Output : in out N.Real_Array) return Error
   is
      Params : N.Mix_Params;
      Fault  : constant Error := M.Mixture_Params (Mix, X, T, Work, Params);
   begin
      if Fault.Kind /= Success then
         return Fault;
      end if;
      declare
         State : constant N.Reduced := M.Reduced (Params, T, P);
         Zr    : constant N.Scalar_Result :=
           R.Z_Phase (M.Model (Mix), State.A, State.B, Stable);
      begin
         if Zr.Kind /= Success then
            return Zr.Fault;
         end if;
         return Ln_Phi (Mix, X, T, P, Zr.Value, Work, Output);
      end;
   end Stable_Phi;
   --  D (i) = ln(z_i / sum) + D (i) for z_i > 0, else 0.
   procedure Feed_Potential
     (Z : N.Real_Array; Sum : Real; D : in out N.Real_Array);
   procedure Feed_Potential
     (Z : N.Real_Array; Sum : Real; D : in out N.Real_Array) is
   begin
      for I in 0 .. Z'Length - 1 loop
         D (D'First + I) :=
           (if Z (Z'First + I) > 0.0
            then Ops.Ln (Z (Z'First + I) / Sum) + D (D'First + I)
            else 0.0);
      end loop;
   end Feed_Potential;
   function Check_Basic
     (Mix : N.Mixture; T, P : Real; Need : Natural; Work : N.Real_Array)
      return Error;
   function Check_Basic
     (Mix : N.Mixture; T, P : Real; Need : Natural; Work : N.Real_Array)
      return Error
   is
      Ct : constant Error := E.Check_Positive ("t", T);
      Cp : constant Error := E.Check_Positive ("p", P);
   begin
      if Ct.Kind /= Success then
         return Ct;
      elsif Cp.Kind /= Success then
         return Cp;
      elsif Work'Length / Need < M.Count (Mix) then
         return Invalid ("work", "the slice is too short");
      end if;
      return (Success, 0, 0, "");
   end Check_Basic;
   function Tangent_Plane_Distance
     (Mix  : N.Mixture;
      Z, W : N.Real_Array;
      T, P : Real;
      Work : in out N.Real_Array) return N.Scalar_Result
   is
      Count : constant Natural := M.Count (Mix);
      Sz    : constant N.Scalar_Result := E.Check_Fractions ("z", Z, Count);
   begin
      if Sz.Kind /= Success then
         return Sz;
      end if;
      declare
         Sw : constant N.Scalar_Result := E.Check_Fractions ("w", W, Count);
      begin
         if Sw.Kind /= Success then
            return Sw;
         end if;
         declare
            Basic : constant Error := Check_Basic (Mix, T, P, 5, Work);
            F     : constant Natural := Work'First;
         begin
            if Basic.Kind /= Success then
               return E.From_Error (Basic);
            end if;
            declare
               Scratch : N.Real_Array renames Work (F .. F + 3 * Count - 1);
               D       : N.Real_Array renames
                 Work (F + 3 * Count .. F + 4 * Count - 1);
               Phi     : N.Real_Array renames
                 Work (F + 4 * Count .. F + 5 * Count - 1);
               Fault   : Error := Stable_Phi (Mix, Z, T, P, Scratch, D);
               Dist    : Real := 0.0;
            begin
               if Fault.Kind /= Success then
                  return E.From_Error (Fault);
               end if;
               Feed_Potential (Z, Sz.Value, D);
               Fault := Stable_Phi (Mix, W, T, P, Scratch, Phi);
               if Fault.Kind /= Success then
                  return E.From_Error (Fault);
               end if;
               for I in 0 .. Count - 1 loop
                  if W (W'First + I) > 0.0 then
                     if Z (Z'First + I) <= 0.0 then
                        return
                          E.From_Error
                            (Failure (No_Value, "trial outside feed support"));
                     end if;
                     declare
                        Xi : constant Real := W (W'First + I) / Sw.Value;
                     begin
                        Dist :=
                          Dist
                          + Xi
                            * (Ops.Ln (Xi)
                               + Phi (Phi'First + I)
                               - D (D'First + I));
                     end;
                  end if;
               end loop;
               return E.Value (Dist);
            end;
         end;
      end;
   end Tangent_Plane_Distance;
   --  One trial from the amounts in Work (4n+1 .. 5n of the 6n block is
   --  handled by the caller); Trial is 5n: scratch 3n, amount n, phi n.
   function Stability_Trial
     (Mix   : N.Mixture;
      Z, D  : N.Real_Array;
      T, P  : Real;
      Trial : in out N.Real_Array;
      Tm    : out Real) return Error;
   function Stability_Trial
     (Mix   : N.Mixture;
      Z, D  : N.Real_Array;
      T, P  : Real;
      Trial : in out N.Real_Array;
      Tm    : out Real) return Error
   is
      Count   : constant Natural := M.Count (Mix);
      F       : constant Natural := Trial'First;
      Scratch : N.Real_Array renames Trial (F .. F + 3 * Count - 1);
      Amount  : N.Real_Array renames
        Trial (F + 3 * Count .. F + 4 * Count - 1);
      Phi     : N.Real_Array renames
        Trial (F + 4 * Count .. F + 5 * Count - 1);
      Tol     : constant Real :=
        (if Real'Machine_Mantissa = 53 then 1.0E-10 else 1.0E-5);
   begin
      Tm := 0.0;
      for Step in 1 .. 500 loop
         declare
            Fault     : constant Error :=
              Stable_Phi (Mix, Amount, T, P, Scratch, Phi);
            Delta_Max : Real := 0.0;
         begin
            if Fault.Kind /= Success then
               return Fault;
            end if;
            for I in 0 .. Count - 1 loop
               if Z (Z'First + I) > 0.0 then
                  declare
                     Wi     : Real renames Amount (Amount'First + I);
                     Next   : constant Real :=
                       D (D'First + I) - Phi (Phi'First + I);
                     Change : constant Real := abs (Next - Ops.Ln (Wi));
                  begin
                     if Change > Delta_Max then
                        Delta_Max := Change;
                     end if;
                     Wi := Ops.Exp (Next);
                     if not Ops.Is_Finite (Wi) then
                        return E.Nonfinite;
                     elsif Wi <= 0.0 then
                        return Failure (No_Value, "trial amount underflow");
                     end if;
                  end;
               end if;
            end loop;
            if Delta_Max <= Tol then
               declare
                  Again : constant Error :=
                    Stable_Phi (Mix, Amount, T, P, Scratch, Phi);
                  Sz    : Real := 0.0;
                  Triv  : Real := 0.0;
                  Sum   : Real := 1.0;
               begin
                  if Again.Kind /= Success then
                     return Again;
                  end if;
                  for V of Z loop
                     Sz := Sz + V;
                  end loop;
                  for I in 0 .. Count - 1 loop
                     if Z (Z'First + I) > 0.0 then
                        declare
                           Wi    : constant Real := Amount (Amount'First + I);
                           Ratio : constant Real :=
                             Ops.Ln (Wi / (Z (Z'First + I) / Sz));
                        begin
                           Triv := Triv + Ratio * Ratio;
                           Sum :=
                             Sum
                             + Wi
                               * (Ops.Ln (Wi)
                                  + Phi (Phi'First + I)
                                  - D (D'First + I)
                                  - 1.0);
                        end;
                     end if;
                  end loop;
                  if Triv < 1.0E-6 then
                     Tm := 0.0;
                  elsif Ops.Is_Finite (Sum) then
                     Tm := Sum;
                  else
                     return E.Nonfinite;
                  end if;
                  return (Success, 0, 0, "");
               end;
            end if;
         end;
         pragma Unreferenced (Step);
      end loop;
      return Failure (No_Convergence, "stability trial exceeded 500 steps");
   end Stability_Trial;
   function Stability_Test
     (Mix    : N.Mixture;
      Z      : N.Real_Array;
      T, P   : Real;
      Work   : in out N.Real_Array;
      Output : in out N.Real_Array) return N.Scalar_Result
   is
      Count : constant Natural := M.Count (Mix);
      Sz    : constant N.Scalar_Result := E.Check_Fractions ("z", Z, Count);
   begin
      if Sz.Kind /= Success then
         return Sz;
      end if;
      declare
         Basic : constant Error := Check_Basic (Mix, T, P, 6, Work);
         F     : constant Natural := Work'First;
      begin
         if Basic.Kind /= Success then
            return E.From_Error (Basic);
         elsif Output'Length < Count then
            return E.From_Error (Invalid ("out", "the slice is too short"));
         end if;
         declare
            D       : N.Real_Array renames Work (F .. F + Count - 1);
            Trial   : N.Real_Array renames
              Work (F + Count .. F + 6 * Count - 1);
            Scratch : N.Real_Array renames
              Work (F + Count .. F + 4 * Count - 1);
            Amount  : N.Real_Array renames
              Work (F + 4 * Count .. F + 5 * Count - 1);
            Fault   : constant Error := Stable_Phi (Mix, Z, T, P, Scratch, D);
            Best    : Real := Real'Last;
         begin
            if Fault.Kind /= Success then
               return E.From_Error (Fault);
            end if;
            Feed_Potential (Z, Sz.Value, D);
            for Vapor in reverse Boolean loop
               for I in 0 .. Count - 1 loop
                  declare
                     Kv : constant N.Scalar_Result :=
                       W.Wilson_K
                         (Mix.Components (Mix.Components'First + I), T, P);
                     Zi : constant Real := Z (Z'First + I) / Sz.Value;
                  begin
                     if Kv.Kind /= Success then
                        return Kv;
                     end if;
                     Amount (Amount'First + I) :=
                       (if Vapor then Zi * Kv.Value else Zi / Kv.Value);
                     if not Ops.Is_Finite (Amount (Amount'First + I)) then
                        return E.From_Error (E.Nonfinite);
                     end if;
                  end;
               end loop;
               declare
                  Tm    : Real;
                  Again : constant Error :=
                    Stability_Trial (Mix, Z, D, T, P, Trial, Tm);
               begin
                  if Again.Kind /= Success then
                     return E.From_Error (Again);
                  end if;
                  if Tm < Best then
                     Best := Tm;
                     declare
                        Sum : Real := 0.0;
                     begin
                        for V of Amount loop
                           Sum := Sum + V;
                        end loop;
                        for I in 0 .. Count - 1 loop
                           Output (Output'First + I) :=
                             (if Tm = 0.0
                              then Z (Z'First + I) / Sz.Value
                              else Amount (Amount'First + I) / Sum);
                        end loop;
                     end;
                  end if;
               end;
            end loop;
            return E.Value (Best);
         end;
      end;
   end Stability_Test;
   --  Smallest and largest root at A, B; Zl = Zv for a single root.
   function Liquid_Vapor
     (Model : Family; A, B : Real; Liquid, Vapor : out Real) return Error;
   function Liquid_Vapor
     (Model : Family; A, B : Real; Liquid, Vapor : out Real) return Error
   is
      Rs    : N.Roots;
      Fault : constant Error := R.Z_Roots (Model, A, B, Rs);
   begin
      Liquid := 0.0;
      Vapor := 0.0;
      if Fault.Kind /= Success then
         return Fault;
      elsif Rs.Count = 0 then
         return Failure (No_Value, "missing liquid root");
      end if;
      Liquid := Rs.Z (1);
      Vapor := Rs.Z (Rs.Count);
      return (Success, 0, 0, "");
   end Liquid_Vapor;
   function Check_Saturation_Inputs
     (Model : Family; Comp : N.Component; T : Real) return N.Scalar_Result;
   function Check_Saturation_Inputs
     (Model : Family; Comp : N.Component; T : Real) return N.Scalar_Result
   is
      Check : constant Error := E.Check_Component (Comp);
      Ct    : constant Error := E.Check_Positive ("t", T);
   begin
      if Check.Kind /= Success then
         return E.From_Error (Check);
      elsif Ct.Kind /= Success then
         return E.From_Error (Ct);
      elsif T >= Comp.Tc then
         return
           E.From_Error (Failure (No_Value, "saturation requires t < tc"));
      end if;
      declare
         Av : constant N.Scalar_Result := E.Pure_A (Model, Comp, T);
         Bv : constant N.Scalar_Result := E.Pure_B (Model, Comp);
         Wp : constant N.Scalar_Result := W.Wilson_Pressure (Comp, T);
      begin
         if Av.Kind /= Success then
            return Av;
         elsif Bv.Kind /= Success then
            return Bv;
         elsif Wp.Kind /= Success then
            return Wp;
         end if;
      end;
      return E.Value (0.0);
   end Check_Saturation_Inputs;

   function Bad_State (State : N.Reduced) return Boolean;
   function Bad_State (State : N.Reduced) return Boolean
   is (not Ops.Is_Finite (State.A)
       or else not Ops.Is_Finite (State.B)
       or else State.B <= 0.0);

   function Saturation_Pressure
     (Model : Family; Comp : N.Component; T : Real) return N.Scalar_Result
   is
      Inputs : constant N.Scalar_Result :=
        Check_Saturation_Inputs (Model, Comp, T);
   begin
      if Inputs.Kind /= Success then
         return Inputs;
      end if;
      declare
         Av : constant N.Scalar_Result := E.Pure_A (Model, Comp, T);
         Bv : constant N.Scalar_Result := E.Pure_B (Model, Comp);
         Wp : constant N.Scalar_Result := W.Wilson_Pressure (Comp, T);
      begin
         declare
            A_Pure : constant Real := Av.Value;
            B_Pure : constant Real := Bv.Value;
            Rt     : constant Real := N.Gas_Constant * T;
            Ob     : constant Real := E.Omega_B (Model);
            D      : constant E.Delta_Pair := E.Deltas (Model);
            Xc     : constant Real :=
              (1.0 - (D.D1 + D.D2 - 1.0) * Ob) / (3.0 * Ob);
            Hi     : Real := Ops.Ln (Comp.Pc);
            Lo     : Real := Hi - Ops.Ln (Real'Last) * 0.5;
            Lp     : Real := Ops.Ln (Wp.Value);
         begin
            if not Ops.Is_Finite (Lp) or else Lp <= Lo or else Lp >= Hi then
               Lp := (Lo + Hi) * 0.5;
            end if;
            for Step in 1 .. 100 loop
               declare
                  Pr     : constant Real := Ops.Exp (Lp);
                  State  : constant N.Reduced :=
                    (A => A_Pure * Pr / (Rt * Rt), B => B_Pure * Pr / Rt);
                  Zl, Zv : Real;
                  Rs     : N.Roots;
               begin
                  if Bad_State (State) then
                     return
                       E.From_Error
                         (Failure
                            (No_Value,
                             "saturation parameters not representable"));
                  end if;
                  declare
                     Fault : constant Error :=
                       R.Z_Roots (Model, State.A, State.B, Rs);
                  begin
                     if Fault.Kind /= Success then
                        return E.From_Error (Fault);
                     elsif Rs.Count = 0 then
                        return
                          E.From_Error
                            (Failure (No_Value, "missing liquid root"));
                     end if;
                  end;
                  Zl := Rs.Z (1);
                  Zv := Rs.Z (Rs.Count);
                  if Rs.Count > 1 and then Zv > Zl then
                     declare
                        function Phi (Zz : Real) return Real
                        is ((Zz - 1.0)
                            - E.Ln_Z_Minus_B (State, Zz)
                            - (State.A / State.B)
                              * E.Log_Term (State, Model, Zz));
                        G    : constant Real := Phi (Zl) - Phi (Zv);
                        Stp  : constant Real := G / (Zl - Zv);
                        Next : constant Real := Lp - Stp;
                     begin
                        if not Ops.Is_Finite (G) then
                           return E.From_Error (E.Nonfinite);
                        elsif abs Stp <= 4.0 * Ops.Epsilon or else Next = Lp
                        then
                           return E.Value (Pr);
                        end if;
                        if G > 0.0 then
                           Lo := Lp;
                        else
                           Hi := Lp;
                        end if;
                        declare
                           Guarded : constant Real :=
                             (if Next > Lo and then Next < Hi
                              then Next
                              else (Lo + Hi) * 0.5);
                        begin
                           if Guarded = Lp then
                              return E.Value (Pr);
                           end if;
                           Lp := Guarded;
                        end;
                     end;
                  else
                     if Zl / State.B > Xc then
                        Lo := Lp;
                     else
                        Hi := Lp;
                     end if;
                     Lp := (Lo + Hi) * 0.5;
                  end if;
               end;
               pragma Unreferenced (Step);
            end loop;
         end;
      end;
      return
        E.From_Error
          (Failure (No_Convergence, "saturation pressure exceeded 100 steps"));
   end Saturation_Pressure;
   function Saturation_Z
     (Model : Family; Comp : N.Component; T : Real; Liquid, Vapor : out Real)
      return Error
   is
      Ps : constant N.Scalar_Result := Saturation_Pressure (Model, Comp, T);
   begin
      Liquid := 0.0;
      Vapor := 0.0;
      if Ps.Kind /= Success then
         return Ps.Fault;
      end if;
      declare
         Av : constant N.Scalar_Result := E.Pure_A (Model, Comp, T);
         Bv : constant N.Scalar_Result := E.Pure_B (Model, Comp);
         Rt : constant Real := N.Gas_Constant * T;
      begin
         if Av.Kind /= Success then
            return Av.Fault;
         elsif Bv.Kind /= Success then
            return Bv.Fault;
         end if;
         return
           Liquid_Vapor
             (Model,
              Av.Value * Ps.Value / (Rt * Rt),
              Bv.Value * Ps.Value / Rt,
              Liquid,
              Vapor);
      end;
   end Saturation_Z;
   function Saturation_Temperature
     (Model : Family; Comp : N.Component; P : Real) return N.Scalar_Result
   is
      Check : constant Error := E.Check_Component (Comp);
      Cp    : constant Error := E.Check_Positive ("p", P);
   begin
      if Check.Kind /= Success then
         return E.From_Error (Check);
      elsif Cp.Kind /= Success then
         return E.From_Error (Cp);
      elsif P >= Comp.Pc then
         return
           E.From_Error (Failure (No_Value, "saturation requires p < pc"));
      end if;
      declare
         Target : constant Real := Ops.Ln (P);
         Lo     : Real := 0.0;
         Hi     : Real := Comp.Tc;
         T      : Real :=
           Comp.Tc
           / (1.0
              - (Target - Ops.Ln (Comp.Pc)) / (5.373 * (1.0 + Comp.Omega)));
         Bv     : constant N.Scalar_Result := E.Pure_B (Model, Comp);
      begin
         if Bv.Kind /= Success then
            return Bv;
         end if;
         if not (T > Lo and then T < Hi) then
            T := Hi * 0.5;
         end if;
         for Step in 1 .. 100 loop
            declare
               Ps : constant N.Scalar_Result :=
                 Saturation_Pressure (Model, Comp, T);
               Av : constant N.Scalar_Result := E.Pure_A (Model, Comp, T);
               Dv : constant N.Scalar_Result := E.Pure_Da_Dt (Model, Comp, T);
            begin
               if Ps.Kind /= Success then
                  return Ps;
               elsif Av.Kind /= Success then
                  return Av;
               elsif Dv.Kind /= Success then
                  return Dv;
               end if;
               declare
                  B      : constant Real := Bv.Value;
                  Rt     : constant Real := N.Gas_Constant * T;
                  State  : constant N.Reduced :=
                    (A => Av.Value * Ps.Value / (Rt * Rt),
                     B => B * Ps.Value / Rt);
                  Zl, Zv : Real;
                  Fault  : constant Error :=
                    Liquid_Vapor (Model, State.A, State.B, Zl, Zv);
               begin
                  if Fault.Kind /= Success then
                     return E.From_Error (Fault);
                  end if;
                  declare
                     Attraction : constant Real :=
                       (T * Dv.Value - Av.Value) / B;
                     Dh         : constant Real :=
                       Rt
                       * (Zv - Zl)
                       + Attraction
                         * (E.Log_Term (State, Model, Zv)
                            - E.Log_Term (State, Model, Zl));
                     Residual   : constant Real := Ops.Ln (Ps.Value) - Target;
                     Stp        : constant Real :=
                       Residual * Rt * T * (Zv - Zl) / Dh;
                     Next       : constant Real := T - Stp;
                  begin
                     if abs Stp <= 4.0 * Ops.Epsilon * T or else Next = T then
                        return E.Value (T);
                     end if;
                     if Residual > 0.0 then
                        Hi := T;
                     else
                        Lo := T;
                     end if;
                     T :=
                       (if Next > Lo and then Next < Hi
                        then Next
                        else (Lo + Hi) * 0.5);
                  end;
               end;
            end;
            pragma Unreferenced (Step);
         end loop;
      end;
      return
        E.From_Error
          (Failure
             (No_Convergence, "saturation temperature exceeded 100 steps"));
   end Saturation_Temperature;
   --  ln phi of the composition X at the given phase root.
   function Phase_Phi
     (Mix          : N.Mixture;
      X            : N.Real_Array;
      T, P         : Real;
      Choice       : Phase;
      Work, Output : in out N.Real_Array) return Error;
   function Phase_Phi
     (Mix          : N.Mixture;
      X            : N.Real_Array;
      T, P         : Real;
      Choice       : Phase;
      Work, Output : in out N.Real_Array) return Error
   is
      Params : N.Mix_Params;
      Fault  : constant Error := M.Mixture_Params (Mix, X, T, Work, Params);
   begin
      if Fault.Kind /= Success then
         return Fault;
      end if;
      declare
         State : constant N.Reduced := M.Reduced (Params, T, P);
         Zr    : constant N.Scalar_Result :=
           R.Z_Phase (M.Model (Mix), State.A, State.B, Choice);
      begin
         if Zr.Kind /= Success then
            return Zr.Fault;
         end if;
         return Ln_Phi (Mix, X, T, P, Zr.Value, Work, Output);
      end;
   end Phase_Phi;
   function Check_Mix_Inputs
     (Mix          : N.Mixture;
      T            : Real;
      Work, Output : N.Real_Array;
      Count        : Natural;
      Dew          : Boolean) return N.Scalar_Result;
   function Check_Mix_Inputs
     (Mix          : N.Mixture;
      T            : Real;
      Work, Output : N.Real_Array;
      Count        : Natural;
      Dew          : Boolean) return N.Scalar_Result
   is
      Ct : constant Error := E.Check_Positive ("t", T);
   begin
      if Ct.Kind /= Success then
         return E.From_Error (Ct);
      elsif Work'Length / Saturation_Work < Count then
         return E.From_Error (Invalid ("work", "the slice is too short"));
      elsif Output'Length < Count then
         return
           E.From_Error
             (Invalid ((if Dew then "x" else "y"), "the slice is too short"));
      elsif Mix.Components'Length = 1
        and then T >= Mix.Components (Mix.Components'First).Tc
      then
         return
           E.From_Error (Failure (No_Value, "saturation requires t < tc"));
      end if;
      return E.Value (0.0);
   end Check_Mix_Inputs;

   --  Part := normalized trial phase composition; Raw := its unnormalized sum.
   function Trial_Composition
     (Feed        : N.Real_Array;
      Total_Value : Real;
      Ks          : N.Real_Array;
      Dew         : Boolean;
      Part        : in out N.Real_Array;
      Raw         : out Real) return Error;
   function Trial_Composition
     (Feed        : N.Real_Array;
      Total_Value : Real;
      Ks          : N.Real_Array;
      Dew         : Boolean;
      Part        : in out N.Real_Array;
      Raw         : out Real) return Error
   is
      Count : constant Natural := Part'Length;
   begin
      Raw := 0.0;
      for I in 0 .. Count - 1 loop
         declare
            Wt : constant Real := Feed (Feed'First + I) / Total_Value;
            K  : constant Real := Ks (Ks'First + I);
         begin
            Part (Part'First + I) := (if Dew then Wt / K else Wt * K);
            Raw := Raw + Part (Part'First + I);
         end;
      end loop;
      for I in 0 .. Count - 1 loop
         Part (Part'First + I) := Part (Part'First + I) / Raw;
         if not Ops.Is_Finite (Part (Part'First + I)) then
            return E.Nonfinite;
         end if;
      end loop;
      return (Success, 0, 0, "");
   end Trial_Composition;

   --  The liquid and vapor log-fugacity coefficients of one trial pressure.
   function Phase_Pair
     (Mix        : N.Mixture;
      Feed, Part : N.Real_Array;
      T, P       : Real;
      Dew        : Boolean;
      Scratch    : in out N.Real_Array;
      Fl, Fv     : in out N.Real_Array) return Error;
   function Phase_Pair
     (Mix        : N.Mixture;
      Feed, Part : N.Real_Array;
      T, P       : Real;
      Dew        : Boolean;
      Scratch    : in out N.Real_Array;
      Fl, Fv     : in out N.Real_Array) return Error
   is
      Fault : Error := (Success, 0, 0, "");
   begin
      if Dew then
         Fault := Phase_Phi (Mix, Part, T, P, Liquid, Scratch, Fl);
         if Fault.Kind = Success then
            Fault := Phase_Phi (Mix, Feed, T, P, Vapor, Scratch, Fv);
         end if;
      else
         Fault := Phase_Phi (Mix, Feed, T, P, Liquid, Scratch, Fl);
         if Fault.Kind = Success then
            Fault := Phase_Phi (Mix, Part, T, P, Vapor, Scratch, Fv);
         end if;
      end if;
      return Fault;
   end Phase_Pair;

   --  Update the K values from the fugacity coefficients and gather the
   --  residual, the largest change, the sum and the trivial flag.
   function Update_K
     (Feed        : N.Real_Array;
      Total_Value : Real;
      Ks          : in out N.Real_Array;
      Fl, Fv      : N.Real_Array;
      Norm        : Real;
      Dew         : Boolean;
      Resid       : in out Real;
      Change      : in out Real;
      Sum         : in out Real;
      Trivial     : in out Boolean) return Error;
   function Update_K
     (Feed        : N.Real_Array;
      Total_Value : Real;
      Ks          : in out N.Real_Array;
      Fl, Fv      : N.Real_Array;
      Norm        : Real;
      Dew         : Boolean;
      Resid       : in out Real;
      Change      : in out Real;
      Sum         : in out Real;
      Trivial     : in out Boolean) return Error is
   begin
      for I in 0 .. Ks'Length - 1 loop
         declare
            K    : Real renames Ks (Ks'First + I);
            Lg   : constant Real := Fl (Fl'First + I) - Fv (Fv'First + I);
            Diff : Real;
            Wt   : constant Real := Feed (Feed'First + I) / Total_Value;
         begin
            if not Ops.Is_Finite (Lg) then
               return E.Nonfinite;
            end if;
            Diff := Lg - Ops.Ln (K);
            if abs (Diff + Norm) > Resid then
               Resid := abs (Diff + Norm);
            end if;
            if abs Diff > Change then
               Change := abs Diff;
            end if;
            Trivial := Trivial and then abs Lg < 1.0E-4;
            K := Ops.Exp (Lg);
            if not Ops.Is_Finite (K) then
               return E.Nonfinite;
            end if;
            Sum := Sum + (if Dew then Wt / K else Wt * K);
         end;
      end loop;
      return (Success, 0, 0, "");
   end Update_K;

   function Mix_Pressure
     (Mix          : N.Mixture;
      Feed         : N.Real_Array;
      T            : Real;
      Work, Output : in out N.Real_Array;
      Dew          : Boolean) return N.Scalar_Result;
   function Mix_Pressure
     (Mix          : N.Mixture;
      Feed         : N.Real_Array;
      T            : Real;
      Work, Output : in out N.Real_Array;
      Dew          : Boolean) return N.Scalar_Result
   is
      Count : constant Natural := M.Count (Mix);
      Total : constant N.Scalar_Result :=
        E.Check_Fractions ((if Dew then "y" else "x"), Feed, Count);
   begin
      if Total.Kind /= Success then
         return Total;
      end if;
      declare
         Check : constant N.Scalar_Result :=
           Check_Mix_Inputs (Mix, T, Work, Output, Count, Dew);
      begin
         if Check.Kind /= Success then
            return Check;
         end if;
      end;
      declare
         F       : constant Natural := Work'First;
         Scratch : N.Real_Array renames Work (F .. F + 3 * Count - 1);
         Ks      : N.Real_Array renames
           Work (F + 3 * Count .. F + 4 * Count - 1);
         Fl      : N.Real_Array renames
           Work (F + 4 * Count .. F + 5 * Count - 1);
         Fv      : N.Real_Array renames
           Work (F + 5 * Count .. F + 6 * Count - 1);
         Part    : N.Real_Array renames
           Output (Output'First .. Output'First + Count - 1);
         Comps   : N.Component_Array renames Mix.Components.all;
         Start   : constant N.Scalar_Result :=
           (if Dew
            then W.Wilson_Dew_Pressure (Comps, Feed, T)
            else W.Wilson_Bubble_Pressure (Comps, Feed, T));
         Tol     : constant Real := 64.0 * Ops.Epsilon;
         P       : Real;
      begin
         if Start.Kind /= Success then
            return Start;
         end if;
         P := Start.Value;
         for I in 0 .. Count - 1 loop
            declare
               Kv : constant N.Scalar_Result :=
                 W.Wilson_K (Comps (Comps'First + I), T, P);
            begin
               if Kv.Kind /= Success then
                  return Kv;
               end if;
               Ks (Ks'First + I) := Kv.Value;
            end;
         end loop;
         for Step in 1 .. 500 loop
            declare
               Raw     : Real := 0.0;
               Fault   : Error := (Success, 0, 0, "");
               Norm    : Real;
               Resid   : Real := 0.0;
               Sum     : Real := 0.0;
               Change  : Real := 0.0;
               Trivial : Boolean := True;
            begin
               Fault :=
                 Trial_Composition (Feed, Total.Value, Ks, Dew, Part, Raw);
               if Fault.Kind /= Success then
                  return E.From_Error (Fault);
               end if;
               Fault :=
                 Phase_Pair (Mix, Feed, Part, T, P, Dew, Scratch, Fl, Fv);
               if Fault.Kind /= Success then
                  return E.From_Error (Fault);
               end if;
               Norm := (if Dew then -Ops.Ln (Raw) else Ops.Ln (Raw));
               Fault :=
                 Update_K
                   (Feed,
                    Total.Value,
                    Ks,
                    Fl,
                    Fv,
                    Norm,
                    Dew,
                    Resid,
                    Change,
                    Sum,
                    Trivial);
               if Fault.Kind /= Success then
                  return E.From_Error (Fault);
               end if;
               if Count >= 2 and then Trivial then
                  return
                    E.From_Error
                      (Failure (No_Value, "trivial saturation solution"));
               end if;
               if abs (Sum - 1.0) <= Tol
                 and then Change <= Tol
                 and then Resid <= Tol
               then
                  return E.Value (P);
               end if;
               P := (if Dew then P / Sum else P * Sum);
               if not Ops.Is_Finite (P) then
                  return E.From_Error (E.Nonfinite);
               end if;
            end;
            pragma Unreferenced (Step);
         end loop;
      end;
      return
        E.From_Error
          (Failure
             (No_Convergence,
              "mixture saturation pressure exceeded 500 steps"));
   end Mix_Pressure;
   function Bubble_Pressure
     (Mix  : N.Mixture;
      X    : N.Real_Array;
      T    : Real;
      Work : in out N.Real_Array;
      Y    : in out N.Real_Array) return N.Scalar_Result
   is (Mix_Pressure (Mix, X, T, Work, Y, False));
   function Dew_Pressure
     (Mix  : N.Mixture;
      Y    : N.Real_Array;
      T    : Real;
      Work : in out N.Real_Array;
      X    : in out N.Real_Array) return N.Scalar_Result
   is (Mix_Pressure (Mix, Y, T, Work, X, True));
end Ricemath_Cubic_Eos.Fugacity;
