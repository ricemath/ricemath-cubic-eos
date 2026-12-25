with Ada.Text_IO;
with Ricemath_Cubic_Eos;
with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Alpha;
with Ricemath_Cubic_Eos.Uncertain_Alpha;

--  Prints the measured forms of Alpha_Derivs and Pure_A_Derivs for fixed
--  cases, one line per output.

procedure Uncertain_Alpha_Main is
   package N is new Ricemath_Cubic_Eos.Numerics (Long_Float);
   package E is new Ricemath_Cubic_Eos.Eos (Long_Float, N);
   package A is new Ricemath_Cubic_Eos.Alpha (Long_Float, N);
   package UA is new Ricemath_Cubic_Eos.Uncertain_Alpha (Long_Float, N, E, A);
   use UA;
   use Ricemath_Cubic_Eos;

   procedure Show (Label : String; Item : Result);
   procedure Show (Label : String; Item : Result) is
   begin
      Ada.Text_IO.Put (Label);
      if Item.Kind = Success then
         Ada.Text_IO.Put (" ok " & Long_Float'Image (Item.Value));
         Ada.Text_IO.Put (" " & Long_Float'Image (Item.Std_Dev));
         for G of Item.Gradient loop
            Ada.Text_IO.Put (" " & Long_Float'Image (G));
         end loop;
         Ada.Text_IO.Put
           (" "
            & (if Item.Note = Near_Limit
               then "near_limit:" & Item.Input
               else "normal"));
      else
         Ada.Text_IO.Put (" " & Image (Item));
      end if;
      Ada.Text_IO.New_Line;
   end Show;

   procedure Three (Label : String; Form : A.Alpha_Form; Tc, T : Measured;
                    Corr : N.Real_Array := No_Correlation);
   procedure Three (Label : String; Form : A.Alpha_Form; Tc, T : Measured;
                    Corr : N.Real_Array := No_Correlation) is
   begin
      Show (Label & "_v", Alpha_Derivs (Form, Tc, T, Value_Output, Corr));
      Show (Label & "_d1", Alpha_Derivs (Form, Tc, T, D1_Output, Corr));
      Show (Label & "_d2", Alpha_Derivs (Form, Tc, T, D2_Output, Corr));
   end Three;

   procedure Pure (Label : String; Model : Family; Form : A.Alpha_Form;
                   Comp : Measured_Component; T : Measured;
                   Corr : N.Real_Array := No_Correlation);
   procedure Pure (Label : String; Model : Family; Form : A.Alpha_Form;
                   Comp : Measured_Component; T : Measured;
                   Corr : N.Real_Array := No_Correlation) is
   begin
      Show (Label & "_v",
            Pure_A_Derivs (Model, Comp, T, Form, Value_Output, Corr));
      Show (Label & "_d1",
            Pure_A_Derivs (Model, Comp, T, Form, D1_Output, Corr));
      Show (Label & "_d2",
            Pure_A_Derivs (Model, Comp, T, Form, D2_Output, Corr));
   end Pure;

   Rk  : constant A.Alpha_Form := (Kind => A.Rk_1949, others => 0.0);
   Twu : constant A.Alpha_Form := (A.Twu, 0.9, 0.85, 2.0);
   Mc  : constant A.Alpha_Form := (A.Mathias_Copeman, 0.8, -0.2, 0.5);
   Comp : constant Measured_Component :=
     ((190.564, 0.5), (4.5992e6, 1.0e4), (0.01142, 0.002));
   Corr2 : constant N.Real_Array := [1.0, 0.5, 0.5, 1.0];
   Corr4 : constant N.Real_Array :=
     [1.0, 0.3, 0.0, 0.0,
      0.3, 1.0, 0.0, 0.0,
      0.0, 0.0, 1.0, 0.0,
      0.0, 0.0, 0.0, 1.0];
begin
   Three ("rk", Rk, (190.0, 0.5), (150.0, 1.0));
   Three ("rk_corr", Rk, (190.0, 0.5), (150.0, 1.0), Corr2);
   Three ("twu", Twu, (190.0, 0.5), (150.0, 1.0));
   Three ("mc", Mc, (190.0, 0.5), (150.0, 1.0));
   Three ("mc_seam", Mc, (190.0, 0.0), (190.0, 0.001));
   Three ("mc_seam_wide", Mc, (190.0, 0.5), (190.0, 1.0));
   Three ("rk_edge", Rk, (190.0, 0.5), (1.0, 0.6));
   Three ("rk_bad_dev", Rk, (190.0, -0.5), (150.0, 1.0));
   Pure ("pure_rk", Srk, Rk, Comp, (133.0, 1.0));
   Pure ("pure_twu_corr", Pr, Twu, Comp, (133.0, 1.0), Corr4);
   Pure
     ("pure_mc_seam",
      Srk,
      Mc,
      ((190.0, 0.0), (4.5992e6, 1.0e4), (0.0114, 0.0)),
      (190.0, 0.001));
end Uncertain_Alpha_Main;
