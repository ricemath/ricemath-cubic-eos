with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Float_Ops;

package body Ricemath_Cubic_Eos.Roots
  with SPARK_Mode => Off
is
   package E is new Eos (Real, N);
   package Ops is new Float_Ops (Real);
   function Largest (C2, C1, C0 : Real) return Real;
   function Largest (C2, C1, C0 : Real) return Real is
      C23  : constant Real := C2 / 3.0;
      P    : constant Real := C1 - C2 * C23;
      Q    : constant Real := (2.0 * C23 * C23 * C23 - C23 * C1) + C0;
      H    : constant Real := Q / 2.0;
      P3   : constant Real := P / 3.0;
      Disc : constant Real := H * H + P3 * P3 * P3;
      T    : Real := 0.0;
   begin
      goto Planted;
      <<Planted>>
      if Disc > 0.0 then
         declare
            Sd : constant Real := Ops.Sqrt (Disc);
            W3 : constant Real :=
              Ops.Cbrt ((if H >= 0.0 then -H - Sd else -H + Sd));
         begin
            if W3 /= 0.0 then
               T := W3 - P3 / W3;
            end if;
         end;
      else
         declare
            R   : constant Real := Ops.Sqrt (-P3);
            Arg : Real;
         begin
            if R /= 0.0 then
               Arg := -H / (R * R * R);
               if Arg < -1.0 then
                  Arg := -1.0;
               elsif Arg > 1.0 then
                  Arg := 1.0;
               end if;
               T := 2.0 * R * Ops.Cos (Ops.Acos (Arg) / 3.0);
            end if;
         end;
      end if;
      return T - C23;
   end Largest;
   function Polish (Start, C2, C1, C0 : Real) return Real;
   function Polish (Start, C2, C1, C0 : Real) return Real is
      Z : Real := Start;
   begin
      for I in 1 .. 4 loop
         declare
            F          : constant Real := ((Z + C2) * Z + C1) * Z + C0;
            Derivative : constant Real := (3.0 * Z + 2.0 * C2) * Z + C1;
            Step       : Real;
         begin
            exit when Derivative = 0.0;
            Step := F / Derivative;
            Z := Z - Step;
            exit when abs Step <= Ops.Epsilon * abs Z;
         end;
      end loop;
      return Z;
   end Polish;
   function Z_Roots
     (Model : Family; A, B : Real; Result : out N.Roots) return Error
   is
      Ds                        : constant E.Delta_Pair := E.Deltas (Model);
      U                         : constant Real := Ds.D1 + Ds.D2;
      W                         : constant Real := Ds.D1 * Ds.D2;
      C2, C1, C0, Z1, E1, E0, D : Real;
      Candidates                : N.Root_Array;
   begin
      Result := (0, [others => 0.0]);
      if not Ops.Is_Finite (A) or else A < 0.0 then
         return Invalid ("a", "must be finite and at least 0");
      elsif not Ops.Is_Finite (B) or else B <= 0.0 then
         return Invalid ("b", "must be finite and greater than 0");
      end if;
      C2 := (U - 1.0) * B - 1.0;
      C1 := (A + W * B * B) - U * B * (B + 1.0);
      C0 := -(A * B + W * B * B * (B + 1.0));
      Z1 := Polish (Largest (C2, C1, C0), C2, C1, C0);
      if not Ops.Is_Finite (Z1) then
         return E.Nonfinite;
      end if;
      E0 := (if Z1 = 0.0 then C1 else -C0 / Z1);
      E1 := (if Z1 = 0.0 then C2 else (E0 - C1) / Z1);
      Candidates := [Z1, 0.0, 0.0];
      D := E1 * E1 - 4.0 * E0;
      if D >= 0.0 then
         declare
            Sd    : constant Real :=
              (if E1 >= 0.0 then Ops.Sqrt (D) else -Ops.Sqrt (D));
            Qq    : constant Real := -(E1 + Sd) / 2.0;
            Other : constant Real := (if Qq = 0.0 then 0.0 else E0 / Qq);
         begin
            Candidates :=
              [Z1, Polish (Qq, C2, C1, C0), Polish (Other, C2, C1, C0)];
         end;
      end if;
      for I in 1 .. 2 loop
         for J in I + 1 .. 3 loop
            if Candidates (J) < Candidates (I) then
               declare
                  Temp : constant Real := Candidates (I);
               begin
                  Candidates (I) := Candidates (J);
                  Candidates (J) := Temp;
               end;
            end if;
         end loop;
      end loop;
      for Z of Candidates loop
         if Z > B then
            if not Ops.Is_Finite (Z) then
               return E.Nonfinite;
            end if;
            Result.Count := Result.Count + 1;
            Result.Z (Result.Count) := Z;
         end if;
      end loop;
      if Result.Count = 0 then
         return Failure (No_Value, "no real root greater than B");
      end if;
      return (Success, 0, 0, "");
   end Z_Roots;
   function Z_Phase
     (Model : Family; A, B : Real; Choice : Phase) return N.Scalar_Result
   is
      Rs           : N.Roots;
      F            : constant Error := Z_Roots (Model, A, B, Rs);
      Chosen, Best : Real;
      State        : constant N.Reduced := (A, B);
      function Gibbs (Z : Real) return N.Scalar_Result
      is (E.Value
            (((Z - 1.0) - E.Ln_Z_Minus_B (State, Z))
             - (A / B) * E.Log_Term (State, Model, Z)));
   begin
      if F.Kind /= Success then
         return E.From_Error (F);
      end if;
      Chosen := Rs.Z (1);
      if Choice = Vapor then
         return E.Value (Rs.Z (Rs.Count));
      elsif Choice = Stable then
         declare
            G : constant N.Scalar_Result := Gibbs (Chosen);
         begin
            if G.Kind /= Success then
               return G;
            end if;
            Best := G.Value;
         end;
         for I in 2 .. Rs.Count loop
            declare
               G : constant N.Scalar_Result := Gibbs (Rs.Z (I));
            begin
               if G.Kind /= Success then
                  return G;
               elsif G.Value < Best then
                  Chosen := Rs.Z (I);
                  Best := G.Value;
               end if;
            end;
         end loop;
      end if;
      return E.Value (Chosen);
   end Z_Phase;
end Ricemath_Cubic_Eos.Roots;
