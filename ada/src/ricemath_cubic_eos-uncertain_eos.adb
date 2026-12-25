with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Cubic_Eos.Float_Ops;

package body Ricemath_Cubic_Eos.Uncertain_Eos
  with SPARK_Mode => Off
is
   package Ops is new Float_Ops (Real);
   package LF renames Ada.Numerics.Long_Elementary_Functions;

   Switch : constant Long_Float := 0.491;

   subtype Count_Range is Positive range 1 .. 4;
   type Vec is array (Count_Range) of Long_Float;
   type Names_Array is array (1 .. 4) of String (1 .. 5);
   type Last_Array is array (1 .. 4) of Positive;
   type Eval is record
      Val : Long_Float;
      G   : Vec;
   end record;

   --  Input names and name lengths for each function.
   Names_M : constant Names_Array :=
     ["omega", "     ", "     ", "     "];
   Names_A : constant Names_Array :=
     ["omega", "tr   ", "     ", "     "];
   Names_P : constant Names_Array :=
     ["tc   ", "pc   ", "omega", "t    "];
   Last_M  : constant Last_Array := [5, 1, 1, 1];
   Last_A  : constant Last_Array := [5, 2, 1, 1];
   Last_P  : constant Last_Array := [2, 2, 5, 1];

   function Failed (Fault : Error) return Result;
   function Failed (Fault : Error) return Result
   is (case Fault.Kind is
         when Success        => raise Program_Error,
         when Invalid_Input  =>
           (Invalid_Input, 0, Fault.Name_Length, Fault.Reason_Length, False,
            Fault),
         when No_Value       =>
           (No_Value, 0, Fault.Name_Length, Fault.Reason_Length, False,
            Fault),
         when No_Convergence =>
           (No_Convergence, 0, Fault.Name_Length, Fault.Reason_Length, False,
            Fault));

   --  The m polynomial and its derivative in Long_Float, as in the Rust core.
   procedure M_Poly
     (Model : Family; W : Long_Float; Hi : Boolean; M, Dm : out Long_Float);
   procedure M_Poly
     (Model : Family; W : Long_Float; Hi : Boolean; M, Dm : out Long_Float) is
   begin
      case Model is
         when Van_Der_Waals =>
            M := 0.0;
            Dm := 0.0;

         when Srk =>
            M := (-0.176 * W + 1.574) * W + 0.480;
            Dm := -0.352 * W + 1.574;

         when Pr78 if Hi =>
            null;

         when others =>
            M := (-0.269_92 * W + 1.542_26) * W + 0.374_64;
            Dm := -0.539_84 * W + 1.542_26;
      end case;
   end M_Poly;

   function Evaluate
     (Which : Positive; Model : Family; X : Vec; Hi : Boolean) return Eval;
   function Evaluate
     (Which : Positive; Model : Family; X : Vec; Hi : Boolean) return Eval
   is
      Result_Eval : Eval := (0.0, [others => 0.0]);
      M, Dm       : Long_Float;
   begin
      null;
      return Result_Eval;
   end Evaluate;
end Ricemath_Cubic_Eos.Uncertain_Eos;
