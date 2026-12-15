with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Float_Ops;

package body Ricemath_Cubic_Eos.Mixing
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: mixing formulas use float arithmetic.
   package E is new Eos (Real, N);
   package Ops is new Float_Ops (Real);
   use type N.Component_View, N.Real_View;
   function Model (Mix : N.Mixture) return Family
   is (Mix.Model);
   function Components (Mix : N.Mixture) return N.Component_View
   is (Mix.Components);
   function Count (Mix : N.Mixture) return Natural
   is (Mix.Components'Length);
   function Kij (Mix : N.Mixture; I, J : Natural) return Real is
   begin
      if Mix.Kij = null
        or else J >= Mix.Kij'Length
        or else I > (Mix.Kij'Length - 1 - J) / Count (Mix)
      then
         return 0.0;
      end if;
      return Mix.Kij (Mix.Kij'First + I * Count (Mix) + J);
   end Kij;
   function New_Mixture
     (Model : Family; Comps : N.Component_View; Kij : N.Real_View)
      return Mixture_Result
   is
      Bad : constant Error :=
        Invalid
          ("kij",
           "needs n * n finite entries < "
           & "1, symmetric, 0 on the diagonal (or none)");
      function Fail (Fault : Error) return Mixture_Result
      is (Invalid_Input, Fault.Name_Length, Fault.Reason_Length, Fault);
   begin
      if Comps = null or else Comps'Length = 0 then
         return Fail (Invalid ("comps", "needs at least one component"));
      end if;
      for C of Comps.all loop
         declare
            Check : constant N.Scalar_Result := E.Pure_B (Model, C);
         begin
            if Check.Kind = Invalid_Input then
               return Fail (Check.Fault);
            end if;
         end;
      end loop;
      if Kij /= null and then Kij'Length /= 0 then
         if Kij'Length /= Comps'Length * Comps'Length then
            return Fail (Bad);
         end if;
         for Index in Kij'Range loop
            declare
               Offset : constant Natural := Index - Kij'First;
               I      : constant Natural := Offset / Comps'Length;
               J      : constant Natural := Offset mod Comps'Length;
               V      : constant Real := Kij (Index);
            begin
               if not Ops.Is_Finite (V) then
                  return Fail (Invalid ("kij", "must be finite"));
               elsif V >= 1.0
                 or else V /= Kij (Kij'First + J * Comps'Length + I)
                 or else (I = J and then V /= 0.0)
               then
                  return Fail (Bad);
               end if;
            end;
         end loop;
      end if;
      return (Success, 0, 0, (Model, Comps, Kij));
   end New_Mixture;
   function Reduced (Params : N.Mix_Params; T, P : Real) return N.Reduced is
      Rt : constant Real := N.Gas_Constant * T;
   begin
      return (Params.A * P / (Rt * Rt), Params.B * P / Rt);
   end Reduced;
   function Fail (Fault : Error) return N.Scalar_Result;
   function Fail (Fault : Error) return N.Scalar_Result is
   begin
      case Fault.Kind is
         when Invalid_Input  =>
            return
              (Invalid_Input, Fault.Name_Length, Fault.Reason_Length, Fault);

         when No_Convergence =>
            return (No_Convergence, 0, Fault.Reason_Length, Fault);

         when others         =>
            return (No_Value, 0, Fault.Reason_Length, Fault);
      end case;
   end Fail;
   function Value (V : Real) return N.Scalar_Result;
   function Value (V : Real) return N.Scalar_Result is
   begin
      if Ops.Is_Finite (V) then
         return (Success, 0, 0, V);
      end if;
      return
        Fail
          (Failure (No_Value, "the result is not a finite value of the type"));
   end Value;
   function Prepare
     (Mix    : N.Mixture;
      X      : N.Real_Array;
      T      : Real;
      Work   : in out N.Real_Array;
      Second : Boolean) return N.Scalar_Result;
   function Prepare
     (Mix    : N.Mixture;
      X      : N.Real_Array;
      T      : Real;
      Work   : in out N.Real_Array;
      Second : Boolean) return N.Scalar_Result
   is
      Total : Real := 0.0;
      Nn    : constant Natural := Count (Mix);
      Bad   : constant Error :=
        Invalid
          ("x",
           "needs one finite entry >= 0 for each component and a sum > 0");
   begin
      if X'Length /= Nn then
         return Fail (Bad);
      end if;
      for Xi of X loop
         if not Ops.Is_Finite (Xi) or else Xi < 0.0 then
            return Fail (Bad);
         end if;
         Total := Total + Xi;
      end loop;
      if not Ops.Is_Finite (Total) or else Total <= 0.0 then
         return Fail (Bad);
      elsif not Ops.Is_Finite (T) or else T <= 0.0 then
         return Fail (Invalid ("t", "must be finite and greater than 0"));
      elsif Work'Length < Mix_Work * Nn then
         return Fail (Invalid ("work", "the slice is too short"));
      end if;
      for I in 0 .. Nn - 1 loop
         declare
            C    : constant N.Component :=
              Mix.Components (Mix.Components'First + I);
            Rtc  : constant Real := N.Gas_Constant * C.Tc;
            Root : constant Real :=
              Ops.Sqrt (E.Omega_A (Mix.Model) * Rtc * Rtc / C.Pc);
            M    : constant N.Scalar_Result := E.M_Factor (Mix.Model, C.Omega);
            St   : constant Real := Ops.Sqrt (T / C.Tc);
            S    : constant Real := 1.0 + M.Value * (1.0 - St);
            W    : constant Positive := Work'First + I;
         begin
            if S <= 0.0 then
               return
                 Fail
                   (Invalid
                      ("t",
                       "1 + m (1 - sqrt(T / Tc)) must be > 0 "
                       & "(far above the critical temperature)"));
            end if;
            Work (W) := Root * S;
            Work (W + Nn) := -(Root * M.Value) / (2.0 * C.Tc * St);
            if Second then
               Work (W + 2 * Nn) := (Root * M.Value) / (4.0 * T * C.Tc * St);
            end if;
         end;
      end loop;
      return (Success, 0, 0, Total);
   end Prepare;
   function Mixture_Params
     (Mix : N.Mixture; X : N.Real_Array; T : Real; Work : in out N.Real_Array)
      return Params_Result
   is
      Total    : constant N.Scalar_Result := Prepare (Mix, X, T, Work, False);
      Nn       : constant Natural := Count (Mix);
      A, B, Da : Real := 0.0;
   begin
      if Total.Kind /= Success then
         return
           (Invalid_Input,
            Total.Name_Length,
            Total.Reason_Length,
            Total.Fault);
      end if;
      for I in 0 .. Nn - 1 loop
         declare
            S  : Real := 0.0;
            W  : constant Positive := Work'First + I;
            Xs : constant Real := X (X'First + I) / Total.Value;
            C  : constant N.Component :=
              Mix.Components (Mix.Components'First + I);
         begin
            for J in 0 .. Nn - 1 loop
               S :=
                 S
                 + X (X'First + J)
                   / Total.Value
                   * (1.0 - Kij (Mix, I, J))
                   * Work (Work'First + J);
            end loop;
            Work (W + 2 * Nn) := Work (W) * S;
            A := A + Xs * Work (W + 2 * Nn);
            B :=
              B + Xs * (E.Omega_B (Mix.Model) * N.Gas_Constant * C.Tc / C.Pc);
            Da := Da + Xs * Work (W + Nn) * S;
         end;
      end loop;
      if not Ops.Is_Finite (A)
        or else not Ops.Is_Finite (B)
        or else not Ops.Is_Finite (2.0 * Da)
      then
         declare
            Fault : constant Error :=
              Failure
                (No_Value, "the result is not a finite value of the type");
         begin
            return (No_Value, 0, Fault.Reason_Length, Fault);
         end;
      end if;
      return (Success, 0, 0, (A, B, 2.0 * Da));
   end Mixture_Params;
   function Mixture_D2a_Dt2
     (Mix : N.Mixture; X : N.Real_Array; T : Real; Work : in out N.Real_Array)
      return N.Scalar_Result
   is
      Total  : constant N.Scalar_Result := Prepare (Mix, X, T, Work, True);
      Nn     : constant Natural := Count (Mix);
      Result : Real := 0.0;
   begin
      if Total.Kind /= Success then
         return Total;
      end if;
      for I in 0 .. Nn - 1 loop
         declare
            Row : Real := 0.0;
            Wi  : constant Positive := Work'First + I;
         begin
            for J in 0 .. Nn - 1 loop
               declare
                  Wj   : constant Positive := Work'First + J;
                  Term : constant Real :=
                    Work (Wi + 2 * Nn)
                    * Work (Wj)
                    + 2.0 * Work (Wi + Nn) * Work (Wj + Nn)
                    + Work (Wi) * Work (Wj + 2 * Nn);
               begin
                  Row :=
                    Row
                    + (X (X'First + J) / Total.Value)
                      * (1.0 - Kij (Mix, I, J))
                      * Term;
               end;
            end loop;
            Result := Result + (X (X'First + I) / Total.Value) * Row;
         end;
      end loop;
      return Value (Result);
   end Mixture_D2a_Dt2;
end Ricemath_Cubic_Eos.Mixing;
