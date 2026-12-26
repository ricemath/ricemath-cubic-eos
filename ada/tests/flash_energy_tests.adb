with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Flash_Energy;

package body Flash_Energy_Tests is
   use Ricemath_Cubic_Eos;
   use AUnit.Assertions;
   generic
      type Real is digits <>;
   procedure Run (Path : String);
   procedure Run (Path : String) is
      package N is new Numerics (Real);
      package M is new Mixing (Real, N);
      package Fe is new Flash_Energy (Real, N);
      package Ops is new Float_Ops (Real);
      subtype Vec is N.Real_Array;
      use Fixture_Reader;
      use type N.Iteration_Count;
      Cases : constant Table := Read ("tests/fixtures/cases.tsv");
      Rows  : constant Table := Read (Path);
      Wide  : constant Boolean := Ops.Epsilon < 1.0E-10;
      Rel   : constant Long_Float := (if Wide then 2.0E-8 else 3.0E-3);
      Abso  : constant Long_Float := (if Wide then 1.0E-8 else 3.0E-4);
      function Parse (Text : String; Sep : Character) return Vec;
      function Parse (Text : String; Sep : Character) return Vec is
         use type Vec;
         Cut : Natural := 0;
      begin
         for I in Text'Range loop
            if Text (I) = Sep then
               Cut := I;
               exit;
            end if;
         end loop;
         if Text = "-" then
            return [];
         elsif Cut = 0 then
            return [Real (Number (Text))];
         end if;
         return
           [Real (Number (Text (Text'First .. Cut - 1)))]
           & Parse (Text (Cut + 1 .. Text'Last), Sep);
      end Parse;
      function Vector (Code : Natural; Name : String) return Vec;
      function Vector (Code : Natural; Name : String) return Vec is
      begin
         for Row in 1 .. Row_Count (Cases) loop
            if Natural (Number (Cases, Row, 1)) = Code
              and then Field (Cases, Row, 2) = Name
            then
               return Parse (Field (Cases, Row, 3), ',');
            end if;
         end loop;
         return [];
      end Vector;
      function Close (Got : Real; Want : Long_Float) return Boolean;
      function Close (Got : Real; Want : Long_Float) return Boolean
      is (Ops.Is_Finite (Got)
          and then abs (Long_Float (Got) - Want) <= Abso + Rel * abs Want);
      function Caller_Cp (Count : Natural) return Fe.Ideal_Cp_Array;
      function Caller_Cp (Count : Natural) return Fe.Ideal_Cp_Array is
         Result : Fe.Ideal_Cp_Array (1 .. Count);
      begin
         for I in Result'Range loop
            Result (I) :=
              (Coefficients =>
                 new N.Real_Array'[Real (30 + 5 * (I - 1)), 0.01, 0.00001],
               T_Ref        => 300.0,
               P_Ref        => 1.0E5,
               H_Ref        => Real (100 * (I - 1)),
               S_Ref        => Real (I - 1));
         end loop;
         return Result;
      end Caller_Cp;
      --  Given the caloric rows of the Rust reference data, when PH and PS
      --  flash solve them, then T, V, Z and x, y agree within the bounds.
      procedure Replay;
      procedure Replay is
         Seen : Natural := 0;
      begin
         for Row in 1 .. Row_Count (Rows) loop
            declare
               Code  : constant Natural := Natural (Number (Rows, Row, 3));
               Tc    : constant Vec := Vector (Code, "tc");
               Pc    : constant Vec := Vector (Code, "pc");
               Om    : constant Vec := Vector (Code, "omega");
               Cs    : aliased constant N.Component_Array :=
                 [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
               Ks    : aliased constant Vec := Vector (Code, "kij");
               Feed  : constant Vec := Vector (Code, "x");
               Count : constant Natural := Tc'Length;
               Ideal : constant Fe.Ideal_Cp_Array := Caller_Cp (Count);
               Mix   : N.Mixture;
               Init  : constant Error :=
                 M.New_Mixture
                   (Family'Val (Natural (Number (Rows, Row, 2))),
                    Cs'Unchecked_Access,
                    Ks'Unchecked_Access,
                    Mix);
               T     : constant Long_Float := Number (Rows, Row, 5);
               Input : constant Fe.Energy_Input :=
                 (P      => Real (Number (Rows, Row, 6)),
                  Target => Real (Number (Rows, Row, 7)),
                  T_Min  => Real (T * 0.95),
                  T_Max  => Real (T * 1.05));
               Work  : Vec (1 .. Flash_Work * Count + 1) := [others => -1.0];
               X, Y  : Vec (1 .. Count + 1) := [others => -1.0];
               Got   : Fe.Energy_Flash;
               Xs    : constant Vec := Parse (Field (Rows, Row, 12), '~');
               Ys    : constant Vec := Parse (Field (Rows, Row, 13), '~');
               Tag   : constant String := "row" & Row'Image;
            begin
               Assert (Init.Kind = Success, "mixture" & Row'Image);
               Seen := Seen + 1;
               declare
                  Fault : constant Error :=
                    (if Field (Rows, Row, 1) = "ph_flash"
                     then
                       Fe.Ph_Flash (Mix, Feed, Ideal, Input, Work, X, Y, Got)
                     else
                       Fe.Ps_Flash (Mix, Feed, Ideal, Input, Work, X, Y, Got));
               begin
                  Assert (Fault.Kind = Success, "solve " & Tag);
               end;
               Assert (Close (Got.T, T), "t " & Tag);
               Assert (Close (Got.Equil.V, Number (Rows, Row, 9)), "v " & Tag);
               Assert
                 (Close (Got.Equil.Z_Liquid, Number (Rows, Row, 10)),
                  "zl " & Tag);
               Assert
                 (Close (Got.Equil.Z_Vapor, Number (Rows, Row, 11)),
                  "zv " & Tag);
               for I in 1 .. Count loop
                  Assert (Close (X (I), Long_Float (Xs (I))), "x " & Tag);
                  Assert (Close (Y (I), Long_Float (Ys (I))), "y " & Tag);
               end loop;
               Assert
                 (X (Count + 1) = -1.0
                  and Y (Count + 1) = -1.0
                  and Work (Work'Last) = -1.0,
                  "tails " & Tag);
               if Field (Rows, Row, 4) /= "pt" then
                  Assert
                    (Got.Equil.Phase = Two_Phase and Got.Equil.Iterations = 0,
                     "saturation path " & Tag);
               end if;
            end;
         end loop;
         Assert (Seen > 0, "rows");
      end Replay;
   begin
      Replay;
   end Run;
   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Go is new Run (Long_Float);
   begin
      Go ("tests/data/flash_energy.tsv");
   end Replay_F64;
   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Go is new Run (Float);
   begin
      Go ("tests/data/flash_energy_f32.tsv");
   end Replay_F32;
   --  Given a pure feed, when an input is bad, then the call names it.
   procedure Invalid_Inputs (Object : in out Test) is
      pragma Unreferenced (Object);
      package N is new Numerics (Long_Float);
      package M is new Mixing (Long_Float, N);
      package Fe is new Flash_Energy (Long_Float, N);
      Cs    : aliased constant N.Component_Array :=
        [(190.564, 4.5992E6, 0.011)];
      Mix   : N.Mixture;
      Init  : constant Error :=
        M.New_Mixture (Pr, Cs'Unchecked_Access, null, Mix);
      Ideal : constant Fe.Ideal_Cp_Array :=
        [(new N.Real_Array'[30.0, 0.01], 300.0, 1.0E5, 0.0, 0.0)];
      Good  : constant Fe.Energy_Input := (1.0E5, 0.0, 200.0, 400.0);
      Z     : constant N.Real_Array := [1.0];
      Work  : N.Real_Array (1 .. Flash_Work) := [others => 0.0];
      X, Y  : N.Real_Array (1 .. 1) := [others => 0.0];
      Got   : Fe.Energy_Flash;
      function Name (Input : Fe.Energy_Input) return Status_Kind;
      function Name (Input : Fe.Energy_Input) return Status_Kind
      is (Fe.Ph_Flash (Mix, Z, Ideal, Input, Work, X, Y, Got).Kind);
   begin
      Assert (Init.Kind = Success, "mixture");
      Assert
        (Fe.Ph_Flash
           (Mix, Z, Ideal, (-1.0, 0.0, 200.0, 400.0), Work, X, Y, Got)
         = Invalid ("p", "must be finite and greater than 0"),
         "pressure");
      Assert
        (Fe.Ps_Flash
           (Mix, Z, Ideal, (1.0E5, 0.0, 400.0, 200.0), Work, X, Y, Got)
         = Invalid ("t_max", "must exceed t_min"),
         "bounds");
      Assert (Name ((1.0E5, 0.0, 0.0, 400.0)) = Invalid_Input, "t_min");
      Assert
        (Fe.Ph_Flash
           (Mix, Z, Ideal, Good, Work (1 .. Flash_Work - 1), X, Y, Got)
         = Invalid ("work", "the slice is too short"),
         "short work");
      Assert
        (Fe.Ph_Flash (Mix, [0.0], Ideal, Good, Work, X, Y, Got).Kind
         = Invalid_Input,
         "feed");
      Assert
        (Fe.Ph_Flash (Mix, Z, [1 .. 0 => <>], Good, Work, X, Y, Got)
         = Invalid ("ideal", "need one caloric model per component"),
         "ideal count");
      Assert
        (Fe.Ph_Flash
           (Mix, Z, Ideal, (1.0E5, 1.0E12, 200.0, 400.0), Work, X, Y, Got)
           .Kind
         = No_Value,
         "unbracketed target");
   end Invalid_Inputs;
end Flash_Energy_Tests;
