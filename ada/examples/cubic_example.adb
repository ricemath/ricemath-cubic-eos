with Ada.Text_IO;
with Ricemath_Cubic_Eos;
with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Roots;
with Ricemath_Cubic_Eos.Volume;

package body Cubic_Example is
   use Ricemath_Cubic_Eos;
   package N renames Ricemath_Cubic_Eos.Float_64;
   package E is new Ricemath_Cubic_Eos.Eos (Long_Float, N);
   package M is new Ricemath_Cubic_Eos.Mixing (Long_Float, N);
   package Z is new Ricemath_Cubic_Eos.Roots (Long_Float, N);
   package V is new Ricemath_Cubic_Eos.Volume (Long_Float, N);
   package Real_IO is new Ada.Text_IO.Float_IO (Long_Float);

   --  The mixture borrows these arrays, so they live as long as the package.
   Comps : aliased constant N.Component_Array :=
     [(Tc => 190.0, Pc => 4.6e6, Omega => 0.01),
      (Tc => 305.0, Pc => 4.9e6, Omega => 0.1)];
   Kij   : aliased constant N.Real_Array (1 .. 0) := (others => 0.0);

   procedure Put_Result (Label : String; Item : N.Scalar_Result; Aft : Natural)
   is
   begin
      Ada.Text_IO.Put (Label & " ");
      if Item.Kind = Success then
         Real_IO.Put (Item.Value, Fore => 1, Aft => Aft, Exp => 0);
      else
         Ada.Text_IO.Put (Display (Item.Fault));
      end if;
      Ada.Text_IO.New_Line;
   end Put_Result;

   procedure Run is
      X      : constant N.Real_Array := [0.5, 0.5];
      Work   : N.Real_Array (1 .. Mix_Work * 2) := [others => 0.0];
      Mix    : N.Mixture;
      Params : N.Mix_Params;
      Fault  : constant Error :=
        M.New_Mixture (Van_Der_Waals, Comps'Access, Kij'Access, Mix);
   begin
      Put_Result ("omega_a", (Success, 0, 0, E.Omega_A (Van_Der_Waals)), 6);
      Put_Result ("pure_b", E.Pure_B (Van_Der_Waals, Comps (1)), 9);
      if Fault.Kind /= Success then
         Ada.Text_IO.Put_Line (Display (Fault));
         return;
      end if;
      declare
         Check : constant Error :=
           M.Mixture_Params (Mix, X, 300.0, Work, Params);
         State : constant N.Reduced := M.Reduced (Params, 300.0, 1.0e6);
      begin
         if Check.Kind /= Success then
            Ada.Text_IO.Put_Line (Display (Check));
            return;
         end if;
         Put_Result ("pressure", V.Pressure (Mix, X, 300.0, 0.001, Work), 1);
         Put_Result
           ("z_vapor", Z.Z_Phase (Van_Der_Waals, State.A, State.B, Vapor), 6);
      end;
      Put_Result ("m_factor", E.M_Factor (Van_Der_Waals, 5.0), 6);
   end Run;
end Cubic_Example;
