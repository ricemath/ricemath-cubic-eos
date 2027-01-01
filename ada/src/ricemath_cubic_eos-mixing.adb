with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Float_Ops;

package body Ricemath_Cubic_Eos.Mixing
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: mixing formulas use float arithmetic.
   subtype Result is N.Scalar_Result;
   subtype Vec is N.Real_Array;
   subtype Params_Type is N.Mix_Params;
   subtype Mix_Type is N.Mixture;
   package E is new Eos (Real, N);
   package Ops is new Float_Ops (Real);
   use type N.Component_View, N.Real_View;
   function Model (Mix : Mix_Type) return Family
   is (Mix.Model);
   function Components (Mix : Mix_Type) return N.Component_View
   is (Mix.Components);
   function Count (Mix : Mix_Type) return Natural
   is (Mix.Components'Length);
   function Kij (Mix : Mix_Type; I, J : Natural) return Real
   is (if Mix.Kij = null
         or else J >= Mix.Kij'Length
         or else I > (Mix.Kij'Length - 1 - J) / Count (Mix)
       then 0.0
       else Mix.Kij (Mix.Kij'First + I * Count (Mix) + J));
   function Kij_Value
     (Ka, Kb, Kc : N.Real_Array; Count : Natural; I, J : Natural; T : Real)
      return Real
   is
      Idx : constant Natural :=
        (if I < Count and J < Count then I * Count + J else 0);
      function At_Entry (S : N.Real_Array) return Real
      is (if I < Count and J < Count and S'Length = Count * Count
          then S (S'First + Idx)
          else 0.0);
      Cv  : constant Real := At_Entry (Kc);
   begin
      if I >= Count or J >= Count then
         return 0.0;
      end if;
      return
        At_Entry (Ka) + At_Entry (Kb) * T + (if Cv = 0.0 then 0.0 else Cv / T);
   end Kij_Value;
   function New_Mixture
     (Model : Family;
      Comps : N.Component_View;
      Kij   : N.Real_View;
      Mix   : out Mix_Type) return Error
   is
      Bad : constant Error :=
        Invalid
          ("kij",
           "needs n * n finite entries < "
           & "1, symmetric, 0 on the diagonal (or none)");
   begin
      if Comps = null or else Comps'Length = 0 then
         return Invalid ("comps", "needs at least one component");
      end if;
      for C of Comps.all loop
         declare
            Check : constant Result := E.Pure_B (Model, C);
         begin
            if Check.Kind = Invalid_Input then
               return Check.Fault;
            end if;
         end;
      end loop;
      if Kij /= null and then Kij'Length /= 0 then
         if Kij'Length / Comps'Length /= Comps'Length
           or else Kij'Length mod Comps'Length /= 0
         then
            return Bad;
         end if;
         for Index in Kij'Range loop
            declare
               Offset : constant Natural := Index - Kij'First;
               I      : constant Natural := Offset / Comps'Length;
               J      : constant Natural := Offset mod Comps'Length;
               V      : constant Real := Kij (Index);
            begin
               if not Ops.Is_Finite (V) then
                  return Invalid ("kij", "must be finite");
               elsif V >= 1.0
                 or else V /= Kij (Kij'First + J * Comps'Length + I)
                 or else (I = J and then V /= 0.0)
               then
                  return Bad;
               end if;
            end;
         end loop;
      end if;
      Mix := (Model, Comps, Kij);
      return (Success, 0, 0, "");
   end New_Mixture;
   function Reduced (Params : Params_Type; T, P : Real) return N.Reduced is
      Rt : constant Real := N.Gas_Constant * T;
   begin
      return (Params.A * P / (Rt * Rt), Params.B * P / Rt);
   end Reduced;
   function Prepare
     (M : Mix_Type; X : Vec; T : Real; Wk : in out Vec; D2 : Boolean)
      return Result;
   function Prepare
     (M : Mix_Type; X : Vec; T : Real; Wk : in out Vec; D2 : Boolean)
      return Result
   is
      Sum : constant Result := E.Check_Fractions ("x", X, Count (M));
      Nn  : constant Natural := Count (M);
   begin
      if Sum.Kind /= Success then
         return Sum;
      elsif not Ops.Is_Finite (T) or else T <= 0.0 then
         return
           E.From_Error (Invalid ("t", "must be finite and greater than 0"));
      elsif Wk'Length / Mix_Work < Nn then
         return E.From_Error (Invalid ("work", "the slice is too short"));
      end if;
      for I in 0 .. Nn - 1 loop
         declare
            C    : constant N.Component :=
              M.Components (M.Components'First + I);
            Rtc  : constant Real := N.Gas_Constant * C.Tc;
            Root : constant Real :=
              Ops.Sqrt (E.Omega_A (M.Model) * Rtc * Rtc / C.Pc);
            Mf   : constant Result := E.M_Factor (M.Model, C.Omega);
            St   : constant Real := Ops.Sqrt (T / C.Tc);
            S    : constant Real := 1.0 + Mf.Value * (1.0 - St);
            W    : constant Positive := Wk'First + I;
         begin
            if S <= 0.0 then
               return E.From_Error (Invalid ("t", E.Root_Reason));
            end if;
            Wk (W) := Root * S;
            Wk (W + Nn) := -(Root * Mf.Value) / (2.0 * C.Tc * St);
            if D2 then
               Wk (W + 2 * Nn) := (Root * Mf.Value) / (4.0 * T * C.Tc * St);
            end if;
         end;
      end loop;
      return Sum;
   end Prepare;
   function Mixture_Params
     (Mix    : Mix_Type;
      X      : Vec;
      T      : Real;
      Work   : in out Vec;
      Params : out Params_Type) return Error
   is
      Sum      : constant Result := Prepare (Mix, X, T, Work, False);
      Nn       : constant Natural := Count (Mix);
      A, B, Da : Real := 0.0;
   begin
      if Sum.Kind /= Success then
         return Sum.Fault;
      end if;
      for I in 0 .. Nn - 1 loop
         declare
            S  : Real := 0.0;
            W  : constant Positive := Work'First + I;
            Xs : constant Real := X (X'First + I) / Sum.Value;
            C  : constant N.Component :=
              Mix.Components (Mix.Components'First + I);
         begin
            for J in 0 .. Nn - 1 loop
               declare
                  Xj : constant Real := X (X'First + J) / Sum.Value;
               begin
                  S :=
                    S + Xj * (1.0 - Kij (Mix, I, J)) * Work (Work'First + J);
               end;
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
         return E.Nonfinite;
      end if;
      Params := (A, B, 2.0 * Da);
      return (Success, 0, 0, "");
   end Mixture_Params;
   function Mixture_D2a_Dt2
     (Mix : Mix_Type; X : Vec; T : Real; Work : in out Vec) return Result
   is
      Sum    : constant Result := Prepare (Mix, X, T, Work, True);
      Nn     : constant Natural := Count (Mix);
      Result : Real := 0.0;
   begin
      if Sum.Kind /= Success then
         return Sum;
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
                    + (X (X'First + J) / Sum.Value)
                      * (1.0 - Kij (Mix, I, J))
                      * Term;
               end;
            end loop;
            Result := Result + (X (X'First + I) / Sum.Value) * Row;
         end;
      end loop;
      return E.Value (Result);
   end Mixture_D2a_Dt2;
end Ricemath_Cubic_Eos.Mixing;
