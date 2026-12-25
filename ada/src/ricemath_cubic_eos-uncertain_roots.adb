with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Cubic_Eos.Float_Ops;

package body Ricemath_Cubic_Eos.Uncertain_Roots
  with SPARK_Mode => Off
is
   package Ops is new Float_Ops (Real);
   package LF renames Ada.Numerics.Long_Elementary_Functions;

   subtype Count_Range is Positive range 1 .. 3;
   type Vec is array (Count_Range) of Long_Float;
   type Names_Array is array (Count_Range) of Character;

   function Failed (Fault : Error) return Result;
   function Failed (Fault : Error) return Result
   is (case Fault.Kind is
         when Success        => raise Program_Error,
         when Invalid_Input  =>
           (Invalid_Input,
            0,
            Fault.Name_Length,
            Fault.Reason_Length,
            False,
            Fault),
         when No_Value       =>
           (No_Value, 0, Fault.Name_Length, Fault.Reason_Length, False, Fault),
         when No_Convergence =>
           (No_Convergence,
            0,
            Fault.Name_Length,
            Fault.Reason_Length,
            False,
            Fault));

   function Unavailable (Why : String) return Result;
   function Unavailable (Why : String) return Result is
      F : constant Error := Failure (No_Value, Why);
   begin
      return (No_Value, 0, F.Name_Length, F.Reason_Length, True, F);
   end Unavailable;

   function Std_Of
     (Count : Positive; G, Sd : Vec; Corr : N.Real_Array) return Long_Float;
   function Std_Of
     (Count : Positive; G, Sd : Vec; Corr : N.Real_Array) return Long_Float
   is
      Sum : Long_Float := 0.0;
   begin
      for I in 1 .. Count loop
         for J in 1 .. Count loop
            Sum :=
              Sum
              + G (I)
                * G (J)
                * Sd (I)
                * Sd (J)
                * (if Corr'Length = 0
                   then (if I = J then 1.0 else 0.0)
                   else
                     Ops.To_F64
                       (Corr (Corr'First + (I - 1) * Count + (J - 1))));
         end loop;
      end loop;
      return (if Sum > 0.0 then LF.Sqrt (Sum) else 0.0);
   end Std_Of;

   --  Check the deviations and the correlation size; Success when valid.
   function Check
     (Count : Positive; Sd : Vec; Names : Names_Array; Corr : N.Real_Array)
      return Error;
   function Check
     (Count : Positive; Sd : Vec; Names : Names_Array; Corr : N.Real_Array)
      return Error is
   begin
      for I in 1 .. Count loop
         if not Ops.Is_Finite (Ops.From_F64 (Sd (I))) or else Sd (I) < 0.0 then
            return
              Invalid
                ("std_dev",
                 "of input " & Names (I) & " must be finite and >= 0");
         end if;
      end loop;
      if Corr'Length /= 0 and then Corr'Length /= Count * Count then
         return
           Invalid
             ("corr", "must be empty or hold an n by n row-major matrix");
      end if;
      return
        (Kind => Success, Name_Length => 0, Reason_Length => 0, Reason => "");
   end Check;

   --  Assemble a result from the value, gradient and limits.
   function Finish
     (Value    : Real;
      Count    : Positive;
      G, X, Sd : Vec;
      Names    : Names_Array;
      Low      : Vec;
      Corr     : N.Real_Array) return Result;
   function Finish
     (Value    : Real;
      Count    : Positive;
      G, X, Sd : Vec;
      Names    : Names_Array;
      Low      : Vec;
      Corr     : N.Real_Array) return Result
   is
      Std  : constant Long_Float := Std_Of (Count, G, Sd, Corr);
      Near : Natural := 0;
      Grad : N.Real_Array (1 .. Count);
   begin
      if not Ops.Is_Finite (Ops.From_F64 (Std)) then
         return
           Failed (Failure (No_Value, "std_dev or gradient is not finite"));
      end if;
      for I in 1 .. Count loop
         Grad (I) := Ops.From_F64 (G (I));
         if Near = 0
           and then Sd (I) > 0.0
           and then X (I) - 2.0 * Sd (I) <= Low (I)
         then
            Near := I;
         end if;
      end loop;
      if Near = 0 then
         return
           (Success,
            Count,
            0,
            0,
            False,
            Value,
            Ops.From_F64 (Std),
            Grad,
            Normal,
            "");
      end if;
      declare
         Nm : constant String := [1 => Names (Near)];
      begin
         return
           (Success,
            Count,
            1,
            0,
            False,
            Value,
            Ops.From_F64 (Std),
            Grad,
            Near_Limit,
            Nm);
      end;
   end Finish;

   --  Plain selected root at (A, B). On success the result holds the root in
   --  Value and its identity (root number and count) in Gradient (1).
   --  Idx = 0 selects by Choice; otherwise root number Idx.
   function Select_Root
     (Model : Family; A, B : Long_Float; Idx : Natural; Choice : Phase)
      return Result;
   function Select_Root
     (Model : Family; A, B : Long_Float; Idx : Natural; Choice : Phase)
      return Result
   is
      Rts  : N.Roots;
      Err  : constant Error :=
        R.Z_Roots (Model, Ops.From_F64 (A), Ops.From_F64 (B), Rts);
      Pick : constant Natural := Idx;
   begin
      if Err.Kind /= Success then
         return Failed (Err);
      end if;
      if Pick /= 0 then
         if Pick > Rts.Count then
            return Failed (Failure (No_Value, "no such root"));
         end if;
         return
           (Success,
            1,
            0,
            0,
            False,
            Rts.Z (Pick),
            0.0,
            [Real (Pick * 4 + Rts.Count)],
            Normal,
            "");
      end if;
      declare
         P  : constant N.Scalar_Result :=
           R.Z_Phase (Model, Ops.From_F64 (A), Ops.From_F64 (B), Choice);
         Id : Natural := 0;
      begin
         if P.Kind /= Success then
            return Failed (P.Fault);
         end if;
         for I in 1 .. Rts.Count loop
            if Rts.Z (I) = P.Value then
               Id := I * 4 + Rts.Count;
            end if;
         end loop;
         return
           (Success, 1, 0, 0, False, P.Value, 0.0, [Real (Id)], Normal, "");
      end;
   end Select_Root;

   function Core
     (Model  : Family;
      A, B   : Measured;
      Idx    : Natural;
      Choice : Phase;
      Corr   : N.Real_Array) return Result;
   function Core
     (Model  : Family;
      A, B   : Measured;
      Idx    : Natural;
      Choice : Phase;
      Corr   : N.Real_Array) return Result
   is
      Names : constant Names_Array := ['a', 'b', ' '];
      X     : constant Vec :=
        [Ops.To_F64 (A.Value), Ops.To_F64 (B.Value), 0.0];
      Sd    : constant Vec :=
        [Ops.To_F64 (A.Std_Dev), Ops.To_F64 (B.Std_Dev), 0.0];
      Bad   : constant Error := Check (2, Sd, Names, Corr);
      Sel   : constant Result :=
        Select_Root (Model, X (1), X (2), Idx, Choice);
   begin
      if Bad.Kind /= Success then
         return Failed (Bad);
      end if;
      if Sel.Kind /= Success then
         return Sel;
      end if;
      declare
         Z     : constant Real := Sel.Value;
         Ident : constant Real := Sel.Gradient (1);
         D     : constant E.Delta_Pair := E.Deltas (Model);
         D1    : constant Long_Float := Ops.To_F64 (D.D1);
         D2    : constant Long_Float := Ops.To_F64 (D.D2);
         U     : constant Long_Float := D1 + D2;
         W     : constant Long_Float := D1 * D2;
         Zv    : constant Long_Float := Ops.To_F64 (Z);
         C2    : constant Long_Float := (U - 1.0) * X (2) - 1.0;
         C1    : constant Long_Float :=
           (X (1) + W * X (2) * X (2)) - U * X (2) * (X (2) + 1.0);
         Fz    : constant Long_Float := (3.0 * Zv + 2.0 * C2) * Zv + C1;
         Scale : constant Long_Float :=
           3.0 * Zv * Zv + 2.0 * abs C2 * abs Zv + abs C1;
         Fa    : constant Long_Float := Zv - X (2);
         Fb    : constant Long_Float :=
           (U - 1.0)
           * Zv
           * Zv
           + (2.0 * W * X (2) - U * (2.0 * X (2) + 1.0)) * Zv
           - (X (1) + W * (3.0 * X (2) * X (2) + 2.0 * X (2)));
         Exact : constant Boolean := Sd (1) = 0.0 and then Sd (2) = 0.0;
         G     : Vec := [0.0, 0.0, 0.0];
      begin
         if not Ops.Is_Finite (Ops.From_F64 (Fz))
           or else abs Fz <= 1.0e-12 * Scale
         then
            if Exact and then Idx /= 0 then
               return
                 (Success, 2, 0, 0, False, Z, 0.0, [0.0, 0.0], Normal, "");
            end if;
            return Unavailable ("the root is a double root: no finite slope");
         end if;
         G (1) := -Fa / Fz;
         G (2) := -Fb / Fz;
         --  Identity change within 2 standard deviations (corner test).
         for Da in -1 .. 1 loop
            for Db in -1 .. 1 loop
               if (Da /= 0 or else Db /= 0)
                 and then (Da = 0 or else Sd (1) > 0.0)
                 and then (Db = 0 or else Sd (2) > 0.0)
               then
                  declare
                     Ea : constant Long_Float :=
                       X (1) + 2.0 * Long_Float (Da) * Sd (1);
                     Eb : constant Long_Float :=
                       X (2) + 2.0 * Long_Float (Db) * Sd (2);
                  begin
                     if Ea >= 0.0 and then Eb > 0.0 then
                        declare
                           S2 : constant Result :=
                             Select_Root (Model, Ea, Eb, Idx, Choice);
                        begin
                           if S2.Kind = Success
                             and then S2.Gradient (1) /= Ident
                           then
                              return
                                Unavailable
                                  ("the root changes within 2 standard "
                                   & "deviations");
                           end if;
                        end;
                     end if;
                  end;
               end if;
            end loop;
         end loop;
         return Finish (Z, 2, G, X, Sd, Names, [0.0, 0.0, 0.0], Corr);
      end;
   end Core;

   function Z_Roots
     (Model : Family;
      A, B  : Measured;
      Index : Positive;
      Corr  : N.Real_Array := No_Correlation) return Result
   is (Core (Model, A, B, Index, Stable, Corr));

   function Z_Phase
     (Model  : Family;
      A, B   : Measured;
      Choice : Phase;
      Corr   : N.Real_Array := No_Correlation) return Result
   is (Core (Model, A, B, 0, Choice, Corr));

   function Ln_Phi_Shift
     (C, T, P : Measured; Corr : N.Real_Array := No_Correlation) return Result
   is
      Names : constant Names_Array := ['c', 't', 'p'];
      X     : constant Vec :=
        [Ops.To_F64 (C.Value), Ops.To_F64 (T.Value), Ops.To_F64 (P.Value)];
      Sd    : constant Vec :=
        [Ops.To_F64 (C.Std_Dev),
         Ops.To_F64 (T.Std_Dev),
         Ops.To_F64 (P.Std_Dev)];
      Bad   : constant Error := Check (3, Sd, Names, Corr);
      Plain : constant N.Scalar_Result :=
        V.Ln_Phi_Shift (C.Value, T.Value, P.Value);
   begin
      if Bad.Kind /= Success then
         return Failed (Bad);
      end if;
      if Plain.Kind /= Success then
         return Failed (Plain.Fault);
      end if;
      declare
         Rg : constant Long_Float := N.Gas_Constant_64;
         G  : constant Vec :=
           [-X (3) / (Rg * X (2)),
            X (1) * X (3) / (Rg * X (2) * X (2)),
            -X (1) / (Rg * X (2))];
      begin
         return
           Finish
             (Plain.Value,
              3,
              G,
              X,
              Sd,
              Names,
              [Long_Float'First, 0.0, 0.0],
              Corr);
      end;
   end Ln_Phi_Shift;

   function Image (Item : Result) return String is
   begin
      if Item.Kind /= Success then
         if Item.Unavailable then
            return "unavailable";
         end if;
         return
           (case Item.Kind is
              when Invalid_Input  => "invalid_input: " & Item.Fault.Name,
              when No_Value       => "no_value",
              when No_Convergence => "no_convergence",
              when Success        => "");
      end if;
      declare
         Base : constant String :=
           Real'Image (Item.Value) & " +/-" & Real'Image (Item.Std_Dev);
      begin
         return
           (if Item.Note = Near_Limit
            then Base & "; near_limit: " & Item.Input
            else Base);
      end;
   end Image;
end Ricemath_Cubic_Eos.Uncertain_Roots;
