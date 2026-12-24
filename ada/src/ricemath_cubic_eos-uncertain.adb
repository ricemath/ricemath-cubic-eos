with Ricemath_Cubic_Eos.Float_Ops;

package body Ricemath_Cubic_Eos.Uncertain
  with SPARK_Mode => Off
is
   package Ops is new Float_Ops (Real);
   subtype Vector is N.Real_Array (1 .. 5);
   Names     : constant array (1 .. 5) of String (1 .. 5) :=
     ["tc   ", "pc   ", "omega", "t    ", "p    "];
   Name_Last : constant array (1 .. 5) of Positive := [2, 2, 5, 1, 1];

   function Failed (Fault : Error) return Result;
   function Failed (Fault : Error) return Result
   is (case Fault.Kind is
         when Success        => raise Program_Error,
         when Invalid_Input  =>
           (Invalid_Input, 0, Fault.Name_Length, Fault.Reason_Length, Fault),
         when No_Value       =>
           (No_Value, 0, Fault.Name_Length, Fault.Reason_Length, Fault),
         when No_Convergence =>
           (No_Convergence, 0, Fault.Name_Length, Fault.Reason_Length, Fault));

   function Bad_Dev (U : Real) return Boolean;
   function Bad_Dev (U : Real) return Boolean
   is (not Ops.Is_Finite (U) or else U < 0.0);

   --  Propagation shared by the three functions. X, U: inputs and
   --  deviations (first Count entries); G: gradient of the formula.
   function Propagate
     (Count : Positive;
      Nom   : Real;
      X, U  : Vector;
      G     : Vector;
      Corr  : N.Real_Array) return Result;
   function Propagate
     (Count : Positive;
      Nom   : Real;
      X, U  : Vector;
      G     : Vector;
      Corr  : N.Real_Array) return Result
   is
      Sum  : Real := 0.0;
      Near : Natural := 0;
   begin
      if Corr'Length /= 0 and then Corr'Length /= Count * Count then
         return
           Failed
             (Invalid
                ("corr", "must be empty or hold an n by n row-major matrix"));
      end if;
      for I in 1 .. Count loop
         for J in 1 .. Count loop
            declare
               R : constant Real :=
                 (if Corr'Length = 0
                  then (if I = J then 1.0 else 0.0)
                  else Corr (Corr'First + (I - 1) * Count + (J - 1)));
            begin
               Sum := Sum + G (I) * G (J) * R * U (I) * U (J);
            end;
         end loop;
      end loop;
      for I in 1 .. Count loop
         declare
            Lo           : constant Real := X (I) - 2.0 * U (I);
            Hi           : constant Real := X (I) + 2.0 * U (I);
            Out_Of_Range : constant Boolean :=
              (if I = 3 then Lo < -1.0 or else Hi > 3.0 else Lo <= 0.0);
         begin
            if Near = 0 and then U (I) > 0.0 and then Out_Of_Range then
               Near := I;
            end if;
         end;
      end loop;
      declare
         Sd : constant Real := Ops.Sqrt (Real'Max (Sum, 0.0));
      begin
         if not Ops.Is_Finite (Sd) then
            return
              Failed (Failure (No_Value, "std_dev or gradient is not finite"));
         end if;
         if Near = 0 then
            return (Success, Count, 0, 0, Nom, Sd, G (1 .. Count), Normal, "");
         end if;
         return
           (Success,
            Count,
            Name_Last (Near),
            0,
            Nom,
            Sd,
            G (1 .. Count),
            Near_Limit,
            Names (Near) (1 .. Name_Last (Near)));
      end;
   end Propagate;

   function Compute
     (Which : Positive;
      Comp  : Measured_Component;
      T, P  : Measured;
      Corr  : N.Real_Array) return Result;
   function Compute
     (Which : Positive;
      Comp  : Measured_Component;
      T, P  : Measured;
      Corr  : N.Real_Array) return Result
   is
      Count      : constant Positive := (if Which = 3 then 4 else 5);
      X          : constant Vector :=
        [Comp.Tc.Value, Comp.Pc.Value, Comp.Omega.Value, T.Value, P.Value];
      U          : constant Vector :=
        [Comp.Tc.Std_Dev,
         Comp.Pc.Std_Dev,
         Comp.Omega.Std_Dev,
         T.Std_Dev,
         P.Std_Dev];
      Plain_Comp : constant N.Component := (X (1), X (2), X (3));
   begin
      for I in 1 .. Count loop
         if Bad_Dev (U (I)) then
            return
              Failed
                (Invalid
                   ("std_dev",
                    "of input "
                    & Names (I) (1 .. Name_Last (I))
                    & " must be finite and >= 0"));
         end if;
      end loop;
      declare
         Plain : constant N.Scalar_Result :=
           (case Which is
              when 1      => W.Wilson_K (Plain_Comp, X (4), X (5)),
              when 2      => W.Wilson_Ln_K (Plain_Comp, X (4), X (5)),
              when others => W.Wilson_Pressure (Plain_Comp, X (4)));
      begin
         if Plain.Kind /= Success then
            return Failed (Plain.Fault);
         end if;
         declare
            F    : constant Real :=
              Ops.From_F64 (5.373 * (1.0 + Ops.To_F64 (X (3))));
            Rise : constant Real := 5.373 * (1.0 - X (1) / X (4));
            --  d(e)/d(input) for Tc, omega, T where e = F (1 - Tc / T).
            De   : constant Vector :=
              [-F / X (4), 0.0, Rise, F * X (1) / (X (4) * X (4)), 0.0];
            G    : Vector := [others => 0.0];
         begin
            case Which is
               when 2      =>
                  G := De;
                  G (2) := 1.0 / X (2);
                  G (5) := -1.0 / X (5);

               when others =>
                  for I in 1 .. 4 loop
                     G (I) := Plain.Value * De (I);
                  end loop;
                  G (2) := Plain.Value / X (2);
                  if Which = 1 then
                     G (5) := -Plain.Value / X (5);
                  end if;
            end case;
            return Propagate (Count, Plain.Value, X, U, G, Corr);
         end;
      end;
   end Compute;

   function Wilson_K
     (Comp : Measured_Component;
      T, P : Measured;
      Corr : N.Real_Array := No_Correlation) return Result
   is (Compute (1, Comp, T, P, Corr));

   function Wilson_Ln_K
     (Comp : Measured_Component;
      T, P : Measured;
      Corr : N.Real_Array := No_Correlation) return Result
   is (Compute (2, Comp, T, P, Corr));

   function Wilson_Pressure
     (Comp : Measured_Component;
      T    : Measured;
      Corr : N.Real_Array := No_Correlation) return Result
   is (Compute (3, Comp, T, Exact (1.0), Corr));

   function Image (R : Result) return String is
   begin
      if R.Kind /= Success then
         return
           (case R.Kind is
              when Invalid_Input  => "invalid_input: " & R.Fault.Name,
              when No_Value       => "no_value",
              when No_Convergence => "no_convergence",
              when Success        => "");
      end if;
      declare
         Base : constant String :=
           Real'Image (R.Value) & " +/-" & Real'Image (R.Std_Dev);
      begin
         return
           (if R.Note = Near_Limit
            then Base & "; near_limit: " & R.Input
            else Base);
      end;
   end Image;
end Ricemath_Cubic_Eos.Uncertain;
