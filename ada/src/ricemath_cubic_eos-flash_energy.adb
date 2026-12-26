with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Flash;
with Ricemath_Cubic_Eos.Fugacity;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Residual;
with Ricemath_Cubic_Eos.Roots;

package body Ricemath_Cubic_Eos.Flash_Energy
  with SPARK_Mode => Off
is
   package E is new Eos (Real, N);
   package M is new Mixing (Real, N);
   package F is new Fugacity (Real, N);
   package Fl is new Flash (Real, N);
   package Rs is new Residual (Real, N);
   package Rt is new Roots (Real, N);
   package Ops is new Float_Ops (Real);

   use type N.Real_View;

   Done  : constant Error := (Success, 0, 0, "");
   Short : constant String := "the slice is too short";

   function Check_Finite (Name : String; V : Real) return Error;
   function Check_Finite (Name : String; V : Real) return Error is
   begin
      if Ops.Is_Finite (V) then
         return Done;
      end if;
      return Invalid (Name, "must be finite");
   end Check_Finite;

   function First (A, B : Error) return Error
   is (if A.Kind /= Success then A else B);

   function Check_Length (Name : String; Got, Need : Natural) return Error;
   function Check_Length (Name : String; Got, Need : Natural) return Error is
   begin
      if Got >= Need then
         return Done;
      end if;
      return Invalid (Name, Short);
   end Check_Length;

   function Check_Cp (Cp : Ideal_Cp) return Error;
   function Check_Cp (Cp : Ideal_Cp) return Error is
      Bad : constant Error :=
        Invalid ("coefficients", "need nonempty finite coefficients");
   begin
      if Cp.Coefficients = null or else Cp.Coefficients'Length = 0 then
         return Bad;
      end if;
      for A of Cp.Coefficients.all loop
         if not Ops.Is_Finite (A) then
            return Bad;
         end if;
      end loop;
      return
        First
          (E.Check_Positive ("t_ref", Cp.T_Ref),
           First
             (E.Check_Positive ("p_ref", Cp.P_Ref),
              First
                (Check_Finite ("h_ref", Cp.H_Ref),
                 Check_Finite ("s_ref", Cp.S_Ref))));
   end Check_Cp;

   --  Ideal-gas enthalpy or entropy of one component at T.
   function Caloric
     (Cp : Ideal_Cp; T : Real; Entropy : Boolean; Total : out Real)
      return Error;
   function Caloric
     (Cp : Ideal_Cp; T : Real; Entropy : Boolean; Total : out Real)
      return Error
   is
      H     : Real := Cp.H_Ref;
      S     : Real := Cp.S_Ref;
      Tp    : Real := 1.0;
      Rp    : Real := 1.0;
      Order : Real := 0.0;
   begin
      for A of Cp.Coefficients.all loop
         declare
            Nt   : constant Real := Tp * T;
            Nr   : constant Real := Rp * Cp.T_Ref;
            Term : Real;
         begin
            H := H + (A * (Nt - Nr)) / (Order + 1.0);
            if Order = 0.0 then
               Term := Ops.Ln (T) - Ops.Ln (Cp.T_Ref);
            else
               Term := (Tp - Rp) / Order;
            end if;
            S := S + A * Term;
            Tp := Nt;
            Rp := Nr;
            Order := Order + 1.0;
         end;
      end loop;
      Total := (if Entropy then S else H);
      if not Ops.Is_Finite (Total) then
         return E.Nonfinite;
      end if;
      return Done;
   end Caloric;

   function Run
     (Mix     : N.Mixture;
      Z       : N.Real_Array;
      Ideal   : Ideal_Cp_Array;
      Input   : Energy_Input;
      Entropy : Boolean;
      Work    : in out N.Real_Array;
      X, Y    : in out N.Real_Array;
      Result  : out Energy_Flash) return Error;
   function Run
     (Mix     : N.Mixture;
      Z       : N.Real_Array;
      Ideal   : Ideal_Cp_Array;
      Input   : Energy_Input;
      Entropy : Boolean;
      Work    : in out N.Real_Array;
      X, Y    : in out N.Real_Array;
      Result  : out Energy_Flash) return Error
   is
      Count : constant Natural := M.Count (Mix);
      Eps64 : constant Real := 64.0 * Ops.Epsilon;

      function Xs return N.Real_Array
      is (X (X'First .. X'First + Count - 1));
      function Ys return N.Real_Array
      is (Y (Y'First .. Y'First + Count - 1));

      --  Molar property of one phase of composition Q at root R.
      function Phase_Property
        (Q : N.Real_Array; T : Real; Root : Real; Total : out Real)
         return Error;
      function Phase_Property
        (Q : N.Real_Array; T : Real; Root : Real; Total : out Real)
         return Error
      is
         Res : constant N.Scalar_Result :=
           (if Entropy
            then Rs.Residual_Entropy (Mix, Q, T, Input.P, Root, Work)
            else Rs.Residual_Enthalpy (Mix, Q, T, Input.P, Root, Work));
         Sum : Real := 0.0;
      begin
         Total := 0.0;
         if Res.Kind /= Success then
            return Res.Fault;
         end if;
         Total := Res.Value;
         for V of Q loop
            Sum := Sum + V;
         end loop;
         for I in Q'Range loop
            if Q (I) > 0.0 then
               declare
                  Fraction : constant Real := Q (I) / Sum;
                  Cp       : constant Ideal_Cp :=
                    Ideal (Ideal'First + I - Q'First);
                  Term     : Real;
                  Fault    : constant Error := Caloric (Cp, T, Entropy, Term);
               begin
                  if Fault.Kind /= Success then
                     return Fault;
                  end if;
                  if Entropy then
                     Term :=
                       Term
                       - N.Gas_Constant
                         * (Ops.Ln (Fraction)
                            + Ops.Ln (Input.P)
                            - Ops.Ln (Cp.P_Ref));
                  end if;
                  Total := Total + Fraction * Term;
               end;
            end if;
         end loop;
         if not Ops.Is_Finite (Total) then
            return E.Nonfinite;
         end if;
         return Done;
      end Phase_Property;

      --  Property of the equilibrium state at T.
      function State
        (T : Real; Eq : out N.Flash; Total : out Real) return Error;
      function State
        (T : Real; Eq : out N.Flash; Total : out Real) return Error
      is
         Liquid, Vapor : Real;
      begin
         Total := 0.0;
         declare
            Fault : constant Error :=
              Fl.Pt_Flash (Mix, Z, T, Input.P, Work, X, Y, Eq);
         begin
            if Fault.Kind /= Success then
               return Fault;
            end if;
         end;
         declare
            Fault : constant Error :=
              Phase_Property (Xs, T, Eq.Z_Liquid, Liquid);
         begin
            if Fault.Kind /= Success then
               return Fault;
            end if;
         end;
         Total := Liquid;
         if Eq.Phase = Two_Phase then
            declare
               Fault : constant Error :=
                 Phase_Property (Ys, T, Eq.Z_Vapor, Vapor);
            begin
               if Fault.Kind /= Success then
                  return Fault;
               end if;
            end;
            Total := (1.0 - Eq.V) * Liquid + Eq.V * Vapor;
         end if;
         if not Ops.Is_Finite (Total) then
            return E.Nonfinite;
         end if;
         return Done;
      end State;

      --  A pure feed inside its saturation dome: the lever rule.
      function Dome (Found : out Boolean) return Error;
      function Dome (Found : out Boolean) return Error is
         Active : Natural := 0;
         Sum    : Real := 0.0;
      begin
         Found := False;
         for I in Z'Range loop
            if Z (I) > 0.0 then
               if Active > 0 then
                  return Done;
               end if;
               Active := I - Z'First + 1;
            end if;
         end loop;
         if Active = 0 or else Input.P >= M.Components (Mix) (Active).Pc then
            return Done;
         end if;
         declare
            Comp                          : constant N.Component :=
              M.Components (Mix) (Active);
            Sat                           : constant N.Scalar_Result :=
              F.Saturation_Temperature (Mix.Model, Comp, Input.P);
            T                             : Real;
            Params                        : N.Mix_Params;
            Red                           : N.Reduced;
            Zl, Zv                        : N.Scalar_Result (Success, 0, 0) :=
              (Success, 0, 0, 0.0);
            Liq, Vap, Fraction, Tolerance : Real;
         begin
            if Sat.Kind /= Success then
               return Sat.Fault;
            end if;
            T := Sat.Value;
            if T < Input.T_Min or else T > Input.T_Max then
               return Done;
            end if;
            declare
               Fault : constant Error :=
                 M.Mixture_Params (Mix, Z, T, Work, Params);
            begin
               if Fault.Kind /= Success then
                  return Fault;
               end if;
            end;
            Red := M.Reduced (Params, T, Input.P);
            declare
               L : constant N.Scalar_Result :=
                 Rt.Z_Phase (Mix.Model, Red.A, Red.B, Phase'(Liquid));
               V : constant N.Scalar_Result :=
                 Rt.Z_Phase (Mix.Model, Red.A, Red.B, Phase'(Vapor));
            begin
               if L.Kind /= Success then
                  return L.Fault;
               end if;
               if V.Kind /= Success then
                  return V.Fault;
               end if;
               Zl.Value := L.Value;
               Zv.Value := V.Value;
            end;
            for V of Z loop
               Sum := Sum + V;
            end loop;
            for I in 0 .. Count - 1 loop
               X (X'First + I) := Z (Z'First + I) / Sum;
               Y (Y'First + I) := X (X'First + I);
            end loop;
            declare
               Fault : constant Error := Phase_Property (Xs, T, Zl.Value, Liq);
            begin
               if Fault.Kind /= Success then
                  return Fault;
               end if;
               declare
                  Check : constant Error :=
                    Phase_Property (Ys, T, Zv.Value, Vap);
               begin
                  if Check.Kind /= Success then
                     return Check;
                  end if;
               end;
            end;
            Fraction := (Input.Target - Liq) / (Vap - Liq);
            Tolerance :=
              Eps64 * (abs Input.Target + abs Liq + abs Vap) / abs (Vap - Liq);
            if Fraction >= -Tolerance and then Fraction <= 1.0 + Tolerance then
               Found := True;
               Result :=
                 (T,
                  (Two_Phase,
                   Real'Min (1.0, Real'Max (0.0, Fraction)),
                   Zl.Value,
                   Zv.Value,
                   0));
            end if;
            return Done;
         end;
      end Dome;

      function Solve return Error;
      function Solve return Error is
         Found        : Boolean;
         Lo           : Real := Input.T_Min;
         Hi           : Real := Input.T_Max;
         Left, Right  : Real;
         Fl_Lo, Fl_Hi : N.Flash;
         Rlo, Rhi     : Real;
         Dome_Fault   : constant Error := Dome (Found);
      begin
         if Dome_Fault.Kind /= Success or else Found then
            return Dome_Fault;
         end if;
         declare
            Fault : constant Error := State (Lo, Fl_Lo, Left);
         begin
            if Fault.Kind /= Success then
               return Fault;
            end if;
         end;
         Rlo := Left - Input.Target;
         if Rlo = 0.0 then
            Result := (Lo, Fl_Lo);
            return Done;
         end if;
         declare
            Fault : constant Error := State (Hi, Fl_Hi, Right);
         begin
            if Fault.Kind /= Success then
               return Fault;
            end if;
         end;
         Rhi := Right - Input.Target;
         if Rhi = 0.0 then
            Result := (Hi, Fl_Hi);
            return Done;
         end if;
         if (Rlo > 0.0) = (Rhi > 0.0) then
            return
              Failure
                (No_Value,
                 "caloric target is not bracketed in the temperature range");
         end if;
         for Step in 1 .. 128 loop
            declare
               T         : constant Real := Lo + (Hi - Lo) * 0.5;
               Eq        : N.Flash;
               Total     : Real;
               Fault     : constant Error := State (T, Eq, Total);
               Residual  : Real;
               Reference : Real := N.Gas_Constant;
            begin
               if Fault.Kind /= Success then
                  return Fault;
               end if;
               Residual := Total - Input.Target;
               if not Entropy then
                  Reference := Reference * T;
               end if;
               if abs Residual <= Eps64 * (abs Input.Target + Reference) then
                  Result := (T, Eq);
                  return Done;
               end if;
               exit when T = Lo or else T = Hi;
               if (Residual > 0.0) = (Rlo > 0.0) then
                  Lo := T;
                  Rlo := Residual;
               else
                  Hi := T;
               end if;
            end;
         end loop;
         return
           Failure
             (No_Convergence,
              "caloric flash exceeded temperature resolution or 128 steps");
      end Solve;

      Sum : constant N.Scalar_Result := E.Check_Fractions ("z", Z, Count);
   begin
      Result := (0.0, (Single, 0.0, 0.0, 0.0, 0));
      if Sum.Kind /= Success then
         return Sum.Fault;
      end if;
      if Ideal'Length /= Count then
         return Invalid ("ideal", "need one caloric model per component");
      end if;
      for Cp of Ideal loop
         declare
            Fault : constant Error := Check_Cp (Cp);
         begin
            if Fault.Kind /= Success then
               return Fault;
            end if;
         end;
      end loop;
      declare
         Bad : constant Error :=
           First
             (E.Check_Positive ("p", Input.P),
              First
                (Check_Finite ("target", Input.Target),
                 First
                   (E.Check_Positive ("t_min", Input.T_Min),
                    First
                      (E.Check_Positive ("t_max", Input.T_Max),
                       First
                         ((if Input.T_Max <= Input.T_Min
                           then Invalid ("t_max", "must exceed t_min")
                           else Done),
                          First
                            (Check_Length
                               ("work", Work'Length, Flash_Work * Count),
                             First
                               (Check_Length ("x", X'Length, Count),
                                Check_Length ("y", Y'Length, Count))))))));
      begin
         if Bad.Kind /= Success then
            return Bad;
         end if;
      end;
      for Bound in 1 .. 2 loop
         declare
            Params : N.Mix_Params;
            Fault  : constant Error :=
              M.Mixture_Params
                (Mix,
                 Z,
                 (if Bound = 1 then Input.T_Min else Input.T_Max),
                 Work,
                 Params);
         begin
            if Fault.Kind /= Success then
               return Fault;
            end if;
         end;
      end loop;
      return Solve;
   end Run;

   function Ph_Flash
     (Mix    : N.Mixture;
      Z      : N.Real_Array;
      Ideal  : Ideal_Cp_Array;
      Input  : Energy_Input;
      Work   : in out N.Real_Array;
      X, Y   : in out N.Real_Array;
      Result : out Energy_Flash) return Error is
   begin
      return Run (Mix, Z, Ideal, Input, False, Work, X, Y, Result);
   end Ph_Flash;

   function Ps_Flash
     (Mix    : N.Mixture;
      Z      : N.Real_Array;
      Ideal  : Ideal_Cp_Array;
      Input  : Energy_Input;
      Work   : in out N.Real_Array;
      X, Y   : in out N.Real_Array;
      Result : out Energy_Flash) return Error is
   begin
      return Run (Mix, Z, Ideal, Input, True, Work, X, Y, Result);
   end Ps_Flash;
end Ricemath_Cubic_Eos.Flash_Energy;
