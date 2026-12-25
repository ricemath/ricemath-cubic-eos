with Ada.Text_IO;
with Ricemath_Cubic_Eos;
with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Roots;
with Ricemath_Cubic_Eos.Volume;
with Ricemath_Cubic_Eos.Uncertain_Roots;

--  Prints the measured forms of Z_Roots, Z_Phase and Ln_Phi_Shift for fixed
--  cases, with the plain value beside each.

procedure Uncertain_Roots_Main is
   package N is new Ricemath_Cubic_Eos.Numerics (Long_Float);
   package E is new Ricemath_Cubic_Eos.Eos (Long_Float, N);
   package Z is new Ricemath_Cubic_Eos.Roots (Long_Float, N);
   package V is new Ricemath_Cubic_Eos.Volume (Long_Float, N);
   package UR is new
     Ricemath_Cubic_Eos.Uncertain_Roots (Long_Float, N, E, Z, V);
   use UR;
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

   Corr2 : constant N.Real_Array := [1.0, 0.5, 0.5, 1.0];
begin
   Show ("z_roots", Z_Roots (Pr, (0.3, 0.001), (0.03, 0.0005), 1));
   Show ("z_roots_corr", Z_Roots (Pr, (0.3, 0.001), (0.03, 0.0005), 1, Corr2));
   Show ("z_roots_exact", Z_Roots (Pr, (0.0, 0.0), (0.125, 0.0), 1));
   Show ("z_phase", Z_Phase (Pr, (0.3, 0.001), (0.03, 0.0005), Stable));
   Show ("z_phase_near", Z_Phase (Pr, (0.3, 0.2), (0.03, 0.0005), Stable));
   Show
     ("ln_phi_shift",
      Ln_Phi_Shift ((1.0e-5, 1.0e-6), (300.0, 1.0), (1.0e5, 1.0e3)));
end Uncertain_Roots_Main;
