with AUnit.Assertions;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Ricemath_Cubic_Eos.Alpha;
with Ricemath_Cubic_Eos.Mixing;

package body Alpha_Tests is
   use Ricemath_Cubic_Eos;
   use AUnit.Assertions;
   --  Port of the alpha_derivs and pure_a_derivs rows of tests/alpha.rs.
   generic
      type Real is digits <>;
   procedure Run (Path : String; Tol : Long_Float);
   procedure Run (Path : String; Tol : Long_Float) is
      package N is new Numerics (Real);
      package A is new Alpha (Real, N);
      package M is new Mixing (Real, N);
      use Fixture_Reader;
      Rows  : constant Table := Read (Path);
      Seen  : Natural := 0;
      function Form_Of (Row : Positive) return A.Alpha_Form;
      function Form_Of (Row : Positive) return A.Alpha_Form is
         Name : constant String := Field (Rows, Row, 3);
         P1   : constant Real := Real (Number (Rows, Row, 4));
         P2   : constant Real := Real (Number (Rows, Row, 5));
         P3   : constant Real := Real (Number (Rows, Row, 6));
      begin
         if Name = "rk" then
            return (Kind => A.Rk_1949, others => <>);
         elsif Name = "twu" then
            return (A.Twu, P1, P2, P3);
         end if;
         return (A.Mathias_Copeman, P1, P2, P3);
      end Form_Of;
      function Comp_Of (Text : String) return N.Component;
      function Comp_Of (Text : String) return N.Component is
         C1 : constant Natural := Ada.Strings.Fixed.Index (Text, ":");
         C2 : constant Natural := Ada.Strings.Fixed.Index (Text, ":", C1 + 1);
      begin
         return
           (Tc    => Real (Number (Text (Text'First .. C1 - 1))),
            Pc    => Real (Number (Text (C1 + 1 .. C2 - 1))),
            Omega => Real (Number (Text (C2 + 1 .. Text'Last))));
      end Comp_Of;
      function Family_Of (Name : String) return Family
      is (if Name = "Srk" then Srk else Pr);
      function Pick (D : A.Derivs; Idx : Natural) return Real
      is (case Idx is
            when 0      => D.Value,
            when 1      => D.D1,
            when others => D.D2);
      procedure Check (Row : Positive);
      procedure Check (Row : Positive) is
         Name : constant String := Field (Rows, Row, 1);
         Comp : constant N.Component := Comp_Of (Field (Rows, Row, 7));
         T    : constant Real := Real (Number (Rows, Row, 10));
         Idx  : constant Natural := Natural (Number (Rows, Row, 13));
         Want : constant Long_Float := Number (Rows, Row, 14);
         Got  : constant A.Derivs_Result :=
           (if Name = "alpha_derivs"
            then A.Alpha_Derivs (Form_Of (Row), Comp.Tc, T)
            else
              A.Pure_A_Derivs
                (Family_Of (Field (Rows, Row, 2)), Comp, T, Form_Of (Row)));
      begin
         Assert (Got.Kind = Success, "value row" & Row'Image);
         Assert
           (abs (Long_Float (Pick (Got.Item, Idx)) - Want)
            <= Tol * Long_Float'Max (abs Want, 1.0E-3),
            "bound row" & Row'Image);
         Seen := Seen + 1;
      end Check;
      Plain : Natural := 0;
      Multi : Natural := 0;
      function Phase_Of (Name : String) return Phase
      is (if Name = "Liquid"
          then Liquid
          elsif Name = "Vapor"
          then Vapor
          else Stable);
      function Count_Parts (Text : String) return Positive;
      function Count_Parts (Text : String) return Positive is
         Total : Positive := 1;
      begin
         for C of Text loop
            if C = ';' then
               Total := Total + 1;
            end if;
         end loop;
         return Total;
      end Count_Parts;
      function Part (Text : String; K : Positive) return String;
      function Part (Text : String; K : Positive) return String is
         First : Positive := Text'First;
         Seen  : Positive := 1;
      begin
         for I in Text'Range loop
            if Text (I) = ';' then
               if Seen = K then
                  return Text (First .. I - 1);
               end if;
               Seen := Seen + 1;
               First := I + 1;
            end if;
         end loop;
         return Text (First .. Text'Last);
      end Part;
      procedure Check_Mixture (Row : Positive);
      procedure Check_Mixture (Row : Positive) is
         Name  : constant String := Field (Rows, Row, 1);
         Cs    : constant String := Field (Rows, Row, 7);
         Xs    : constant String := Field (Rows, Row, 8);
         Count : constant Positive := Count_Parts (Cs);
         Comps : aliased constant N.Component_Array :=
           [for I in 1 .. Count => Comp_Of (Part (Cs, I))];
         Xv    : constant N.Real_Array :=
           [for I in 1 .. Count => Real (Number (Part (Xs, I)))];
         Kv    : aliased constant N.Real_Array :=
           [for I in 1 .. Count * Count =>
              (if (I - 1) / Count = (I - 1) mod Count
               then 0.0
               else Real (Number (Rows, Row, 9)))];
         Forms : constant A.Form_Array :=
           [for I in 1 .. Count => Form_Of (Row)];
         T     : constant Real := Real (Number (Rows, Row, 10));
         Arg   : constant Real := Real (Number (Rows, Row, 11));
         Idx   : constant Natural := Natural (Number (Rows, Row, 13));
         Want  : constant Long_Float := Number (Rows, Row, 14);
         Which : constant Phase := Phase_Of (Field (Rows, Row, 12));
         Mix   : N.Mixture;
         Work  : N.Real_Array (1 .. A.Alpha_Work * Count) := [others => 0.0];
         Dest  : N.Real_Array (1 .. Count) := [others => 0.0];
         Z     : Real;
         Got   : Real := 0.0;
      begin
         Assert
           (M.New_Mixture
              (Family_Of (Field (Rows, Row, 2)),
               Comps'Unchecked_Access,
               Kv'Unchecked_Access,
               Mix)
              .Kind
            = Success,
            "mixture row" & Row'Image);
         if Name = "mixture_pressure_alpha" then
            declare
               R : constant N.Scalar_Result :=
                 A.Mixture_Pressure_Alpha (Mix, Forms, Xv, T, Arg, Work);
            begin
               Assert (R.Kind = Success, "mixture p row" & Row'Image);
               Got := R.Value;
            end;
         elsif Name = "mixture_z_alpha" then
            declare
               R : constant N.Scalar_Result :=
                 A.Mixture_Z_Alpha (Mix, Forms, Xv, T, Arg, Which, Work);
            begin
               Assert (R.Kind = Success, "mixture z row" & Row'Image);
               Got := R.Value;
            end;
         else
            Assert
              (A.Mixture_Ln_Phi_Alpha
                 (Mix, Forms, Xv, T, Arg, Which, Work, Dest, Z)
                 .Kind
               = Success,
               "mixture lnphi row" & Row'Image);
            Got := Dest (Idx + 1);
         end if;
         Assert
           (abs (Long_Float (Got) - Want)
            <= Tol * Long_Float'Max (abs Want, 1.0E-3),
            "mixture bound row" & Row'Image);
         Multi := Multi + 1;
      end Check_Mixture;
      procedure Check_Plain (Row : Positive);
      procedure Check_Plain (Row : Positive) is
         Name : constant String := Field (Rows, Row, 1);
         Comp : constant N.Component := Comp_Of (Field (Rows, Row, 7));
         T    : constant Real := Real (Number (Rows, Row, 10));
         Arg  : constant Real := Real (Number (Rows, Row, 11));
         Want : constant Long_Float := Number (Rows, Row, 14);
         Fam  : constant Family := Family_Of (Field (Rows, Row, 2));
         Z    : Real;
         Got  : constant N.Scalar_Result :=
           (if Name = "pressure_alpha"
            then A.Pressure_Alpha (Fam, Comp, T, Arg, Form_Of (Row))
            elsif Name = "z_alpha"
            then
              A.Z_Alpha
                (Fam,
                 Comp,
                 T,
                 Arg,
                 Phase_Of (Field (Rows, Row, 12)),
                 Form_Of (Row))
            else
              A.Ln_Phi_Alpha
                (Fam,
                 Comp,
                 T,
                 Arg,
                 Phase_Of (Field (Rows, Row, 12)),
                 Form_Of (Row),
                 Z));
      begin
         Assert (Got.Kind = Success, "plain value row" & Row'Image);
         Assert
           (abs (Long_Float (Got.Value) - Want)
            <= Tol * Long_Float'Max (abs Want, 1.0E-3),
            "plain bound row" & Row'Image);
         Plain := Plain + 1;
      end Check_Plain;
   begin
      for Row in 1 .. Row_Count (Rows) loop
         if Field (Rows, Row, 1) in "alpha_derivs" | "pure_a_derivs" then
            Check (Row);
         elsif Field (Rows, Row, 1)
               in "pressure_alpha" | "z_alpha" | "ln_phi_alpha"
         then
            Check_Plain (Row);
         elsif Field (Rows, Row, 1)
               in "mixture_pressure_alpha"
                | "mixture_z_alpha"
                | "mixture_ln_phi_alpha"
         then
            Check_Mixture (Row);
         end if;
      end loop;
      Assert (Seen = 240, "row count");
      Assert (Plain > 0, "plain row count");
      Assert (Multi > 0, "mixture row count");
      declare
         Cs    : aliased constant N.Component_Array :=
           [(190.6, 4.6E6, 0.011), (425.1, 3.8E6, 0.2)];
         Mx    : N.Mixture;
         Rk    : constant A.Alpha_Form := (Kind => A.Rk_1949, others => <>);
         Fs    : constant A.Form_Array := [Rk, Rk];
         Work  : N.Real_Array (1 .. 4) := [others => 0.0];
         Short : N.Real_Array (1 .. 1) := [others => 0.0];
         Z     : Real;
         Init  : constant Error :=
           M.New_Mixture (Srk, Cs'Unchecked_Access, null, Mx);
      begin
         Assert (Init.Kind = Success, "mixture");
         declare
            R1 : constant N.Scalar_Result :=
              A.Mixture_Pressure_Alpha (Mx, Fs, [0.4, 0.6], 300.0, -1.0, Work);
            R2 : constant N.Scalar_Result :=
              A.Mixture_Z_Alpha (Mx, Fs, [0.4, 0.6], 300.0, 0.0, Vapor, Work);
            R3 : constant Error :=
              A.Mixture_Ln_Phi_Alpha
                (Mx, Fs, [0.4, 0.6], 300.0, 1.0E5, Vapor, Work, Short, Z);
            R4 : constant N.Scalar_Result :=
              A.Mixture_Z_Alpha
                (Mx, Fs, [0.4, 0.6], 300.0, 1.0E5, Vapor, Short);
         begin
            Assert
              (R1.Kind = Invalid_Input and then R1.Fault.Name = "v", "mv");
            Assert
              (R2.Kind = Invalid_Input and then R2.Fault.Name = "p", "mp");
            Assert (R3.Kind = Invalid_Input and then R3.Name = "out", "mo");
            Assert
              (R4.Kind = Invalid_Input and then R4.Fault.Name = "work", "mw");
         end;
      end;
      declare
         C  : constant N.Component := (190.6, 4.6E6, 0.011);
         Rk : constant A.Alpha_Form := (Kind => A.Rk_1949, others => <>);
         Z  : Real;
         P1 : constant N.Scalar_Result :=
           A.Pressure_Alpha (Srk, C, 300.0, -1.0, Rk);
         P2 : constant N.Scalar_Result :=
           A.Z_Alpha (Srk, C, 300.0, 0.0, Vapor, Rk);
         P3 : constant N.Scalar_Result :=
           A.Ln_Phi_Alpha (Srk, C, -1.0, 1.0E5, Vapor, Rk, Z);
      begin
         Assert (P1.Kind = Invalid_Input and then P1.Fault.Name = "v", "v");
         Assert (P2.Kind = Invalid_Input and then P2.Fault.Name = "p", "p");
         Assert (P3.Kind = Invalid_Input and then P3.Fault.Name = "t", "t");
      end;
      --  One invalid input per function, plus the Mathias-Copeman base.
      declare
         C   : constant N.Component := (190.6, 4.6E6, 0.011);
         Bad : constant N.Component := (190.6, 0.0, 0.011);
         R1  : constant A.Derivs_Result :=
           A.Alpha_Derivs ((Kind => A.Rk_1949, others => <>), 0.0, 300.0);
         R2  : constant A.Derivs_Result :=
           A.Pure_A_Derivs
             (Srk, Bad, 300.0, (Kind => A.Rk_1949, others => <>));
         R3  : constant A.Derivs_Result :=
           A.Alpha_Derivs
             ((A.Twu, 0.3, Real (Number ("nan")), 2.0), 190.0, 190.0);
         R4  : constant A.Derivs_Result :=
           A.Pure_A_Derivs (Srk, C, 1.0E9, (A.Mathias_Copeman, 5.0, 0.0, 0.0));
      begin
         Assert (R1.Kind = Invalid_Input and then R1.Fault.Name = "tc", "tc");
         Assert (R2.Kind = Invalid_Input and then R2.Fault.Name = "pc", "pc");
         Assert (R3.Kind = Invalid_Input and then R3.Fault.Name = "m", "m");
         Assert (R4.Kind = Invalid_Input and then R4.Fault.Name = "t", "base");
      end;
   end Run;
   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Long_Float);
   begin
      Check ("tests/data/alpha.tsv", 1.0E-9);
   end Replay_F64;
   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Check is new Run (Float);
   begin
      Check ("tests/data/alpha.tsv", 2.0E-3);
   end Replay_F32;
end Alpha_Tests;
