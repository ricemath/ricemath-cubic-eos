with AUnit.Assertions;
with Ada.Strings.Fixed;
with GNAT.Source_Info;
with Fixture_Reader;
with Replay_Helper;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Roots;
with Ricemath_Cubic_Eos.Residual;
with Ricemath_Cubic_Eos.Volume;
with Ricemath_Cubic_Eos.Float_Ops;

package body Residual_Roots_Volume_Tests is
   use Ricemath_Cubic_Eos;
   procedure Check
     (Ok : Boolean; Where : String := GNAT.Source_Info.Source_Location);
   procedure Check
     (Ok : Boolean; Where : String := GNAT.Source_Info.Source_Location) is
   begin
      AUnit.Assertions.Assert (Ok, Where);
   end Check;
   generic
      type Real is digits <>;
   procedure Run (Path : String);
   procedure Run (Path : String) is
      package N is new Numerics (Real);
      use type N.Real_Array;
      package M is new Mixing (Real, N);
      package E is new Eos (Real, N);
      package Z is new Roots (Real, N);
      package D is new Residual (Real, N);
      package V is new Volume (Real, N);
      package Ops is new Float_Ops (Real);
      package R is new Replay_Helper (Real, Ops.Epsilon);
      use Fixture_Reader;
      subtype Vec is N.Real_Array;
      subtype Scalar is N.Scalar_Result;
      Cases    : constant Table := Read ("tests/fixtures/cases.tsv");
      Selected : Natural := 0;
      function Parse_Vector (Text : String) return Vec;
      function Parse_Vector (Text : String) return Vec is
         Comma : constant Natural := Ada.Strings.Fixed.Index (Text, ",");
      begin
         if Text = "-" then
            return [];
         elsif Comma = 0 then
            return [Real (Number (Text))];
         end if;
         return
           [Real (Number (Text (Text'First .. Comma - 1)))]
           & Parse_Vector (Text (Comma + 1 .. Text'Last));
      end Parse_Vector;
      function Vector (Code : Natural; Name : String) return Vec;
      function Vector (Code : Natural; Name : String) return Vec is
      begin
         for Row in 1 .. Row_Count (Cases) loop
            if Natural (Number (Cases, Row, 1)) = Code
              and then Field (Cases, Row, 2) = Name
            then
               return Parse_Vector (Field (Cases, Row, 3));
            end if;
         end loop;
         return [];
      end Vector;
      function Outcome (F : Error; V : Real := 0.0) return R.Outcome;
      function Outcome (F : Error; V : Real := 0.0) return R.Outcome is
         Text : constant String :=
           (case F.Kind is
              when Success        => "",
              when Invalid_Input  => "InvalidInput:" & F.Name,
              when No_Convergence => "NoConvergence",
              when No_Value       => "NoValue");
      begin
         return (Text'Length, V, Text);
      end Outcome;
      function Outcome (V : Scalar) return R.Outcome
      is (if V.Kind = Success then (0, V.Value, "") else Outcome (V.Fault));
      function Call (A : R.Real_Array) return R.Outcome;
      function Call (A : R.Real_Array) return R.Outcome is
         F  : constant Family :=
           (if Selected < 6 then Family'Val (Integer (A (1))) else Pr);
         Rs : N.Roots;
      begin
         if Selected = 0 then
            declare
               Fault : constant Error := Z.Z_Roots (F, A (2), A (3), Rs);
               I     : constant Natural := Natural (A (4));
            begin
               return
                 (if Fault.Kind /= Success
                  then Outcome (Fault)
                  else (0, (if I = 0 then Real (Rs.Count) else Rs.Z (I)), ""));
            end;
         elsif Selected = 1 then
            return
              Outcome
                (Z.Z_Phase (F, A (2), A (3), Phase'Val (Integer (A (4)))));
         elsif Selected = 6 then
            return
              Outcome
                (V.Translated_Volume
                   (Vector (Natural (A (1)), "x"),
                    Vector (Natural (A (1)), "c"),
                    A (2)));
         elsif Selected = 7 then
            return Outcome (V.Ln_Phi_Shift (A (1), A (2), A (3)));
         end if;
         declare
            Code  : constant Natural := Natural (A (2));
            Tc    : constant Vec := Vector (Code, "tc");
            Pc    : constant Vec := Vector (Code, "pc");
            Om    : constant Vec := Vector (Code, "omega");
            Cs    : aliased N.Component_Array :=
              [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
            Ks    : aliased constant Vec := Vector (Code, "kij");
            X     : constant Vec := Vector (Code, "x");
            W     : Vec (1 .. 3 * X'Length) := [others => 0.0];
            Mix   : N.Mixture;
            Fault : constant Error :=
              M.New_Mixture (F, Cs'Unchecked_Access, Ks'Unchecked_Access, Mix);
         begin
            if Fault.Kind /= Success then
               return Outcome (Fault);
            end if;
            return
              Outcome
                (case Selected is
                   when 2      =>
                     D.Residual_Enthalpy (Mix, X, A (3), A (4), A (5), W),
                   when 3      =>
                     D.Residual_Entropy (Mix, X, A (3), A (4), A (5), W),
                   when 4      =>
                     D.Residual_Gibbs (Mix, X, A (3), A (4), A (5), W),
                   when others => V.Pressure (Mix, X, A (3), A (4), W));
         end;
      end Call;
      procedure Replay
        (Id : Natural; Name : String; Rows, Errors, Xs : Natural);
      procedure Replay
        (Id : Natural; Name : String; Rows, Errors, Xs : Natural)
      is
         T : constant Table := Read (Path);
      begin
         Selected := Id;
         declare
            Got : constant R.Report := R.Replay (T, Name, Call'Access);
         begin
            AUnit.Assertions.Assert
              (Got.Failures = 0,
               Name & " first failed fixture line" & Got.First_Fault'Image);
            Check (Got.Rows = Rows);
            Check (Got.Error_Rows = Errors);
            Check (Got.X_Rows = Xs);
         end;
      end Replay;
   begin
      Replay (0, "z_roots", 358, 10, 348);
      Replay (1, "z_phase", 462, 9, 453);
      Replay (2, "residual_enthalpy", 85, 17, 68);
      Replay (3, "residual_entropy", 85, 17, 68);
      Replay (4, "residual_gibbs", 85, 17, 68);
      Replay (5, "pressure", 200, 12, 188);
      Replay (6, "translated_volume", 13, 5, 8);
      Replay (7, "ln_phi_shift", 25, 13, 12);
   end Run;
   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Run_64 is new Run (Long_Float);
   begin
      Run_64 ("tests/fixtures/values.tsv");
   end Replay_F64;
   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Run_32 is new Run (Float);
   begin
      Run_32 ("tests/fixtures/values_f32.tsv");
   end Replay_F32;
end Residual_Roots_Volume_Tests;
