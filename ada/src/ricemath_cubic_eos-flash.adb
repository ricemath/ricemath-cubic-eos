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
end Ricemath_Cubic_Eos.Flash;
