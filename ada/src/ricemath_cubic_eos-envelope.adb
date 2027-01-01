with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Fugacity;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Roots;
with Ricemath_Cubic_Eos.Wilson;

package body Ricemath_Cubic_Eos.Envelope
  with SPARK_Mode => Off
is
   package E is new Eos (Real, N);
   package M is new Mixing (Real, N);
   package F is new Fugacity (Real, N);
   package Rt is new Roots (Real, N);
   package W is new Wilson (Real, N);
   package Ops is new Float_Ops (Real);

   Done  : constant Error := (Success, 0, 0, "");
   Short : constant String := "the slice is too short";

   function Failed return Error
   is (Failure
         (No_Convergence,
          "regular envelope continuation failed or reached a singular "
          & "boundary"));

   function Default_Options (Points : Natural) return Envelope_Options
   is (Bubble, 1.0 / 32.0, Points);

   function Work_Size (Count : Natural) return Natural is
   begin
      if Count > 2**15 then
         return Natural'Last;
      end if;
      return (Count + 2) * (Count + 2) + 8 * (Count + 2) + 7 * Count;
   end Work_Size;

   function Norm_Of (R : N.Real_Array) return Real;
   function Norm_Of (R : N.Real_Array) return Real is
      A : Real := 0.0;
   begin
      for V of R loop
         if Ops.Abs_Of (V) > A then
            A := Ops.Abs_Of (V);
         end if;
      end loop;
      return A;
   end Norm_Of;

   function Run
     (Mix        : N.Mixture;
      Z          : N.Real_Array;
      Sum_Z      : Real;
      T0         : Real;
      Options    : Envelope_Options;
      Out_Points : in out Point_Array;
      Incipient  : in out N.Real_Array;
      Summary    : out Envelope_Summary;
      Target     : Envelope_Point;
      Extrema    : out Point_Array) return Error;
   function Run
     (Mix        : N.Mixture;
      Z          : N.Real_Array;
      Sum_Z      : Real;
      T0         : Real;
      Options    : Envelope_Options;
      Out_Points : in out Point_Array;
      Incipient  : in out N.Real_Array;
      Summary    : out Envelope_Summary;
      Target     : Envelope_Point;
      Extrema    : out Point_Array) return Error
   is
      Count                                                 :
        constant Positive := M.Count (Mix);
      Dim                                                   :
        constant Positive := Count + 2;
      subtype Vec is N.Real_Array (1 .. Dim);
      subtype Nvec is N.Real_Array (1 .. Count);
      Eps                                                   : constant Real :=
        Ops.Epsilon;
      Dew_Side                                              :
        constant Boolean := Options.Branch = Dew;
      Matrix                                                :
        N.Real_Array (1 .. Dim * Dim) := [others => 0.0];
      R, Trial, Trial_R, Step_Vec, Pivot, Q, Tangent, Saved : Vec :=
        [others => 0.0];

      function Feed (I : Positive) return Real
      is (Z (Z'First + I - 1));

      --  Both compressibility factors and ln phi of the two phases.
      function Phases
        (X, Y   : N.Real_Array;
         T, P   : Real;
         Mw     : in out N.Real_Array;
         Pl, Pv : in out N.Real_Array;
         Point  : out Envelope_Point) return Error;
      function Phases
        (X, Y   : N.Real_Array;
         T, P   : Real;
         Mw     : in out N.Real_Array;
         Pl, Pv : in out N.Real_Array;
         Point  : out Envelope_Point) return Error
      is
         Px, Py : N.Mix_Params;
         Fault  : constant Error := M.Mixture_Params (Mix, X, T, Mw, Px);
      begin
         Point := (0.0, 0.0, 0.0, 0.0);
         if Fault.Kind /= Success then
            return Fault;
         end if;
         declare
            Check : constant Error := M.Mixture_Params (Mix, Y, T, Mw, Py);
         begin
            if Check.Kind /= Success then
               return Check;
            end if;
         end;
         declare
            Lr : constant N.Reduced := M.Reduced (Px, T, P);
            Vr : constant N.Reduced := M.Reduced (Py, T, P);
            Zl : constant N.Scalar_Result :=
              Rt.Z_Phase (Mix.Model, Lr.A, Lr.B, Phase'(Liquid));
            Zv : constant N.Scalar_Result :=
              Rt.Z_Phase (Mix.Model, Vr.A, Vr.B, Phase'(Vapor));
         begin
            if Zl.Kind /= Success then
               return Zl.Fault;
            end if;
            if Zv.Kind /= Success then
               return Zv.Fault;
            end if;
            declare
               Check : constant Error :=
                 F.Ln_Phi (Mix, X, T, P, Zl.Value, Mw, Pl);
            begin
               if Check.Kind /= Success then
                  return Check;
               end if;
            end;
            declare
               Check : constant Error :=
                 F.Ln_Phi (Mix, Y, T, P, Zv.Value, Mw, Pv);
            begin
               if Check.Kind /= Success then
                  return Check;
               end if;
            end;
            Point := (T, P, Zl.Value, Zv.Value);
         end;
         return Done;
      end Phases;

      --  Residuals R at Qv, the incipient composition and the point.
      function Evaluate
        (Qv    : Vec;
         Rv    : in out Vec;
         Oth   : in out Nvec;
         Point : out Envelope_Point) return Error;
      function Evaluate
        (Qv    : Vec;
         Rv    : in out Vec;
         Oth   : in out Nvec;
         Point : out Envelope_Point) return Error
      is
         T      : constant Real := Ops.Exp (Qv (Count + 1));
         P      : constant Real := Ops.Exp (Qv (Count + 2));
         Mw     : N.Real_Array (1 .. 3 * Count) := [others => 0.0];
         Pl, Pv : N.Real_Array (1 .. Count) := [others => 0.0];
         Sum    : Real := 0.0;
      begin
         Point := (0.0, 0.0, 0.0, 0.0);
         if not Ops.Is_Finite (T) or else not Ops.Is_Finite (P) then
            return E.Nonfinite;
         end if;
         declare
            Check : constant Error := E.Check_Positive ("t", T);
         begin
            if Check.Kind /= Success then
               return Check;
            end if;
         end;
         declare
            Check : constant Error := E.Check_Positive ("p", P);
         begin
            if Check.Kind /= Success then
               return Check;
            end if;
         end;
         for I in 1 .. Count loop
            declare
               U : constant Real := (if Dew_Side then -Qv (I) else Qv (I));
            begin
               Oth (I) := Feed (I) / Sum_Z * Ops.Exp (U);
               if not Ops.Is_Finite (Oth (I)) then
                  return E.Nonfinite;
               end if;
               Sum := Sum + Oth (I);
            end;
         end loop;
         declare
            Check : constant Error := E.Check_Positive ("incipient sum", Sum);
         begin
            if Check.Kind /= Success then
               return Check;
            end if;
         end;
         for I in Oth'Range loop
            Oth (I) := Oth (I) / Sum;
         end loop;
         declare
            Fault : constant Error :=
              (if Dew_Side
               then Phases (Oth, Z, T, P, Mw, Pl, Pv, Point)
               else Phases (Z, Oth, T, P, Mw, Pl, Pv, Point));
         begin
            if Fault.Kind /= Success then
               return Fault;
            end if;
         end;
         for I in 1 .. Count loop
            Rv (I) := Qv (I) + Pv (I) - Pl (I);
            if not Ops.Is_Finite (Rv (I)) then
               return E.Nonfinite;
            end if;
         end loop;
         Rv (Count + 1) := Ops.Ln (Sum);
         Rv (Count + 2) := 0.0;
         if not Ops.Is_Finite (Rv (Count + 1)) then
            return E.Nonfinite;
         end if;
         return Done;
      end Evaluate;

      --  Saturation seed at T from the bubble or dew pressure.
      function Seed (T : Real; Qv : in out Vec) return Error;
      function Seed (T : Real; Qv : in out Vec) return Error is
         Scratch : N.Real_Array (1 .. Saturation_Work * Count) :=
           [others => 0.0];
         Oth     : Nvec := [others => 0.0];
         Res     : constant N.Scalar_Result :=
           (if Dew_Side
            then F.Dew_Pressure (Mix, Z, T, Scratch, Oth)
            else F.Bubble_Pressure (Mix, Z, T, Scratch, Oth));
         Mw      : N.Real_Array (1 .. 3 * Count) := [others => 0.0];
         Pl, Pv  : N.Real_Array (1 .. Count) := [others => 0.0];
         Point   : Envelope_Point;
         P       : Real;
      begin
         if Res.Kind = No_Convergence then
            declare
               Comps : constant N.Component_Array := M.Components (Mix).all;
               Wp    : constant N.Scalar_Result :=
                 (if Dew_Side
                  then W.Wilson_Dew_Pressure (Comps, Z, T)
                  else W.Wilson_Bubble_Pressure (Comps, Z, T));
            begin
               if Wp.Kind /= Success then
                  return Wp.Fault;
               end if;
               for I in 1 .. Count loop
                  declare
                     K : constant N.Scalar_Result :=
                       W.Wilson_Ln_K (Comps (I), T, Wp.Value);
                  begin
                     if K.Kind /= Success then
                        return K.Fault;
                     end if;
                     Qv (I) := K.Value;
                  end;
               end loop;
               Qv (Count + 1) := Ops.Ln (T);
               Qv (Count + 2) := Ops.Ln (Wp.Value);
               return Done;
            end;
         end if;
         if Res.Kind /= Success then
            return Res.Fault;
         end if;
         P := Res.Value;
         declare
            Fault : constant Error :=
              (if Dew_Side
               then Phases (Oth, Z, T, P, Mw, Pl, Pv, Point)
               else Phases (Z, Oth, T, P, Mw, Pl, Pv, Point));
         begin
            if Fault.Kind /= Success then
               return Fault;
            end if;
         end;
         for I in 1 .. Count loop
            Qv (I) := Pl (I) - Pv (I);
         end loop;
         Qv (Count + 1) := Ops.Ln (T);
         Qv (Count + 2) := Ops.Ln (P);
         return Done;
      end Seed;

      --  Gaussian elimination with partial pivoting; False means singular.
      function Ix (Row, Col : Natural) return Natural
      is (Row * Dim + Col + 1);
      function Solve (A : in out N.Real_Array; B : in out Vec) return Boolean;
      function Solve (A : in out N.Real_Array; B : in out Vec) return Boolean
      is
      begin
         for I in 0 .. Dim - 1 loop
            declare
               Row : Natural := I;
            begin
               for Rr in I + 1 .. Dim - 1 loop
                  if Ops.Abs_Of (A (Ix (Rr, I)))
                    >= Ops.Abs_Of (A (Ix (Row, I)))
                  then
                     Row := Rr;
                  end if;
               end loop;
               for J in 0 .. Dim - 1 loop
                  declare
                     Tmp : constant Real := A (Ix (I, J));
                  begin
                     A (Ix (I, J)) := A (Ix (Row, J));
                     A (Ix (Row, J)) := Tmp;
                  end;
               end loop;
               declare
                  Tmp : constant Real := B (I + 1);
               begin
                  B (I + 1) := B (Row + 1);
                  B (Row + 1) := Tmp;
               end;
               for J in 0 .. Dim - 1 loop
                  Pivot (J + 1) := A (Ix (I, J));
               end loop;
               declare
                  Diag : constant Real := Pivot (I + 1);
                  Rhs  : constant Real := B (I + 1);
               begin
                  if Diag = 0.0 or else not Ops.Is_Finite (Diag) then
                     return False;
                  end if;
                  for Rr in I + 1 .. Dim - 1 loop
                     declare
                        Ratio : constant Real := A (Ix (Rr, I)) / Diag;
                     begin
                        for J in I .. Dim - 1 loop
                           A (Ix (Rr, J)) :=
                             A (Ix (Rr, J)) - Ratio * Pivot (J + 1);
                        end loop;
                        B (Rr + 1) := B (Rr + 1) - Ratio * Rhs;
                     end;
                  end loop;
               end;
            end;
         end loop;
         for I in reverse 0 .. Dim - 1 loop
            declare
               Tail : Real := 0.0;
               V    : Real;
            begin
               for J in I + 1 .. Dim - 1 loop
                  Tail := Tail + A (Ix (I, J)) * B (J + 1);
               end loop;
               V := (B (I + 1) - Tail) / A (Ix (I, I));
               if not Ops.Is_Finite (V) then
                  return False;
               end if;
               B (I + 1) := V;
            end;
         end loop;
         return True;
      end Solve;

      function Jacobian (Qv : Vec; Coord : Positive) return Error;
      function Jacobian (Qv : Vec; Coord : Positive) return Error is
         Point : Envelope_Point;
         Oth   : Nvec;
      begin
         for J in 0 .. Dim - 1 loop
            declare
               H : constant Real :=
                 Ops.Sqrt (Eps) * (1.0 + Ops.Abs_Of (Qv (J + 1)));
            begin
               Trial := Qv;
               Trial (J + 1) := Trial (J + 1) + H;
               declare
                  Fault : constant Error :=
                    Evaluate (Trial, Trial_R, Oth, Point);
               begin
                  if Fault.Kind /= Success then
                     return Fault;
                  end if;
               end;
               for I in 0 .. Dim - 2 loop
                  Matrix (Ix (I, J)) := (Trial_R (I + 1) - R (I + 1)) / H;
               end loop;
            end;
         end loop;
         for J in 0 .. Dim - 1 loop
            Matrix (Ix (Dim - 1, J)) := 0.0;
         end loop;
         Matrix (Ix (Dim - 1, Coord - 1)) := 1.0;
         return Done;
      end Jacobian;

      --  Newton correction at the fixed coordinate Coord = Target.
      function Correct
        (Qv : in out Vec; Coord : Positive; Target : Real) return Error;
      function Correct
        (Qv : in out Vec; Coord : Positive; Target : Real) return Error
      is
         Tol   : constant Real := 4096.0 * Eps;
         Point : Envelope_Point;
         Oth   : Nvec;
      begin
         for Iter in 1 .. 100 loop
            declare
               Fault : constant Error := Evaluate (Qv, R, Oth, Point);
            begin
               if Fault.Kind /= Success then
                  return Fault;
               end if;
               R (Dim) := Qv (Coord) - Target;
               declare
                  Err_Norm : constant Real := Norm_Of (R);
                  Scale    : Real := 1.0;
                  Accepted : Boolean := False;
               begin
                  if Err_Norm <= Tol then
                     if Norm_Of (Qv (1 .. Count)) <= Ops.Sqrt (Ops.Sqrt (Eps))
                       and then Ops.Abs_Of (Point.Z_Vapor - Point.Z_Liquid)
                                <= Ops.Sqrt (Eps)
                     then
                        return Failed;
                     end if;
                     return Done;
                  end if;
                  declare
                     Check : constant Error := Jacobian (Qv, Coord);
                  begin
                     if Check.Kind /= Success then
                        return Check;
                     end if;
                  end;
                  for I in Step_Vec'Range loop
                     Step_Vec (I) := -R (I);
                  end loop;
                  if not Solve (Matrix, Step_Vec) then
                     return Failed;
                  end if;
                  while not Accepted loop
                     for J in Trial'Range loop
                        Trial (J) := Qv (J) + Scale * Step_Vec (J);
                     end loop;
                     if Evaluate (Trial, Trial_R, Oth, Point).Kind = Success
                     then
                        Trial_R (Dim) := Trial (Coord) - Target;
                        Accepted := Norm_Of (Trial_R) < Err_Norm;
                     end if;
                     if not Accepted then
                        Scale := Scale * 0.5;
                        if Scale <= Eps then
                           return Failed;
                        end if;
                     end if;
                  end loop;
                  Qv := Trial;
               end;
            end;
         end loop;
         return Failed;
      end Correct;

      --  Unit tangent at Qv, signed to follow Previous; Best is its
      --  largest coordinate.
      function Tangent_At
        (Qv : Vec; Previous : Vec; Coord : Positive; Best : out Positive)
         return Error;
      function Tangent_At
        (Qv : Vec; Previous : Vec; Coord : Positive; Best : out Positive)
         return Error
      is
         Point : Envelope_Point;
         Oth   : Nvec;
         Fault : constant Error := Evaluate (Qv, R, Oth, Point);
         Dot   : Real := 0.0;
      begin
         Best := 1;
         if Fault.Kind /= Success then
            return Fault;
         end if;
         declare
            Check : constant Error := Jacobian (Qv, Coord);
         begin
            if Check.Kind /= Success then
               return Check;
            end if;
         end;
         Tangent := [others => 0.0];
         Tangent (Dim) := 1.0;
         if not Solve (Matrix, Tangent) then
            return Failed;
         end if;
         for I in Tangent'Range loop
            Dot := Dot + Tangent (I) * Previous (I);
         end loop;
         declare
            Scale : constant Real :=
              Norm_Of (Tangent) * (if Dot < 0.0 then -1.0 else 1.0);
         begin
            for I in Tangent'Range loop
               Tangent (I) := Tangent (I) / Scale;
               if Ops.Abs_Of (Tangent (I)) >= Ops.Abs_Of (Tangent (Best)) then
                  Best := I;
               end if;
            end loop;
         end;
         return Done;
      end Tangent_At;

      Reached  : Boolean := False;
      Distance : Real := Real'Last;
      function Near_Target return Boolean
      is (Target.T > 0.0 and then Distance <= Options.Step * 8.0);
      function Refine
        (K, Coord : Positive; Point : out Envelope_Point) return Error;
      function Refine
        (K, Coord : Positive; Point : out Envelope_Point) return Error
      is
         function Coordinate (Idx : Positive) return Real
         is (if Coord = Dim
             then Ops.Ln (Out_Points (Idx).P)
             else Ops.Ln (Out_Points (Idx).T));
         Lo                  : Real :=
           Real'Min (Coordinate (K - 1), Coordinate (K + 1));
         Hi                  : Real :=
           Real'Max (Coordinate (K - 1), Coordinate (K + 1));
         Phi                 : constant Real := (Ops.Sqrt (5.0) - 1.0) / 2.0;
         Left, Right, Fl, Fr : Real;
         Oth                 : Nvec;
         function Probe (Value : Real; Result : out Real) return Error;
         function Probe (Value : Real; Result : out Real) return Error is
            Fault : constant Error := Correct (Q, Coord, Value);
         begin
            Result := Q (if Coord = Dim then Count + 1 else Dim);
            return Fault;
         end Probe;
      begin
         for I in 1 .. Count loop
            Q (I) :=
              Ops.Ln
                (Incipient
                   (Incipient'First + (K - Out_Points'First) * Count + I - 1)
                 / (Feed (I) / Sum_Z));
            if Dew_Side then
               Q (I) := -Q (I);
            end if;
         end loop;
         Q (Count + 1) := Ops.Ln (Out_Points (K).T);
         Q (Dim) := Ops.Ln (Out_Points (K).P);
         Left := Hi - Phi * (Hi - Lo);
         Right := Lo + Phi * (Hi - Lo);
         if Probe (Left, Fl).Kind /= Success
           or else Probe (Right, Fr).Kind /= Success
         then
            return Failed;
         end if;
         for Iter in 1 .. 80 loop
            if Fl > Fr then
               Hi := Right;
               Right := Left;
               Fr := Fl;
               Left := Hi - Phi * (Hi - Lo);
               if Probe (Left, Fl).Kind /= Success then
                  return Failed;
               end if;
            else
               Lo := Left;
               Left := Right;
               Fl := Fr;
               Right := Lo + Phi * (Hi - Lo);
               if Probe (Right, Fr).Kind /= Success then
                  return Failed;
               end if;
            end if;
         end loop;
         if Probe ((Lo + Hi) * 0.5, Fl).Kind /= Success then
            return Failed;
         end if;
         return Evaluate (Q, R, Oth, Point);
      end Refine;
      Coord    : Positive := Count + 1;
      Step     : Real := Ops.Abs_Of (Options.Step);
      Max_T    : Real := 0.0;
      Max_P    : Real := 0.0;
      Digits_N : constant Positive := (if Eps > 1.0E-10 then 24 else 53);
      function Append_Point
        (Index : Natural; Point : out Envelope_Point; Oth : in out Nvec)
         return Error;
      function Append_Point
        (Index : Natural; Point : out Envelope_Point; Oth : in out Nvec)
         return Error is
      begin
         if Index = 0 then
            declare
               Fault : constant Error := Seed (T0, Q);
            begin
               if Fault.Kind /= Success then
                  return Fault;
               end if;
               declare
                  Target : constant Real := Q (Coord);
                  Check  : constant Error := Correct (Q, Coord, Target);
               begin
                  if Check.Kind /= Success then
                     return Check;
                  end if;
               end;
            end;
         else
            Saved := Tangent;
            declare
               Next      : Positive;
               Fault     : constant Error :=
                 Tangent_At (Q, Saved, Coord, Next);
               Corrected : Boolean := False;
               Target    : Real;
            begin
               if Fault.Kind /= Success then
                  return Fault;
               end if;
               Coord := Next;
               Saved := Q;
               for Try in 1 .. Digits_N loop
                  for J in Q'Range loop
                     Q (J) := Saved (J) + Step * Tangent (J);
                  end loop;
                  Target := Q (Coord);
                  exit when Target = Saved (Coord);
                  if Correct (Q, Coord, Target).Kind = Success then
                     Corrected := True;
                     exit;
                  end if;
                  Step := Step * 0.5;
               end loop;
               if not Corrected then
                  return Failed;
               end if;
            end;
         end if;
         declare
            Fault : constant Error := Evaluate (Q, R, Oth, Point);
         begin
            if Fault.Kind /= Success then
               return Fault;
            end if;
         end;
         return Done;
      end Append_Point;
      function Crossed (Index : Natural) return Boolean;
      function Crossed (Index : Natural) return Boolean is
      begin
         if Index = 0 then
            return False;
         end if;
         for I in 0 .. Count - 1 loop
            declare
               F    : constant Real := Feed (I + 1) / Sum_Z;
               Prev : constant Real :=
                 Incipient (Incipient'First + (Index - 1) * Count + I);
               Now  : constant Real :=
                 Incipient (Incipient'First + Index * Count + I);
            begin
               if (Prev - F) * (Now - F) >= 0.0 then
                  return False;
               end if;
            end;
         end loop;
         return True;
      end Crossed;
      function Close_To_Feed (Oth : Nvec) return Boolean;
      function Close_To_Feed (Oth : Nvec) return Boolean is
      begin
         for I in 1 .. Count loop
            if abs (Oth (I) - Feed (I) / Sum_Z)
              > Options.Step * Feed (I) / Sum_Z
            then
               return False;
            end if;
         end loop;
         return True;
      end Close_To_Feed;
      function Find_Extrema return Error;
      function Find_Extrema return Error is
      begin
         Extrema := [others => (0.0, 0.0, 0.0, 0.0)];
         if Target.T > 0.0 then
            if not Reached then
               return Failed;
            end if;
            for Slot in 1 .. 2 loop
               declare
                  K     : constant Natural :=
                    (if Slot = 1
                     then Summary.Max_Temperature
                     else Summary.Max_Pressure);
                  Point : Envelope_Point;
               begin
                  Extrema (Slot) := Out_Points (Out_Points'First + K);
                  if K > 0 and then K + 1 < Summary.Written then
                     declare
                        Fault : constant Error :=
                          Refine
                            (Out_Points'First + K,
                             (if Slot = 1 then Dim else Count + 1),
                             Point);
                     begin
                        if Fault.Kind /= Success then
                           return Fault;
                        end if;
                     end;
                     if (Slot = 1 and then Point.T > Extrema (Slot).T)
                       or else (Slot = 2 and then Point.P > Extrema (Slot).P)
                     then
                        Extrema (Slot) := Point;
                     end if;
                  end if;
               end;
            end loop;
         end if;
         return Done;
      end Find_Extrema;
   begin
      Summary := (0, 0, 0);
      Tangent (Count + 1) := (if Options.Step > 0.0 then 1.0 else -1.0);
      Samples :
      for Index in 0 .. Options.Points - 1 loop
         declare
            Point : Envelope_Point;
            Oth   : Nvec;
         begin
            if Out_Points'Length < Index + 1 then
               return Invalid ("out", Short);
            end if;
            if Incipient'Length / Count < Index + 1 then
               return Invalid ("incipient", Short);
            end if;
            declare
               Fault : constant Error := Append_Point (Index, Point, Oth);
            begin
               if Fault.Kind /= Success then
                  if Near_Target then
                     Reached := True;
                     exit Samples;
                  end if;
                  return Fault;
               end if;
            end;
            for I in 1 .. Count loop
               Incipient (Incipient'First + Index * Count + I - 1) := Oth (I);
            end loop;
            Out_Points (Out_Points'First + Index) := Point;
            if Point.T > Max_T then
               Max_T := Point.T;
               Summary.Max_Temperature := Index;
            end if;
            if Point.P > Max_P then
               Max_P := Point.P;
               Summary.Max_Pressure := Index;
            end if;
            Summary.Written := Summary.Written + 1;
            if Target.T > 0.0 then
               Distance :=
                 abs (Ops.Ln (Point.T / Target.T))
                 + abs (Ops.Ln (Point.P / Target.P));
               if Index > 0
                 and then ((Crossed (Index))
                           or else (Distance <= Options.Step * 0.5
                                    and then Close_To_Feed (Oth)))
               then
                  if Crossed (Index) then
                     Summary.Written := Summary.Written - 1;
                  end if;
                  Reached := True;
                  exit Samples;
               end if;
            end if;
         end;
      end loop Samples;
      return Find_Extrema;
   end Run;

   function Phase_Envelope_With_Options
     (Mix        : N.Mixture;
      Z          : N.Real_Array;
      T0         : Real;
      Options    : Envelope_Options;
      Work       : N.Real_Array;
      Out_Points : in out Point_Array;
      Incipient  : in out N.Real_Array;
      Summary    : out Envelope_Summary) return Error
   is
      Count   : constant Natural := M.Count (Mix);
      Sum     : constant N.Scalar_Result := E.Check_Fractions ("z", Z, Count);
      Extrema : Point_Array (1 .. 2);
   begin
      Summary := (0, 0, 0);
      if Sum.Kind /= Success then
         return Sum.Fault;
      end if;
      declare
         Check : constant Error := E.Check_Positive ("t", T0);
      begin
         if Check.Kind /= Success then
            return Check;
         end if;
      end;
      if not Ops.Is_Finite (Options.Step)
        or else Options.Step = 0.0
        or else Ops.Abs_Of (Options.Step) > 1.0
      then
         return
           Invalid
             ("step", "must be finite, nonzero, with absolute value <= 1");
      end if;
      if Options.Points < 1 then
         return Invalid ("points", Short);
      end if;
      if Work'Length < Work_Size (Count) then
         return Invalid ("work", Short);
      end if;
      return
        Run
          (Mix,
           Z,
           Sum.Value,
           T0,
           Options,
           Out_Points,
           Incipient,
           Summary,
           (0.0, 0.0, 0.0, 0.0),
           Extrema);
   end Phase_Envelope_With_Options;

   function Phase_Envelope
     (Mix        : N.Mixture;
      Z          : N.Real_Array;
      T0         : Real;
      Work       : N.Real_Array;
      Out_Points : in out Point_Array;
      Incipient  : in out N.Real_Array;
      Summary    : out Envelope_Summary) return Error is
   begin
      return
        Phase_Envelope_With_Options
          (Mix,
           Z,
           T0,
           Default_Options (Out_Points'Length),
           Work,
           Out_Points,
           Incipient,
           Summary);
   end Phase_Envelope;
   function Full_Phase_Envelope
     (Mix        : N.Mixture;
      Z          : N.Real_Array;
      T0         : Real;
      Options    : Full_Envelope_Options;
      Work       : in out N.Real_Array;
      Out_Points : in out Point_Array;
      Incipient  : in out N.Real_Array;
      Summary    : out Full_Envelope_Summary) return Error
   is
      Count   : constant Natural := M.Count (Mix);
      Sum     : constant N.Scalar_Result := E.Check_Fractions ("z", Z, Count);
      Cp      : C.Critical_Result;
      Ends    : array (1 .. 2) of Natural := [others => 0];
      Base    : Natural := 0;
      Extrema : Point_Array (1 .. 2);
      Target  : Envelope_Point;
      function Check_Inputs return Error;
      function Check_Inputs return Error is
      begin
         if Sum.Kind /= Success then
            return Sum.Fault;
         elsif E.Check_Positive ("t", T0).Kind /= Success then
            return E.Check_Positive ("t", T0);
         elsif not Ops.Is_Finite (Options.Step)
           or else Options.Step <= 0.0
           or else Options.Step > 1.0
         then
            return Invalid ("step", "must be finite, positive and at most 1");
         elsif Options.Points = 0
           or else Options.Points > (Natural'Last - 1) / 2
         then
            return Invalid ("points", Short);
         elsif Work'Length
           < Natural'Max (Work_Size (Count), C.Work_Size (Count))
         then
            return Invalid ("work", Short);
         elsif Out_Points'Length < 2 * Options.Points + 1 then
            return Invalid ("out", Short);
         elsif Incipient'Length / Count < 2 * Options.Points + 1 then
            return Invalid ("incipient", Short);
         end if;
         return Done;
      end Check_Inputs;
      procedure Join;
      procedure Join is
      begin
         Summary.Critical_Index := Ends (1);
         Out_Points (Out_Points'First + Ends (1)) := Target;
         for I in 0 .. Count - 1 loop
            Incipient (Incipient'First + Ends (1) * Count + I) :=
              Z (Z'First + I) / Sum.Value;
         end loop;
         for I in 0 .. Ends (2) / 2 - 1 loop
            declare
               L   : constant Natural := Ends (1) + 1 + I;
               R   : constant Natural := Ends (1) + Ends (2) - I;
               Tmp : constant Envelope_Point :=
                 Out_Points (Out_Points'First + L);
            begin
               Out_Points (Out_Points'First + L) :=
                 Out_Points (Out_Points'First + R);
               Out_Points (Out_Points'First + R) := Tmp;
               for J in 0 .. Count - 1 loop
                  declare
                     V : constant Real :=
                       Incipient (Incipient'First + L * Count + J);
                  begin
                     Incipient (Incipient'First + L * Count + J) :=
                       Incipient (Incipient'First + R * Count + J);
                     Incipient (Incipient'First + R * Count + J) := V;
                  end;
               end loop;
            end;
         end loop;
      end Join;
   begin
      Summary :=
        (0, 0, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 0.0));
      declare
         Fault : constant Error := Check_Inputs;
      begin
         if Fault.Kind /= Success then
            return Fault;
         end if;
      end;
      declare
         Fault : constant Error := C.Critical_Point (Mix, Z, Work, Cp);
      begin
         if Fault.Kind /= Success then
            return Fault;
         end if;
      end;
      Target :=
        (Cp.T,
         Cp.P,
         Cp.P * Cp.V / (N.Gas_Constant * Cp.T),
         Cp.P * Cp.V / (N.Gas_Constant * Cp.T));
      Summary.Critical := Cp;
      Summary.Max_Temperature := Target;
      Summary.Max_Pressure := Target;
      for Side in 1 .. 2 loop
         declare
            Part  : Envelope_Summary;
            Fault : constant Error :=
              Run
                (Mix,
                 Z,
                 Sum.Value,
                 T0,
                 ((if Side = 1 then Bubble else Dew),
                  Options.Step,
                  Options.Points),
                 Out_Points (Out_Points'First + Base .. Out_Points'Last),
                 Incipient (Incipient'First + Base * Count .. Incipient'Last),
                 Part,
                 Target,
                 Extrema);
         begin
            Summary.Written := Base + Part.Written;
            if Fault.Kind /= Success then
               return Fault;
            end if;
            Ends (Side) := Part.Written;
            Base := Base + Part.Written + (if Side = 1 then 1 else 0);
            if Extrema (1).T > Summary.Max_Temperature.T then
               Summary.Max_Temperature := Extrema (1);
            end if;
            if Extrema (2).P > Summary.Max_Pressure.P then
               Summary.Max_Pressure := Extrema (2);
            end if;
         end;
      end loop;
      Join;
      return Done;
   end Full_Phase_Envelope;
end Ricemath_Cubic_Eos.Envelope;
