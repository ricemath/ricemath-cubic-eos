with Ada.Text_IO;
with AUnit.Assertions;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Replay_Helper;
with Ricemath_Cubic_Eos.Float_Ops;
with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Fugacity;

package body Fugacity_Tests is
   use Ricemath_Cubic_Eos;
   use AUnit.Assertions;
   generic
      type Real is digits <>;
   procedure Run (Path : String; X_Rows : Natural);
   procedure Run (Path : String; X_Rows : Natural) is
      package N is new Numerics (Real);
      package E is new Eos (Real, N);
      package M is new Mixing (Real, N);
      package F is new Fugacity (Real, N);
      package Ops is new Float_Ops (Real);
      package R is new Replay_Helper (Real, Ops.Epsilon);
      subtype Vec is N.Real_Array;
      use Fixture_Reader;
      Cases : constant Table := Read ("tests/fixtures/cases.tsv");
      function Parse (Text : String) return Vec;
      function Parse (Text : String) return Vec is
         use type Vec;
         Comma : constant Natural := Ada.Strings.Fixed.Index (Text, ",");
      begin
         if Text = "-" then
            return [];
         elsif Comma = 0 then
            return [Real (Number (Text))];
         end if;
         return
           [Real (Number (Text (Text'First .. Comma - 1)))]
           & Parse (Text (Comma + 1 .. Text'Last));
      end Parse;
      function Vector (Code : Natural; Name : String) return Vec;
      function Vector (Code : Natural; Name : String) return Vec is
      begin
         for Row in 1 .. Row_Count (Cases) loop
            if Natural (Number (Cases, Row, 1)) = Code
              and then Field (Cases, Row, 2) = Name
            then
               return Parse (Field (Cases, Row, 3));
            end if;
         end loop;
         return [];
      end Vector;
      function Outcome (Fault : Error; V : Real := 0.0) return R.Outcome;
      function Outcome (Fault : Error; V : Real := 0.0) return R.Outcome is
         Text : constant String :=
           (case Fault.Kind is
              when Success        => "",
              when Invalid_Input  => "InvalidInput:" & Fault.Name,
              when No_Value       => "NoValue",
              when No_Convergence => "NoConvergence");
      begin
         return (Text'Length, V, Text);
      end Outcome;
      function Call (A : R.Real_Array) return R.Outcome;
      function Call (A : R.Real_Array) return R.Outcome is
         Code : constant Natural := Natural (A (2));
         Tc   : constant Vec := Vector (Code, "tc");
         Pc   : constant Vec := Vector (Code, "pc");
         Om   : constant Vec := Vector (Code, "omega");
         Cs   : aliased constant N.Component_Array :=
           [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
         Ks   : aliased constant Vec := Vector (Code, "kij");
         X    : constant Vec := Vector (Code, "x");
         Mix  : N.Mixture;
         Init : constant Error :=
           M.New_Mixture
             (Family'Val (Integer (A (1))),
              Cs'Unchecked_Access,
              Ks'Unchecked_Access,
              Mix);
         Work : Vec (4 .. 3 + Mix_Work * Tc'Length) := [others => 0.0];
         Dest : Vec (7 .. 6 + Tc'Length) := [others => 0.0];
      begin
         if Init.Kind /= Success then
            return Outcome (Init);
         end if;
         declare
            Fault : constant Error :=
              F.Ln_Phi (Mix, X, A (3), A (4), A (5), Work, Dest);
         begin
            return
              (if Fault.Kind = Success
               then (0, Dest (7 + Natural (A (6))), "")
               else Outcome (Fault));
         end;
      end Call;
      function Close (A, B : Real; K : Real) return Boolean
      is (abs (A - B) <= K * Ops.Epsilon * Real'Max (abs A, abs B));
      procedure Properties (Code : Natural; Model : Family);
      procedure Properties (Code : Natural; Model : Family) is
         Tc           : constant Vec := Vector (Code, "tc");
         Pc           : constant Vec := Vector (Code, "pc");
         Om           : constant Vec := Vector (Code, "omega");
         Cs           : aliased constant N.Component_Array :=
           [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
         Ks           : aliased constant Vec := Vector (Code, "kij");
         X            : constant Vec := Vector (Code, "x");
         Scaled       : constant Vec := [for V of X => 3.0 * V];
         Mix          : N.Mixture;
         Init         : constant Error :=
           M.New_Mixture
             (Model, Cs'Unchecked_Access, Ks'Unchecked_Access, Mix);
         Work         : Vec (1 .. Mix_Work * Tc'Length) := [others => 0.0];
         Dest, Other  : Vec (1 .. Tc'Length) := [others => 42.0];
         Params       : N.Mix_Params;
         Fault        : constant Error :=
           M.Mixture_Params (Mix, X, 300.0, Work, Params);
         State        : constant N.Reduced := M.Reduced (Params, 300.0, 5.0E6);
         D            : constant E.Delta_Pair := E.Deltas (Model);
         Total        : constant Real := X'Reduce ("+", 0.0);
         Sum, Q, Want : Real;
         procedure Good (P, Z : Real; Amount : Vec; Out_V : in out Vec);
         procedure Good (P, Z : Real; Amount : Vec; Out_V : in out Vec) is
            Got : constant Error :=
              F.Ln_Phi (Mix, Amount, 300.0, P, Z, Work, Out_V);
         begin
            Assert (Got.Kind = Success, "coefficient succeeds");
         end Good;
      begin
         Assert (Init.Kind = Success and Fault.Kind = Success, "mixture");
         Good (1.0, 1.0, X, Dest);
         for V of Dest loop
            Assert (abs V < 1.0E-4, "ideal gas limit");
         end loop;
         for Z of Vec'[0.3, 0.9, 2.0] loop
            Good (5.0E6, Z, X, Dest);
            Good (5.0E6, Z, Scaled, Other);
            Sum := 0.0;
            for I in X'Range loop
               if not Close (Dest (I), Other (I), 16.0) then
                  Ada.Text_IO.Put_Line
                    ("DBG" & Natural'Image (Code) & Integer'Image (I)
                     & Long_Float'Image (Long_Float (Z))
                     & Long_Float'Image (Long_Float (Dest (I)))
                     & Long_Float'Image (Long_Float (Other (I)))
                     & Long_Float'Image
                       (Long_Float (abs (Dest (I) - Other (I)))
                        / Long_Float (Ops.Epsilon)));
               end if;
               Assert (Close (Dest (I), Other (I), 16.0), "amount scaling");
               Sum := Sum + X (I) / Total * Dest (I);
            end loop;
            Q :=
              State.B
              / (Z - State.B)
              - State.A * Z / ((Z + D.D1 * State.B) * (Z + D.D2 * State.B));
            Want :=
              Q
              - E.Ln_Z_Minus_B (State, Z)
              - (State.A / State.B) * E.Log_Term (State, Model, Z);
            Assert (Close (Sum, Want, 64.0), "weighted sum at arbitrary Z");
         end loop;
         if Code = 1 then
            Good (5.0E6, 0.9, [1.0], Dest);
            Good (5.0E6, 0.9, [2.0], Other);
            Assert (Dest (1) = Other (1), "pure component amount");
         end if;
      end Properties;
      procedure Invalid_Inputs;
      procedure Invalid_Inputs is
         Cs       : aliased constant N.Component_Array :=
           [(190.6, 4.6E6, 0.011), (425.1, 3.8E6, 0.2)];
         Mix      : N.Mixture;
         Init     : constant Error :=
           M.New_Mixture (Pr, Cs'Unchecked_Access, null, Mix);
         X        : constant Vec := [0.5, 0.5];
         Work     : Vec (1 .. 6) := [others => 0.0];
         Dest     : Vec (1 .. 2) := [others => 0.0];
         Nan      : constant Real := Real (Number ("nan"));
         Inf      : constant Real := Real (Number ("inf"));
         Params   : N.Mix_Params;
         Fault    : constant Error :=
           M.Mixture_Params (Mix, X, 300.0, Work, Params);
         B        : constant Real := M.Reduced (Params, 300.0, 5.0E6).B;
         procedure Bad (Got : Error; Name, Reason : String);
         procedure Bad (Got : Error; Name, Reason : String) is
         begin
            Assert (Got = Invalid (Name, Reason), "check order: " & Name);
         end Bad;
         Positive : constant String := "must be finite and greater than 0";
         Short    : constant String := "the slice is too short";
      begin
         Assert (Init.Kind = Success and Fault.Kind = Success, "mixture");
         for Z of Vec'[B, B * 0.5] loop
            Bad
              (F.Ln_Phi (Mix, X, 300.0, 5.0E6, Z, Work, Dest),
               "z",
               "must be greater than B");
         end loop;
         for Z of Vec'[0.0, Nan, Inf] loop
            Bad
              (F.Ln_Phi (Mix, X, 300.0, 5.0E6, Z, Work, Dest), "z", Positive);
         end loop;
         Bad
           (F.Ln_Phi (Mix, X, 300.0, 5.0E6, B, Work, Dest (1 .. 1)),
            "out",
            Short);
         Bad
           (F.Ln_Phi (Mix, X, 300.0, 5.0E6, 0.9, Work (1 .. 5), Dest (1 .. 0)),
            "work",
            Short);
         Bad
           (F.Ln_Phi (Mix, [], Nan, 0.0, 0.0, Work, Dest),
            "x",
            "needs one finite entry >= 0 for each component and a sum > 0");
         Bad (F.Ln_Phi (Mix, X, Nan, 0.0, 0.0, Work, Dest), "t", Positive);
         Bad (F.Ln_Phi (Mix, X, 300.0, 0.0, 0.0, Work, Dest), "p", Positive);
      end Invalid_Inputs;
      Got   : constant R.Report :=
        R.Replay (Read (Path), "ln_phi", Call'Unrestricted_Access);
   begin
      Assert
        (Got.Failures = 0, "ln_phi first failed line" & Got.First_Fault'Image);
      Assert
        (Got.Rows = 159 and Got.Error_Rows = 21 and Got.X_Rows = X_Rows,
         "ln_phi row counts");
      for Model in Family loop
         for Code in 1 .. 4 loop
            Properties (Code, Model);
         end loop;
      end loop;
      Invalid_Inputs;
   end Run;
   procedure Replay_F64 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Replay is new Run (Long_Float);
   begin
      Replay ("tests/fixtures/values.tsv", 138);
   end Replay_F64;
   procedure Replay_F32 (Object : in out Test) is
      pragma Unreferenced (Object);
      procedure Replay is new Run (Float);
   begin
      Replay ("tests/fixtures/values_f32.tsv", 9);
   end Replay_F32;
end Fugacity_Tests;
