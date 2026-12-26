with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Fugacity;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Rachford_Rice;
with Ricemath_Cubic_Eos.Roots;
with Ricemath_Cubic_Eos.Wilson;

package body Ricemath_Cubic_Eos.Flash
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: the flash uses float arithmetic and library math.
   package E is new Eos (Real, N);
   package M is new Mixing (Real, N);
   package F is new Fugacity (Real, N);
   package RR is new Rachford_Rice (Real, N);
   package Rt is new Roots (Real, N);
   package W is new Wilson (Real, N);
   package Ops is new Float_Ops (Real);

   Done : constant Error := (Success, 0, 0, "");
   Stop : constant Real := 4096.0 * Ops.Epsilon;

   function Largest return Real
   is (Real'Last);

   --  Inf - Inf at run time gives the NaN of the trivial solution.
   function Not_A_Number return Real;
   function Not_A_Number return Real is
      Inf : constant Real := Largest * 2.0;
   begin
      return Inf - Inf;
   end Not_A_Number;

   --  Roots of the mixture at composition C: one side of step b.
   function Side_Root
     (Mix    : N.Mixture;
      C      : N.Real_Array;
      T, P   : Real;
      Work   : in out N.Real_Array;
      Choice : Phase;
      Root   : out Real) return Error;
   function Side_Root
     (Mix    : N.Mixture;
      C      : N.Real_Array;
      T, P   : Real;
      Work   : in out N.Real_Array;
      Choice : Phase;
      Root   : out Real) return Error
   is
      Params : N.Mix_Params;
      Fault  : constant Error := M.Mixture_Params (Mix, C, T, Work, Params);
   begin
      Root := 0.0;
      if Fault.Kind /= Success then
         return Fault;
      end if;
      declare
         R   : constant N.Reduced := M.Reduced (Params, T, P);
         Zph : constant N.Scalar_Result :=
           Rt.Z_Phase (M.Model (Mix), R.A, R.B, Choice);
      begin
         if Zph.Kind /= Success then
            return Zph.Fault;
         end if;
         Root := Zph.Value;
         return Done;
      end;
   end Side_Root;

   --  Step b: K = exp(ln K) in place, V, compositions and both roots.
   function State
     (Mix    : N.Mixture;
      Z      : N.Real_Array;
      T, P   : Real;
      Work   : in out N.Real_Array;
      K      : in out N.Real_Array;
      X, Y   : in out N.Real_Array;
      V      : out Real;
      Zl, Zv : out Real) return Error;
   function State
     (Mix    : N.Mixture;
      Z      : N.Real_Array;
      T, P   : Real;
      Work   : in out N.Real_Array;
      K      : in out N.Real_Array;
      X, Y   : in out N.Real_Array;
      V      : out Real;
      Zl, Zv : out Real) return Error is
   begin
      V := 0.0;
      Zl := 0.0;
      Zv := 0.0;
      for Ki of K loop
         declare
            Item : constant N.Scalar_Result := E.Value (Ops.Exp (Ki));
         begin
            if Item.Kind /= Success then
               return Item.Fault;
            end if;
            Ki := Item.Value;
         end;
      end loop;
      declare
         Vr : constant N.Scalar_Result := RR.Rachford_Rice (Z, K);
      begin
         if Vr.Kind /= Success then
            return Vr.Fault;
         end if;
         V := Vr.Value;
      end;
      declare
         Fault : constant Error := RR.Phase_Compositions (Z, K, V, X, Y);
      begin
         if Fault.Kind /= Success then
            return Fault;
         end if;
      end;
      declare
         Fault : constant Error := Side_Root (Mix, X, T, P, Work, Liquid, Zl);
      begin
         if Fault.Kind /= Success then
            return Fault;
         end if;
      end;
      return Side_Root (Mix, Y, T, P, Work, Vapor, Zv);
   end State;

   --  A single-phase result: stable feed root, x = y = z / sum(z).
   function Single
     (Mix        : N.Mixture;
      Z          : N.Real_Array;
      Feed       : N.Reduced;
      Kind       : Flash_Phase;
      V          : Real;
      Iterations : N.Iteration_Count;
      X, Y       : in out N.Real_Array;
      Result     : out N.Flash) return Error;
   function Single
     (Mix        : N.Mixture;
      Z          : N.Real_Array;
      Feed       : N.Reduced;
      Kind       : Flash_Phase;
      V          : Real;
      Iterations : N.Iteration_Count;
      X, Y       : in out N.Real_Array;
      Result     : out N.Flash) return Error
   is
      Root : constant N.Scalar_Result :=
        Rt.Z_Phase (M.Model (Mix), Feed.A, Feed.B, Stable);
      Sum  : Real := 0.0;
   begin
      Result := (Kind, V, 0.0, 0.0, Iterations);
      if Root.Kind /= Success then
         return Root.Fault;
      end if;
      for Zi of Z loop
         Sum := Sum + Zi;
      end loop;
      for I in 0 .. Z'Length - 1 loop
         X (X'First + I) := Z (Z'First + I) / Sum;
         Y (Y'First + I) := X (X'First + I);
      end loop;
      Result := (Kind, V, Root.Value, Root.Value, Iterations);
      return Done;
   end Single;

   --  Step a: a single phase when all ln K of the feed have one sign.
   function Sign_Phase
     (Z, Lk : N.Real_Array; Kind : out Flash_Phase) return Boolean;
   function Sign_Phase
     (Z, Lk : N.Real_Array; Kind : out Flash_Phase) return Boolean
   is
      All_Up   : Boolean := True;
      All_Down : Boolean := True;
   begin
      for I in 0 .. Z'Length - 1 loop
         if Z (Z'First + I) > 0.0 then
            All_Up := All_Up and Lk (Lk'First + I) >= 0.0;
            All_Down := All_Down and Lk (Lk'First + I) <= 0.0;
         end if;
      end loop;
      Kind := (if All_Up then Vapor else Liquid);
      return All_Up or All_Down;
   end Sign_Phase;

   function Check_Inputs
     (Mix        : N.Mixture;
      Z          : N.Real_Array;
      T, P       : Real;
      Work, X, Y : N.Real_Array) return Error;
   function Check_Inputs
     (Mix        : N.Mixture;
      Z          : N.Real_Array;
      T, P       : Real;
      Work, X, Y : N.Real_Array) return Error
   is
      Count : constant Natural := M.Count (Mix);
      Sum   : constant N.Scalar_Result := E.Check_Fractions ("z", Z, Count);
      Ct    : constant Error := E.Check_Positive ("t", T);
      Cp    : constant Error := E.Check_Positive ("p", P);
   begin
      if Sum.Kind /= Success then
         return Sum.Fault;
      elsif Ct.Kind /= Success then
         return Ct;
      elsif Cp.Kind /= Success then
         return Cp;
      elsif Work'Length / Flash_Work < Count then
         return Invalid ("work", "the slice is too short");
      elsif X'Length < Count then
         return Invalid ("x", "the slice is too short");
      elsif Y'Length < Count then
         return Invalid ("y", "the slice is too short");
      end if;
      return Done;
   end Check_Inputs;

   --  Steps c and d: new ln K from both fugacity coefficients.
   function Update
     (Mix                : N.Mixture;
      T, P, Zl, Zv       : Real;
      X, Y               : N.Real_Array;
      Mw, Lk, Lpl, Lpv   : in out N.Real_Array;
      Biggest, Magnitude : out Real) return Error;
   function Update
     (Mix                : N.Mixture;
      T, P, Zl, Zv       : Real;
      X, Y               : N.Real_Array;
      Mw, Lk, Lpl, Lpv   : in out N.Real_Array;
      Biggest, Magnitude : out Real) return Error
   is
      Fl : constant Error := F.Ln_Phi (Mix, X, T, P, Zl, Mw, Lpl);
      Fv : constant Error :=
        (if Fl.Kind = Success
         then F.Ln_Phi (Mix, Y, T, P, Zv, Mw, Lpv)
         else Fl);
   begin
      Biggest := 0.0;
      Magnitude := 0.0;
      if Fv.Kind /= Success then
         return Fv;
      end if;
      for I in 0 .. Lk'Length - 1 loop
         declare
            New_K  : constant N.Scalar_Result :=
              E.Value (Lpl (Lpl'First + I) - Lpv (Lpv'First + I));
            Change : Real;
         begin
            if New_K.Kind /= Success then
               return New_K.Fault;
            end if;
            Change := abs (New_K.Value - Lk (Lk'First + I));
            Biggest := Real'Max (Biggest, Change);
            Magnitude := Real'Max (Magnitude, abs New_K.Value);
            Lk (Lk'First + I) := New_K.Value;
         end;
      end loop;
      return Done;
   end Update;

   --  One step of the loop. Done_Flag is set when Result is final.
   function Step
     (Mix                      : N.Mixture;
      Z                        : N.Real_Array;
      T, P                     : Real;
      Feed                     : N.Reduced;
      Steps                    : N.Iteration_Count;
      Mw, Lk, Lpl, Lpv, Xs, Ys : in out N.Real_Array;
      Done_Flag                : out Boolean;
      Result                   : out N.Flash) return Error;
   function Step
     (Mix                      : N.Mixture;
      Z                        : N.Real_Array;
      T, P                     : Real;
      Feed                     : N.Reduced;
      Steps                    : N.Iteration_Count;
      Mw, Lk, Lpl, Lpv, Xs, Ys : in out N.Real_Array;
      Done_Flag                : out Boolean;
      Result                   : out N.Flash) return Error
   is
      Kind               : Flash_Phase;
      V, Zl, Zv          : Real;
      Biggest, Magnitude : Real;
   begin
      Done_Flag := True;
      if Sign_Phase (Z, Lk, Kind) then
         return
           Single
             (Mix,
              Z,
              Feed,
              Kind,
              (if Kind = Vapor then 1.0 else 0.0),
              Steps,
              Xs,
              Ys,
              Result);
      end if;
      Done_Flag := False;
      Lpl := Lk;
      declare
         S : constant Error :=
           State (Mix, Z, T, P, Mw, Lpl, Xs, Ys, V, Zl, Zv);
      begin
         if S.Kind /= Success then
            return S;
         end if;
      end;
      declare
         U : constant Error :=
           Update
             (Mix, T, P, Zl, Zv, Xs, Ys, Mw, Lk, Lpl, Lpv, Biggest, Magnitude);
      begin
         if U.Kind /= Success then
            return U;
         end if;
      end;
      if Biggest <= Stop then
         Done_Flag := True;
         Lpl := Lk;
         declare
            S : constant Error :=
              State (Mix, Z, T, P, Mw, Lpl, Xs, Ys, V, Zl, Zv);
         begin
            if S.Kind /= Success then
               return S;
            elsif V <= 0.0 then
               return
                 Single (Mix, Z, Feed, Liquid, 0.0, Steps, Xs, Ys, Result);
            elsif V >= 1.0 then
               return Single (Mix, Z, Feed, Vapor, 1.0, Steps, Xs, Ys, Result);
            end if;
            Result := (Two_Phase, V, Zl, Zv, Steps);
            return Done;
         end;
      elsif Magnitude < 1.0E-4 then
         Done_Flag := True;
         return
           Single
             (Mix,
              Z,
              Feed,
              Flash_Phase'(Single),
              Not_A_Number,
              Steps,
              Xs,
              Ys,
              Result);
      end if;
      return Done;
   end Step;

   function Pt_Flash
     (Mix    : N.Mixture;
      Z      : N.Real_Array;
      T, P   : Real;
      Work   : in out N.Real_Array;
      X, Y   : in out N.Real_Array;
      Result : out N.Flash) return Error
   is
      Count : constant Natural := M.Count (Mix);
      First : constant Natural := Work'First;
      Check : constant Error := Check_Inputs (Mix, Z, T, P, Work, X, Y);
   begin
      Result := (Single, 0.0, 0.0, 0.0, 0);
      if Check.Kind /= Success then
         return Check;
      end if;
      declare
         Mw     : N.Real_Array renames
           Work (First .. First + Mix_Work * Count - 1);
         Lk     : N.Real_Array renames
           Work (First + Mix_Work * Count .. First + 4 * Count - 1);
         Lpl    : N.Real_Array renames
           Work (First + 4 * Count .. First + 5 * Count - 1);
         Lpv    : N.Real_Array renames
           Work (First + 5 * Count .. First + 6 * Count - 1);
         Xs     : N.Real_Array renames X (X'First .. X'First + Count - 1);
         Ys     : N.Real_Array renames Y (Y'First .. Y'First + Count - 1);
         Params : N.Mix_Params;
         Fault  : constant Error := M.Mixture_Params (Mix, Z, T, Mw, Params);
      begin
         if Fault.Kind /= Success then
            return Fault;
         end if;
         for I in 0 .. Count - 1 loop
            declare
               Item : constant N.Scalar_Result :=
                 W.Wilson_Ln_K
                   (Mix.Components (Mix.Components'First + I), T, P);
            begin
               if Item.Kind /= Success then
                  return Item.Fault;
               end if;
               Lk (Lk'First + I) := Item.Value;
            end;
         end loop;
         for It in 1 .. 500 loop
            declare
               Finished : Boolean;
               Fl       : constant Error :=
                 Step
                   (Mix,
                    Z,
                    T,
                    P,
                    M.Reduced (Params, T, P),
                    N.Iteration_Count (It),
                    Mw,
                    Lk,
                    Lpl,
                    Lpv,
                    Xs,
                    Ys,
                    Finished,
                    Result);
            begin
               if Fl.Kind /= Success or else Finished then
                  return Fl;
               end if;
            end;
         end loop;
      end;
      return Failure (No_Convergence, "PT flash exceeded 500 steps");
   end Pt_Flash;

   function Check_Stable_Inputs
     (Count : Natural;
      T, P  : Real;
      Work  : N.Real_Array;
      X, Y  : N.Real_Array) return Error;
   function Check_Stable_Inputs
     (Count : Natural;
      T, P  : Real;
      Work  : N.Real_Array;
      X, Y  : N.Real_Array) return Error
   is
      Ct       : constant Error := E.Check_Positive ("t", T);
      Cp       : constant Error := E.Check_Positive ("p", P);
      Required : constant Natural := Count * (Count + 12);
   begin
      if Ct.Kind /= Success then
         return Ct;
      elsif Cp.Kind /= Success then
         return Cp;
      elsif Work'Length < Required then
         return Invalid ("work", "the slice is too short");
      elsif X'Length < Count then
         return Invalid ("x", "the slice is too short");
      elsif Y'Length < Count then
         return Invalid ("y", "the slice is too short");
      end if;
      return Done;
   end Check_Stable_Inputs;

   --  The feed is stable: a single phase with the feed composition.
   function Stable_Single
     (Mix       : N.Mixture;
      Z         : N.Real_Array;
      T, P      : Real;
      Screen    : in out N.Real_Array;
      Xs, Ys    : in out N.Real_Array;
      Sum_Value : Real;
      Result    : in out N.Flash) return Error;
   function Stable_Single
     (Mix       : N.Mixture;
      Z         : N.Real_Array;
      T, P      : Real;
      Screen    : in out N.Real_Array;
      Xs, Ys    : in out N.Real_Array;
      Sum_Value : Real;
      Result    : in out N.Flash) return Error
   is
      Params : N.Mix_Params;
      Fault  : constant Error :=
        M.Mixture_Params (Mix, Z, T, Screen, Params);
   begin
      if Fault.Kind /= Success then
         return Fault;
      end if;
      declare
         Feed : constant N.Reduced := M.Reduced (Params, T, P);
         Root : constant N.Scalar_Result :=
           Rt.Z_Phase (M.Model (Mix), Feed.A, Feed.B, Stable);
      begin
         if Root.Kind /= Success then
            return Root.Fault;
         end if;
         for I in 0 .. Xs'Length - 1 loop
            Xs (Xs'First + I) := Z (Z'First + I) / Sum_Value;
            Ys (Ys'First + I) := Xs (Xs'First + I);
         end loop;
         Result := (Single, Not_A_Number, Root.Value, Root.Value, 0);
         return Done;
      end;
   end Stable_Single;

   --  Starting point U (log K from Wilson, or the tangent-plane guess in
   --  Step) for the stable flash Newton iteration.
   function Initial_Guess
     (Mix        : N.Mixture;
      Z          : N.Real_Array;
      T, P       : Real;
      Dist_Value : Real;
      Xs         : N.Real_Array;
      Eval       : in out N.Real_Array;
      U, Step    : in out N.Real_Array) return Error;
   function Initial_Guess
     (Mix        : N.Mixture;
      Z          : N.Real_Array;
      T, P       : Real;
      Dist_Value : Real;
      Xs         : N.Real_Array;
      Eval       : in out N.Real_Array;
      U, Step    : in out N.Real_Array) return Error
   is
      Count  : constant Natural := Xs'Length;
      Params : N.Mix_Params;
      Fault  : constant Error := M.Mixture_Params (Mix, Z, T, Eval, Params);
   begin
      if Fault.Kind /= Success then
         return Fault;
      end if;
      declare
         Feed       : constant N.Reduced := M.Reduced (Params, T, P);
         Feed_Root  : constant N.Scalar_Result :=
           Rt.Z_Phase (M.Model (Mix), Feed.A, Feed.B, Stable);
         Trial_Root : N.Scalar_Result := Feed_Root;
         Sign       : Real := 1.0;
         Total      : Real := 0.0;
         Fault2     : Error := Done;
      begin
         if Feed_Root.Kind /= Success then
            return Feed_Root.Fault;
         end if;
         Fault2 := M.Mixture_Params (Mix, Xs, T, Eval, Params);
         if Fault2.Kind /= Success then
            return Fault2;
         end if;
         declare
            Tp : constant N.Reduced := M.Reduced (Params, T, P);
         begin
            Trial_Root := Rt.Z_Phase (M.Model (Mix), Tp.A, Tp.B, Stable);
         end;
         if Trial_Root.Kind /= Success then
            return Trial_Root.Fault;
         end if;
         if Trial_Root.Value < Feed_Root.Value then
            Sign := -1.0;
         end if;
         for V of Z loop
            Total := Total + V;
         end loop;
         for I in 0 .. Count - 1 loop
            declare
               Lk : constant N.Scalar_Result :=
                 W.Wilson_Ln_K
                   (Mix.Components (Mix.Components'First + I), T, P);
            begin
               if Lk.Kind /= Success then
                  return Lk.Fault;
               end if;
               U (U'First + I) := Lk.Value;
            end;
            Step (Step'First + I) :=
              (if Z (Z'First + I) > 0.0
               then
                 Sign
                 * Ops.Ln
                     (Xs (Xs'First + I)
                      * (1.0 - Dist_Value)
                      / (Z (Z'First + I) / Total))
               else 0.0);
         end loop;
      end;
      return Done;
   end Initial_Guess;

   --  Step := R * Scale, where Scale comes from the ratio of R to Prev.
   procedure Scale_Step
     (R, Prev : N.Real_Array; Step : in out N.Real_Array);
   procedure Scale_Step
     (R, Prev : N.Real_Array; Step : in out N.Real_Array)
   is
      Denominator : Real := 0.0;
      Cross       : Real := 0.0;
      Lambda      : Real := 0.0;
      Scale       : Real := 1.0;
   begin
      for I in 0 .. R'Length - 1 loop
         Denominator :=
           Denominator + Prev (Prev'First + I) * Prev (Prev'First + I);
         Cross := Cross + R (R'First + I) * Prev (Prev'First + I);
      end loop;
      if Denominator > 0.0 then
         Lambda := Cross / Denominator;
      end if;
      if Lambda > 0.0 and then Lambda < 1.0 then
         Scale := 1.0 / (1.0 - Lambda);
      end if;
      for I in 0 .. R'Length - 1 loop
         Step (Step'First + I) := R (R'First + I) * Scale;
      end loop;
   end Scale_Step;

   function Pt_Flash_Stable
     (Mix    : N.Mixture;
      Z      : N.Real_Array;
      T, P   : Real;
      Work   : in out N.Real_Array;
      X, Y   : in out N.Real_Array;
      Result : out N.Flash) return Error
   is
      Count : constant Natural := M.Count (Mix);
      Sum   : constant N.Scalar_Result := E.Check_Fractions ("z", Z, Count);
   begin
      Result := (Single, Not_A_Number, 0.0, 0.0, 0);
      if Sum.Kind /= Success then
         return Sum.Fault;
      end if;
      declare
         Check : constant Error :=
           Check_Stable_Inputs (Count, T, P, Work, X, Y);
      begin
         if Check.Kind /= Success then
            return Check;
         end if;
      end;
      declare
         Wf     : constant Natural := Work'First;
         Xs     : N.Real_Array renames X (X'First .. X'First + Count - 1);
         Ys     : N.Real_Array renames Y (Y'First .. Y'First + Count - 1);
         Screen : N.Real_Array renames Work (Wf .. Wf + 6 * Count - 1);
         Dist   : constant N.Scalar_Result :=
           F.Stability_Test (Mix, Z, T, P, Screen, Xs);
      begin
         if Dist.Kind /= Success then
            return Dist.Fault;
         end if;
         if Dist.Value >= 0.0 then
            return
              Stable_Single
                (Mix, Z, T, P, Screen, Xs, Ys, Sum.Value, Result);
         end if;
         declare
            Base   : constant Natural := Wf + Count * Count;
            A      : N.Real_Array renames Work (Wf .. Base - 1);
            U      : N.Real_Array renames Work (Base .. Base + Count - 1);
            R      : N.Real_Array renames
              Work (Base + Count .. Base + 2 * Count - 1);
            Prev   : N.Real_Array renames
              Work (Base + 2 * Count .. Base + 3 * Count - 1);
            Cand   : N.Real_Array renames
              Work (Base + 3 * Count .. Base + 4 * Count - 1);
            Trial  : N.Real_Array renames
              Work (Base + 4 * Count .. Base + 5 * Count - 1);
            Step   : N.Real_Array renames
              Work (Base + 5 * Count .. Base + 6 * Count - 1);
            Eval   : N.Real_Array renames
              Work (Base + 6 * Count .. Base + 12 * Count - 1);
            Tol    : constant Real := Stop;
            Status : N.Flash;

            function Norm (V : N.Real_Array) return Real;
            function Norm (V : N.Real_Array) return Real is
               Big : Real := 0.0;
            begin
               for Item of V loop
                  if abs Item > Big then
                     Big := abs Item;
                  end if;
               end loop;
               return Big;
            end Norm;

            function Evaluate
              (Uv : N.Real_Array; Rv : in out N.Real_Array; St : out N.Flash)
               return Error;
            function Evaluate
              (Uv : N.Real_Array; Rv : in out N.Real_Array; St : out N.Flash)
               return Error
            is
               E0    : constant Natural := Eval'First;
               Mw    : N.Real_Array renames Eval (E0 .. E0 + 3 * Count - 1);
               Kv    : N.Real_Array renames
                 Eval (E0 + 3 * Count .. E0 + 4 * Count - 1);
               Pl    : N.Real_Array renames
                 Eval (E0 + 4 * Count .. E0 + 5 * Count - 1);
               Pv    : N.Real_Array renames
                 Eval (E0 + 5 * Count .. E0 + 6 * Count - 1);
               Zl    : Real;
               Zv    : Real;
               Fault : Error := Done;
            begin
               St := (Two_Phase, 0.0, 0.0, 0.0, 0);
               for I in 0 .. Count - 1 loop
                  Kv (Kv'First + I) := Ops.Exp (Uv (Uv'First + I));
                  if not Ops.Is_Finite (Kv (Kv'First + I)) then
                     return E.Nonfinite;
                  end if;
               end loop;
               declare
                  Vr : constant N.Scalar_Result := RR.Rachford_Rice (Z, Kv);
               begin
                  if Vr.Kind /= Success then
                     return Vr.Fault;
                  end if;
                  Fault := RR.Phase_Compositions (Z, Kv, Vr.Value, Xs, Ys);
                  if Fault.Kind /= Success then
                     return Fault;
                  end if;
                  St.V := Vr.Value;
               end;
               Fault := Side_Root (Mix, Xs, T, P, Mw, Liquid, Zl);
               if Fault.Kind /= Success then
                  return Fault;
               end if;
               Fault := Side_Root (Mix, Ys, T, P, Mw, Vapor, Zv);
               if Fault.Kind /= Success then
                  return Fault;
               end if;
               Fault := F.Ln_Phi (Mix, Xs, T, P, Zl, Mw, Pl);
               if Fault.Kind /= Success then
                  return Fault;
               end if;
               Fault := F.Ln_Phi (Mix, Ys, T, P, Zv, Mw, Pv);
               if Fault.Kind /= Success then
                  return Fault;
               end if;
               for I in 0 .. Count - 1 loop
                  Rv (Rv'First + I) :=
                    Pl (Pl'First + I) - Pv (Pv'First + I) - Uv (Uv'First + I);
                  if not Ops.Is_Finite (Rv (Rv'First + I)) then
                     return E.Nonfinite;
                  end if;
               end loop;
               St.Z_Liquid := Zl;
               St.Z_Vapor := Zv;
               return Done;
            end Evaluate;

            --  Partial-pivot elimination of A (row-major n by n) and B.
            function Solve return Boolean;
            function Solve return Boolean is
               N0 : constant Natural := A'First;
               B0 : constant Natural := Step'First;
               P0 : constant Natural := Prev'First;
            begin
               for I in 0 .. Count - 1 loop
                  declare
                     Row  : Natural := I;
                     Best : Real := abs A (N0 + I * Count + I);
                  begin
                     for Q in I + 1 .. Count - 1 loop
                        if abs A (N0 + Q * Count + I) >= Best then
                           Best := abs A (N0 + Q * Count + I);
                           Row := Q;
                        end if;
                     end loop;
                     for J in 0 .. Count - 1 loop
                        declare
                           Hold : constant Real := A (N0 + I * Count + J);
                        begin
                           A (N0 + I * Count + J) := A (N0 + Row * Count + J);
                           A (N0 + Row * Count + J) := Hold;
                        end;
                     end loop;
                     declare
                        Hold : constant Real := Step (B0 + I);
                     begin
                        Step (B0 + I) := Step (B0 + Row);
                        Step (B0 + Row) := Hold;
                     end;
                  end;
                  for J in 0 .. Count - 1 loop
                     Prev (P0 + J) := A (N0 + I * Count + J);
                  end loop;
                  declare
                     Diagonal : constant Real := Prev (P0 + I);
                     Rhs      : constant Real := Step (B0 + I);
                  begin
                     if Diagonal = 0.0 or else not Ops.Is_Finite (Diagonal)
                     then
                        return False;
                     end if;
                     for Q in I + 1 .. Count - 1 loop
                        declare
                           Ratio : constant Real :=
                             A (N0 + Q * Count + I) / Diagonal;
                        begin
                           for J in I .. Count - 1 loop
                              A (N0 + Q * Count + J) :=
                                A (N0 + Q * Count + J) - Ratio * Prev (P0 + J);
                           end loop;
                           Step (B0 + Q) := Step (B0 + Q) - Ratio * Rhs;
                        end;
                     end loop;
                  end;
               end loop;
               for I in reverse 0 .. Count - 1 loop
                  declare
                     Tail : Real := 0.0;
                     V    : Real;
                  begin
                     for J in I + 1 .. Count - 1 loop
                        Tail := Tail + A (N0 + I * Count + J) * Step (B0 + J);
                     end loop;
                     V := (Step (B0 + I) - Tail) / A (N0 + I * Count + I);
                     if not Ops.Is_Finite (V) then
                        return False;
                     end if;
                     Step (B0 + I) := V;
                  end;
               end loop;
               return True;
            end Solve;

            --  Newton step from forward-difference Jacobian; keeps Step when
            --  an evaluation fails.
            procedure Newton;
            procedure Newton is
               Valid : Boolean := True;
               St    : N.Flash;
            begin
               for J in 0 .. Count - 1 loop
                  for I in 0 .. Count - 1 loop
                     Cand (Cand'First + I) := U (U'First + I);
                  end loop;
                  declare
                     H : constant Real :=
                       Ops.Sqrt (Ops.Epsilon) * (1.0 + abs U (U'First + J));
                  begin
                     Cand (Cand'First + J) := Cand (Cand'First + J) + H;
                     if Evaluate (Cand, Trial, St).Kind /= Success then
                        Valid := False;
                        exit;
                     end if;
                     for I in 0 .. Count - 1 loop
                        A (A'First + I * Count + J) :=
                          (Trial (Trial'First + I) - R (R'First + I)) / H;
                     end loop;
                  end;
               end loop;
               if Valid then
                  for I in 0 .. Count - 1 loop
                     Step (Step'First + I) := -R (R'First + I);
                  end loop;
                  if not Solve then
                     for I in 0 .. Count - 1 loop
                        Step (Step'First + I) := R (R'First + I);
                     end loop;
                  end if;
               end if;
            end Newton;

            --  Damped line search along Step, then along R.
            function Search return Error;
            function Search return Error is
               Size     : constant Real := Norm (R);
               Accepted : Boolean := False;
               St       : N.Flash;
            begin
               for Accelerated in reverse Boolean loop
                  declare
                     Damping : Real := 1.0;
                  begin
                     while Damping >= Ops.Epsilon loop
                        for I in 0 .. Count - 1 loop
                           Cand (Cand'First + I) :=
                             U (U'First + I)
                             + Damping
                               * (if Accelerated
                                  then Step (Step'First + I)
                                  else R (R'First + I));
                        end loop;
                        if Evaluate (Cand, Trial, St).Kind = Success
                          and then Norm (Trial) < Size
                          and then St.V > 0.0
                          and then St.V < 1.0
                        then
                           for I in 0 .. Count - 1 loop
                              U (U'First + I) := Cand (Cand'First + I);
                           end loop;
                           Accepted := True;
                           exit;
                        end if;
                        Damping := Damping / 2.0;
                     end loop;
                  end;
                  exit when Accepted;
               end loop;
               if not Accepted then
                  return
                    Failure
                      (No_Convergence, "stable flash line search failed");
               end if;
               return Done;
            end Search;

            Fault : Error :=
              Initial_Guess (Mix, Z, T, P, Dist.Value, Xs, Eval, U, Step);
         begin
            if Fault.Kind /= Success then
               return Fault;
            end if;
            if not (Evaluate (U, R, Status).Kind = Success
                    and then Status.V > 0.0
                    and then Status.V < 1.0)
            then
               for I in 0 .. Count - 1 loop
                  U (U'First + I) := Step (Step'First + I);
               end loop;
            end if;
            for I in 0 .. Count - 1 loop
               Prev (Prev'First + I) := 0.0;
            end loop;
            for Iteration in 1 .. 500 loop
               Fault := Evaluate (U, R, Status);
               if Fault.Kind /= Success then
                  return Fault;
               end if;
               declare
                  Size : constant Real := Norm (R);
               begin
                  if Size <= Tol
                    and then Status.V > 0.0
                    and then Status.V < 1.0
                  then
                     Status.Iterations := N.Iteration_Count (Iteration);
                     Result := Status;
                     return Done;
                  end if;
                  Scale_Step (R, Prev, Step);
                  if Size < Ops.Sqrt (Ops.Sqrt (Ops.Epsilon)) then
                     Newton;
                  end if;
                  for I in 0 .. Count - 1 loop
                     Prev (Prev'First + I) := R (R'First + I);
                  end loop;
                  Fault := Search;
                  if Fault.Kind /= Success then
                     return Fault;
                  end if;
               end;
            end loop;
            return
              Failure (No_Convergence, "stable PT flash exceeded 500 steps");
         end;
      end;
   end Pt_Flash_Stable;
end Ricemath_Cubic_Eos.Flash;
