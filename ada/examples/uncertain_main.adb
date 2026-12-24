with Ada.Text_IO;
with Ricemath_Cubic_Eos;
with Ricemath_Cubic_Eos.Uncertain;
with Ricemath_Cubic_Eos.Wilson;

--  Calls the plain Wilson functions with unqualified literals, then the
--  measured overloads with the same names.
procedure Uncertain_Main is
   use Ricemath_Cubic_Eos;
   package W is new Wilson (Long_Float, Float_64);
   package U is new Uncertain (Long_Float, Float_64, W);
   use W;
   use U;
   Comp  : constant Float_64.Component := (190.56, 4.599e6, 0.011);
   Plain : constant Float_64.Scalar_Result := Wilson_K (Comp, 150.0, 2.0e6);
   Meas  : constant Measured_Component :=
     (Tc => (190.56, 0.0), Pc => (4.599e6, 0.0), Omega => (0.011, 0.0));
   Near  : constant Measured_Component :=
     (Tc => (190.56, 0.0), Pc => (4.599e6, 0.0), Omega => (2.9, 0.1));
   Hot   : constant Result := Wilson_K (Meas, (150.0, 0.5), (2.0e6, 1.0e4));
   Edge  : constant Result := Wilson_K (Near, (150.0, 0.5), (2.0e6, 1.0e4));
   Bad   : constant Result := Wilson_K (Meas, (150.0, -1.0), (2.0e6, 0.0));
begin
   Ada.Text_IO.Put_Line ("plain " & Long_Float'Image (Plain.Value));
   Ada.Text_IO.Put_Line ("measured " & Image (Hot));
   Ada.Text_IO.Put_Line
     ("same_value " & Boolean'Image (Hot.Value = Plain.Value));
   Ada.Text_IO.Put_Line ("edge " & Image (Edge));
   Ada.Text_IO.Put_Line ("bad " & Image (Bad));
   Ada.Text_IO.Put_Line
     ("pressure " & Image (Wilson_Pressure (Meas, (150.0, 0.5))));
   Ada.Text_IO.Put_Line
     ("ln_k "
      & Image (Wilson_Ln_K (Meas, (150.0, 0.5), (2.0e6, 1.0e4))));
end Uncertain_Main;
