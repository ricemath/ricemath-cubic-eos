with Ada.Text_IO;
with Ricemath_Cubic_Eos;
with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Uncertain_Eos;

--  Prints the measured forms of M_Factor, Alpha and Pure_A for fixed cases;
--  the Rust test tests/ada_uncertain_eos.rs compares them with the Rust core.
procedure Uncertain_Eos_Main is
   use Ricemath_Cubic_Eos;
   package E is new Eos (Long_Float, Float_64);
   package UE is new Uncertain_Eos (Long_Float, Float_64, E);
   use UE;

   procedure Show (Label : String; R : Result);
   procedure Show (Label : String; R : Result) is
   begin
      Ada.Text_IO.Put (Label);
      if R.Kind = Success then
         Ada.Text_IO.Put (" ok " & Long_Float'Image (R.Value));
         Ada.Text_IO.Put (" " & Long_Float'Image (R.Std_Dev));
         for G of R.Gradient loop
            Ada.Text_IO.Put (" " & Long_Float'Image (G));
         end loop;
         Ada.Text_IO.Put
           (" " & (if R.Note = Near_Limit then "near_limit:" & R.Input
                   else "normal"));
      elsif R.Unavailable then
         Ada.Text_IO.Put (" unavailable");
      else
         Ada.Text_IO.Put (" " & Image (R));
      end if;
      Ada.Text_IO.New_Line;
   end Show;

   Comp  : constant Float_64.Component := (190.564, 4.5992e6, 0.01142);
   MComp : constant Measured_Component :=
     (Tc    => (190.564, 0.5),
      Pc    => (4.5992e6, 1.0e4),
      Omega => (0.01142, 0.002));
   Corr2 : constant Float_64.Real_Array := [1.0, 0.5, 0.5, 1.0];
   Corr4 : constant Float_64.Real_Array :=
     [1.0, 0.3, 0.0, 0.0,
      0.3, 1.0, 0.0, 0.0,
      0.0, 0.0, 1.0, 0.0,
      0.0, 0.0, 0.0, 1.0];
   Corr3 : constant Float_64.Real_Array :=
     [1.0, 0.3, 0.0, 0.3, 1.0, 0.0, 0.0, 0.0, 1.0];
   PM    : constant Float_64.Scalar_Result := E.M_Factor (Srk, 0.2);
   PA    : constant Float_64.Scalar_Result := E.Alpha (Pr, 0.2, 0.8);
   PP    : constant Float_64.Scalar_Result := E.Pure_A (Srk, Comp, 133.0);
   RM    : constant Result := M_Factor (Srk, (0.2, 0.01));
   RA    : constant Result := Alpha (Pr, (0.2, 0.01), (0.8, 0.01));
   RP    : constant Result := Pure_A (Srk, MComp, (133.0, 1.0));
   PD    : constant Float_64.Scalar_Result := E.Pure_Da_Dt (Srk, Comp, 133.0);
   PB    : constant Float_64.Scalar_Result := E.Pure_B (Srk, Comp);
   RD    : constant Result := Pure_Da_Dt (Srk, MComp, (133.0, 1.0));
   RB    : constant Result := Pure_B (Srk, MComp);
   Edge  : constant Measured_Component :=
     (Tc => (190.564, 0.5), Pc => (4.5992e6, 1.0e4), Omega => (2.9, 0.1));
   Seam  : constant Measured_Component :=
     (Tc => (190.564, 0.5), Pc => (4.5992e6, 1.0e4), Omega => (0.491, 0.01));
begin
   Show ("m_srk", RM);
   Show ("m_pr78_seam", M_Factor (Pr78, (0.491, 1.0e-9)));
   Show ("m_pr78_wide", M_Factor (Pr78, (0.491, 0.01)));
   Show ("m_edge", M_Factor (Srk, (2.9, 0.1)));
   Show ("alpha_pr", RA);
   Show ("alpha_corr", Alpha (Pr, (0.2, 0.01), (0.8, 0.01), Corr2));
   Show ("alpha_edge", Alpha (Pr, (0.2, 0.01), (1.0, 0.6)));
   Show ("pure_a_srk", RP);
   Show ("pure_a_corr", Pure_A (Srk, MComp, (133.0, 1.0), Corr4));
   Show ("pure_da_dt_srk", RD);
   Show ("pure_da_dt_corr", Pure_Da_Dt (Srk, MComp, (133.0, 1.0), Corr4));
   Show ("pure_da_dt_seam", Pure_Da_Dt (Pr78, Seam, (133.0, 1.0)));
   Show ("pure_da_dt_edge", Pure_Da_Dt (Srk, Edge, (133.0, 1.0)));
   Show ("pure_b_srk", RB);
   Show ("pure_b_corr", Pure_B (Srk, MComp, Corr3));
   Show ("pure_b_edge", Pure_B (Srk, Edge));
   Show ("bad_dev", M_Factor (Srk, (0.2, -1.0)));
   Show ("bad_plain", M_Factor (Srk, (7.0, 0.1)));
   Ada.Text_IO.Put_Line
     ("same_value "
      & Boolean'Image
          (RM.Value = PM.Value and then RA.Value = PA.Value
           and then RP.Value = PP.Value and then RD.Value = PD.Value
           and then RB.Value = PB.Value));
end Uncertain_Eos_Main;
