with Ricemath_Cubic_Eos.Float_Ops;

package body Ricemath_Cubic_Eos.Rachford_Rice
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: root iteration uses float arithmetic.
   package Ops is new Float_Ops (Real);
   Ok : constant Error := (Success, 0, 0, "");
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
   function Check (Z, K : N.Real_Array) return N.Scalar_Result;
   function Check (Z, K : N.Real_Array) return N.Scalar_Result is
      Sum : Real := 0.0;
      Bad : constant Error :=
        Invalid
          ("z",
           "needs one finite entry >= 0 for each component and a sum > 0");
   begin
      for Zi of Z loop
         if not Ops.Is_Finite (Zi) or else Zi < 0.0 then
            return Fail (Bad);
         end if;
         Sum := Sum + Zi;
      end loop;
      if not Ops.Is_Finite (Sum) or else Sum <= 0.0 then
         return Fail (Bad);
      elsif K'Length /= Z'Length then
         return Fail (Invalid ("k", "needs one K value per component"));
      end if;
      for Ki of K loop
         if not Ops.Is_Finite (Ki) or else Ki <= 0.0 then
            return Fail (Invalid ("k", "must be finite and greater than 0"));
         end if;
      end loop;
      return (Success, 0, 0, Sum);
   end Check;
   procedure Terms (Z, K : N.Real_Array; Sum, V : Real; G, Gp : out Real);
   procedure Terms (Z, K : N.Real_Array; Sum, V : Real; G, Gp : out Real) is
   begin
      G := 0.0;
      Gp := 0.0;
      for I in 0 .. Z'Length - 1 loop
         if Z (Z'First + I) > 0.0 then
            declare
               Delta_K : constant Real := K (K'First + I) - 1.0;
               Den     : constant Real := Ops.Mul_Add (Delta_K, V, 1.0);
               Term    : constant Real :=
                 (Z (Z'First + I) / Sum) * Delta_K / Den;
            begin
               G := G + Term;
               Gp := Gp - (Term * Delta_K) / Den;
            end;
         end if;
      end loop;
   end Terms;
   function Rachford_Rice (Z, K : N.Real_Array) return N.Scalar_Result is
      Sum               : constant N.Scalar_Result := Check (Z, K);
      Kmin, Kmax        : Real := 1.0;
      Lo, Hi, G, Gp, Vn : Real;
      V                 : Real := 0.5;
      Tol               : constant Real := 4.0 * Ops.Epsilon;
   begin
      if Sum.Kind /= Success then
         return Sum;
      end if;
      for I in 0 .. Z'Length - 1 loop
         if Z (Z'First + I) > 0.0 then
            Kmin := Real'Min (Kmin, K (K'First + I));
            Kmax := Real'Max (Kmax, K (K'First + I));
         end if;
      end loop;
      if not (Kmin < 1.0 and Kmax > 1.0) then
         return
           Fail
             (Invalid
                ("k",
                 "positive feed entries need K "
                 & "values both above and below 1"));
      end if;
      Lo := 1.0 / (1.0 - Kmax);
      Hi := 1.0 / (1.0 - Kmin);
      for Step in 1 .. 200 loop
         Terms (Z, K, Sum.Value, V, G, Gp);
         if G > 0.0 then
            Lo := V;
         elsif G < 0.0 then
            Hi := V;
         else
            return Value (V);
         end if;
         Vn := V - G / Gp;
         if not (Vn > Lo and Vn < Hi) then
            Vn := (Lo + Hi) / 2.0;
         end if;
         if abs (Vn - V) <= Tol * abs Vn
           or else Hi - Lo <= Tol * Real'Max (abs Lo, abs Hi)
         then
            return Value (Vn);
         end if;
         V := Vn;
      end loop;
      return
        Fail
          (Failure (No_Convergence, "Rachford-Rice exceeded 200 iterations"));
   end Rachford_Rice;
   function Phase_Compositions
     (Z, K : N.Real_Array; V : Real; X, Y : in out N.Real_Array) return Error
   is
      Sum : constant N.Scalar_Result := Check (Z, K);
   begin
      if Sum.Kind /= Success then
         return Sum.Fault;
      elsif not Ops.Is_Finite (V) then
         return Invalid ("v", "must be finite");
      elsif X'Length < Z'Length then
         return Invalid ("x", "the slice is too short");
      elsif Y'Length < Z'Length then
         return Invalid ("y", "the slice is too short");
      end if;
      for I in 0 .. Z'Length - 1 loop
         if Z (Z'First + I) > 0.0
           and then Ops.Mul_Add (K (K'First + I) - 1.0, V, 1.0) <= 0.0
         then
            return
              Invalid
                ("v",
                 "1 + V (K - 1) must be positive for positive feed entries");
         end if;
      end loop;
      for I in 0 .. Z'Length - 1 loop
         declare
            Xi : constant N.Scalar_Result :=
              Value
                ((if Z (Z'First + I) > 0.0
                  then
                    (Z (Z'First + I) / Sum.Value)
                    / Ops.Mul_Add (K (K'First + I) - 1.0, V, 1.0)
                  else 0.0));
         begin
            if Xi.Kind /= Success then
               return Xi.Fault;
            end if;
            X (X'First + I) := Xi.Value;
            declare
               Yi : constant N.Scalar_Result :=
                 Value (K (K'First + I) * Xi.Value);
            begin
               if Yi.Kind /= Success then
                  return Yi.Fault;
               end if;
               Y (Y'First + I) := Yi.Value;
            end;
         end;
      end loop;
      return Ok;
   end Phase_Compositions;
end Ricemath_Cubic_Eos.Rachford_Rice;
