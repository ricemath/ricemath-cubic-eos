with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Fugacity;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Volume;

package body Ricemath_Cubic_Eos.Critical
  with SPARK_Mode => Off
is
   package E is new Eos (Real, N);
   package M is new Mixing (Real, N);
   package F is new Fugacity (Real, N);
   package V is new Volume (Real, N);
   package Ops is new Float_Ops (Real);

   Done : constant Error := (Success, 0, 0, "");

   function Failed return Error
   is (Failure
         (No_Convergence, "the critical point iteration did not converge"));

   function Work_Size (Count : Natural) return Natural is
   begin
      if Count > 2**15 then
         return Natural'Last;
      end if;
      return Count * (Mix_Work + 7) + 2 * Count * Count;
   end Work_Size;

   function Bigger (A, B : Real) return Real
   is (if B > A then B else A);

   function Sign_Of (X : Real) return Real
   is (if X < 0.0 then -1.0 else 1.0);

   --  ln(phi_i x_i P) at fixed total volume for the amounts Nv.
   function Chem
     (Mix  : N.Mixture;
      Nv   : N.Real_Array;
      T    : Real;
      Vol  : Real;
      Xs   : in out N.Real_Array;
      Mw   : in out N.Real_Array;
      Dest : in out N.Real_Array) return Error;
   function Chem
     (Mix  : N.Mixture;
      Nv   : N.Real_Array;
      T    : Real;
      Vol  : Real;
      Xs   : in out N.Real_Array;
      Mw   : in out N.Real_Array;
      Dest : in out N.Real_Array) return Error
   is
      Tot : Real := 0.0;
   begin
      for A of Nv loop
         Tot := Tot + A;
      end loop;
      for I in Nv'Range loop
         Xs (Xs'First + I - Nv'First) := Nv (I) / Tot;
      end loop;
      declare
         Vm    : constant Real := Vol / Tot;
         P     : constant Real := N.Gas_Constant * T / Vm;
         Fault : constant Error := F.Ln_Phi (Mix, Xs, T, P, 1.0, Mw, Dest);
         Lp    : constant Real := Ops.Ln (P);
      begin
         if Fault.Kind /= Success then
            return Fault;
         end if;
         for I in Xs'Range loop
            declare
               J : constant Integer := Dest'First + I - Xs'First;
            begin
               Dest (J) := Dest (J) + Ops.Ln (Xs (I)) + Lp;
               if not Ops.Is_Finite (Dest (J)) then
                  return E.Nonfinite;
               end if;
            end;
         end loop;
      end;
      return Done;
   end Chem;

   --  Rotate the symmetric A to diagonal; columns of Vec are eigenvectors.
   procedure Jacobi (A, Vec : in out N.Real_Array; Count : Positive);
   procedure Jacobi (A, Vec : in out N.Real_Array; Count : Positive) is
      function Ix (R, C : Natural) return Natural
      is (R * Count + C + 1);
      Eps : constant Real := Ops.Epsilon;
   begin
      Vec := [others => 0.0];
      for I in 0 .. Count - 1 loop
         Vec (Ix (I, I)) := 1.0;
      end loop;
      for Sweep in 1 .. 64 loop
         declare
            Off : Real := 0.0;
         begin
            for P in 0 .. Count - 1 loop
               for Q in P + 1 .. Count - 1 loop
                  Off := Off + Ops.Abs_Of (A (Ix (P, Q)));
               end loop;
            end loop;
            if Off <= Eps * Eps then
               return;
            end if;
         end;
         for P in 0 .. Count - 1 loop
            for Q in P + 1 .. Count - 1 loop
               declare
                  Apq : constant Real := A (Ix (P, Q));
               begin
                  if Apq /= 0.0 then
                     declare
                        Theta : constant Real :=
                          (A (Ix (Q, Q)) - A (Ix (P, P))) / (Apq + Apq);
                        Tan   : constant Real :=
                          Sign_Of (Theta)
                          / (Ops.Abs_Of (Theta)
                             + Ops.Sqrt (Theta * Theta + 1.0));
                        C     : constant Real :=
                          1.0 / Ops.Sqrt (Tan * Tan + 1.0);
                        S     : constant Real := Tan * C;
                     begin
                        for Pass in 1 .. 2 loop
                           for K in 0 .. Count - 1 loop
                              declare
                                 Kp : constant Real :=
                                   (if Pass = 1
                                    then A (Ix (K, P))
                                    else Vec (Ix (K, P)));
                                 Kq : constant Real :=
                                   (if Pass = 1
                                    then A (Ix (K, Q))
                                    else Vec (Ix (K, Q)));
                              begin
                                 if Pass = 1 then
                                    A (Ix (K, P)) := C * Kp - S * Kq;
                                    A (Ix (K, Q)) := S * Kp + C * Kq;
                                 else
                                    Vec (Ix (K, P)) := C * Kp - S * Kq;
                                    Vec (Ix (K, Q)) := S * Kp + C * Kq;
                                 end if;
                              end;
                           end loop;
                        end loop;
                        for K in 0 .. Count - 1 loop
                           declare
                              Pk : constant Real := A (Ix (P, K));
                              Qk : constant Real := A (Ix (Q, K));
                           begin
                              A (Ix (P, K)) := C * Pk - S * Qk;
                              A (Ix (Q, K)) := S * Pk + C * Qk;
                           end;
                        end loop;
                     end;
                  end if;
               end;
            end loop;
         end loop;
      end loop;
   end Jacobi;

   --  Symmetrize the scaled Hessian S (Count by Count, row major) in place.
   procedure Symmetrize
     (S : in out N.Real_Array; Z : N.Real_Array; Count : Positive);
   procedure Symmetrize
     (S : in out N.Real_Array; Z : N.Real_Array; Count : Positive) is
   begin
      for I in 0 .. Count - 1 loop
         for J in I .. Count - 1 loop
            declare
               W : constant Real :=
                 (S (I * Count + J + 1) + S (J * Count + I + 1))
                 * 0.5
                 * Ops.Sqrt (Z (I + 1) * Z (J + 1));
            begin
               S (I * Count + J + 1) := W;
               S (J * Count + I + 1) := W;
            end;
         end loop;
      end loop;
   end Symmetrize;

   --  Smallest eigenvalue of the scaled Hessian and the cubic form along it.
   function Residuals
     (Mix          : N.Mixture;
      Zc           : N.Real_Array;
      T, Vol       : Real;
      Mw           : in out N.Real_Array;
      Lambda, Cubi : out Real) return Error;
   function Residuals
     (Mix          : N.Mixture;
      Zc           : N.Real_Array;
      T, Vol       : Real;
      Mw           : in out N.Real_Array;
      Lambda, Cubi : out Real) return Error
   is
      Count                 : constant Positive := Zc'Length;
      subtype Vec is N.Real_Array (1 .. Count);
      subtype Mat is N.Real_Array (1 .. Count * Count);
      function Ix (R, C : Natural) return Natural
      is (R * Count + C + 1);
      Z                     : constant Vec := Zc;
      Nv, Xs, M0, Mp, Mm, U : Vec := [others => 0.0];
      S, Vecs               : Mat := [others => 0.0];
      H0                    : constant Real := Ops.Cbrt (Ops.Epsilon);
      K                     : Positive := 1;
   begin
      Lambda := 0.0;
      Cubi := 0.0;
      for J in 0 .. Count - 1 loop
         declare
            Zj : constant Real := Z (J + 1);
            H  : constant Real := H0 * Zj;
         begin
            Nv := Z;
            Nv (J + 1) := Zj + H;
            declare
               Check : constant Error := Chem (Mix, Nv, T, Vol, Xs, Mw, Mp);
            begin
               if Check.Kind /= Success then
                  return Check;
               end if;
            end;
            Nv (J + 1) := Zj - H;
            declare
               Check : constant Error := Chem (Mix, Nv, T, Vol, Xs, Mw, Mm);
            begin
               if Check.Kind /= Success then
                  return Check;
               end if;
            end;
            for I in 0 .. Count - 1 loop
               S (Ix (I, J)) := (Mp (I + 1) - Mm (I + 1)) / (H + H);
            end loop;
         end;
      end loop;
      Symmetrize (S, Z, Count);
      Jacobi (S, Vecs, Count);
      for I in 1 .. Count - 1 loop
         if S (Ix (I, I)) < S (Ix (K - 1, K - 1)) then
            K := I + 1;
         end if;
      end loop;
      declare
         Eig     : constant Real := S (Ix (K - 1, K - 1));
         Big_Rel : Real := 0.0;
         Big_Sgn : Real := 1.0;
      begin
         for I in 0 .. Count - 1 loop
            declare
               Comp : constant Real :=
                 Vecs (Ix (I, K - 1)) * Ops.Sqrt (Z (I + 1));
               Rel  : constant Real := Ops.Abs_Of (Comp / Z (I + 1));
            begin
               U (I + 1) := Comp;
               if Rel > Big_Rel then
                  Big_Rel := Rel;
                  Big_Sgn := Sign_Of (Comp);
               end if;
            end;
         end loop;
         for I in U'Range loop
            U (I) := U (I) * (Big_Sgn / Big_Rel);
         end loop;
         declare
            Eps : constant Real := Ops.Sqrt (Ops.Sqrt (Ops.Epsilon));
            Sum : Real := 0.0;
         begin
            for Side in 1 .. 2 loop
               for I in Nv'Range loop
                  Nv (I) := Z (I) + (if Side = 1 then Eps else -Eps) * U (I);
               end loop;
               declare
                  Fault : constant Error :=
                    (if Side = 1
                     then Chem (Mix, Nv, T, Vol, Xs, Mw, Mp)
                     else Chem (Mix, Nv, T, Vol, Xs, Mw, Mm));
               begin
                  if Fault.Kind /= Success then
                     return Fault;
                  end if;
               end;
            end loop;
            declare
               Check : constant Error := Chem (Mix, Z, T, Vol, Xs, Mw, M0);
            begin
               if Check.Kind /= Success then
                  return Check;
               end if;
            end;
            for I in Z'Range loop
               Sum :=
                 Sum
                 + U (I) * (Mp (I) - (M0 (I) + M0 (I)) + Mm (I)) / (Eps * Eps);
            end loop;
            if not Ops.Is_Finite (Eig) or else not Ops.Is_Finite (Sum) then
               return E.Nonfinite;
            end if;
            Lambda := Eig;
            Cubi := Sum;
         end;
      end;
      return Done;
   end Residuals;

   type Pair is array (1 .. 2) of Real;

   function Newton
     (Mix : N.Mixture;
      Zc  : N.Real_Array;
      X   : in out Pair;
      Mw  : in out N.Real_Array) return Error;
   function Newton
     (Mix : N.Mixture;
      Zc  : N.Real_Array;
      X   : in out Pair;
      Mw  : in out N.Real_Array) return Error
   is
      F1, F2 : Real;
      Floor  : constant Real := Ops.Sqrt (Ops.Epsilon);
      H      : constant Real := Ops.Sqrt (Ops.Sqrt (Ops.Epsilon));
      Tol    : constant Real := Ops.Cbrt (Ops.Epsilon);
      Limit  : constant Real := 0.1;
      function Res (P : Pair; A, B : out Real) return Error
      is (Residuals (Mix, Zc, Ops.Exp (P (1)), Ops.Exp (P (2)), Mw, A, B));
      Fault  : constant Error := Res (X, F1, F2);
   begin
      if Fault.Kind /= Success then
         return Fault;
      end if;
      declare
         S1 : constant Real := Bigger (Ops.Abs_Of (F1), Floor);
         S2 : constant Real := Bigger (Ops.Abs_Of (F2), Floor);
         function Merit (A, B : Real) return Real
         is (Ops.Abs_Of (A) / S1 + Ops.Abs_Of (B) / S2);
      begin
         for Iter in 1 .. 200 loop
            declare
               A1, A2, B1, B2 : Real;
               Step           : constant Error :=
                 Res ([X (1) + H, X (2)], A1, A2);
               Next           : constant Error :=
                 Res ([X (1), X (2) + H], B1, B2);
            begin
               if Step.Kind /= Success then
                  return Step;
               end if;
               if Next.Kind /= Success then
                  return Next;
               end if;
               declare
                  J11 : constant Real := (A1 - F1) / H;
                  J12 : constant Real := (B1 - F1) / H;
                  J21 : constant Real := (A2 - F2) / H;
                  J22 : constant Real := (B2 - F2) / H;
                  Det : constant Real := J11 * J22 - J12 * J21;
               begin
                  if Det = 0.0 or else not Ops.Is_Finite (Det) then
                     return Failed;
                  end if;
                  declare
                     D        : Pair :=
                       [-(J22 * F1 - J12 * F2) / Det,
                        -(J11 * F2 - J21 * F1) / Det];
                     Size     : constant Real :=
                       Bigger (Ops.Abs_Of (D (1)), Ops.Abs_Of (D (2)));
                     Scale    : Real := 1.0;
                     Accepted : Boolean := False;
                  begin
                     if not Ops.Is_Finite (Size) then
                        return Failed;
                     end if;
                     if Size <= Tol then
                        X (1) := X (1) + D (1);
                        X (2) := X (2) + D (2);
                        return Done;
                     end if;
                     if Size > Limit then
                        D := [D (1) * Limit / Size, D (2) * Limit / Size];
                     end if;
                     for Try in 1 .. 12 loop
                        exit when Accepted;
                        declare
                           Trial  : constant Pair :=
                             [X (1) + Scale * D (1), X (2) + Scale * D (2)];
                           G1, G2 : Real;
                           Got    : constant Error := Res (Trial, G1, G2);
                        begin
                           if Got.Kind = Success
                             and then Merit (G1, G2) < Merit (F1, F2)
                           then
                              X := Trial;
                              F1 := G1;
                              F2 := G2;
                              Accepted := True;
                           end if;
                           Scale := Scale * 0.5;
                        end;
                     end loop;
                     if not Accepted then
                        return Failed;
                     end if;
                  end;
               end;
            end;
         end loop;
      end;
      return Failed;
   end Newton;

   function Critical_Point_From
     (Mix    : N.Mixture;
      Z      : N.Real_Array;
      T0, V0 : Real;
      Work   : N.Real_Array;
      Result : out Critical_Result) return Error
   is
      Count : constant Natural := M.Count (Mix);
      Sum   : constant N.Scalar_Result := E.Check_Fractions ("z", Z, Count);
   begin
      Result := (0.0, 0.0, 0.0);
      if Sum.Kind /= Success then
         return Sum.Fault;
      end if;
      for A of Z loop
         if A <= 0.0 then
            return Invalid ("z", "critical point needs positive amounts");
         end if;
      end loop;
      declare
         Bad : constant Error :=
           (if E.Check_Positive ("guess", T0).Kind /= Success
            then E.Check_Positive ("guess", T0)
            else E.Check_Positive ("guess", V0));
      begin
         if Bad.Kind /= Success then
            return Bad;
         end if;
      end;
      if Work'Length < Work_Size (Count) then
         return Invalid ("work", "the slice is too short");
      end if;
      declare
         Zc : N.Real_Array (1 .. Count);
         X  : Pair := [Ops.Ln (T0), Ops.Ln (V0)];
         Mw : N.Real_Array (1 .. Mix_Work * Count) := [others => 0.0];
      begin
         for I in 1 .. Count loop
            Zc (I) := Z (Z'First + I - 1) / Sum.Value;
         end loop;
         declare
            Fault : constant Error := Newton (Mix, Zc, X, Mw);
         begin
            if Fault.Kind /= Success then
               return Fault;
            end if;
         end;
         declare
            T   : constant Real := Ops.Exp (X (1));
            Vol : constant Real := Ops.Exp (X (2));
            P   : constant N.Scalar_Result := V.Pressure (Mix, Zc, T, Vol, Mw);
         begin
            if P.Kind /= Success then
               return P.Fault;
            end if;
            Result := (T, P.Value, Vol);
         end;
      end;
      return Done;
   end Critical_Point_From;

   function Critical_Point
     (Mix    : N.Mixture;
      Z      : N.Real_Array;
      Work   : in out N.Real_Array;
      Result : out Critical_Result) return Error
   is
      Count : constant Natural := M.Count (Mix);
      Sum   : constant N.Scalar_Result := E.Check_Fractions ("z", Z, Count);
      T0    : Real := 0.0;
      Param : N.Mix_Params;
   begin
      Result := (0.0, 0.0, 0.0);
      if Sum.Kind /= Success then
         return Sum.Fault;
      end if;
      if Work'Length < Work_Size (Count) then
         return Invalid ("work", "the slice is too short");
      end if;
      for I in 1 .. Count loop
         T0 :=
           T0 + M.Components (Mix) (I).Tc * Z (Z'First + I - 1) / Sum.Value;
      end loop;
      declare
         Fault : constant Error := M.Mixture_Params (Mix, Z, T0, Work, Param);
      begin
         if Fault.Kind /= Success then
            return Fault;
         end if;
      end;
      return Critical_Point_From (Mix, Z, T0, 3.9 * Param.B, Work, Result);
   end Critical_Point;
end Ricemath_Cubic_Eos.Critical;
