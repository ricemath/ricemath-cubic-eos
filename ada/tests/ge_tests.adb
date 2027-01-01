with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Cubic_Eos.Mixing_Ge;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Roots;

package body Ge_Tests is
   use Ricemath_Cubic_Eos;
   use AUnit.Assertions;
   use Fixture_Reader;
   package N is new Numerics (Long_Float);
   package G is new Mixing_Ge (Long_Float, N);
   package M is new Mixing (Long_Float, N);
   package R is new Roots (Long_Float, N);
   --  Caller inputs shared with tests/mixing_ge.rs and its oracle generator.
   Pairs : constant array (0 .. 1) of N.Component_Array (1 .. 2) :=
     [[(190.564, 4.5992E6, 0.01142), (425.125, 3.796E6, 0.201)],
      [(304.13, 7.3773E6, 0.22394), (369.83, 4.248E6, 0.1523)]];
   Ka    : constant N.Real_Array := [0.0, 0.03, 0.01, 0.0];
   Kb    : constant N.Real_Array := [0.0, 1.0E-4, -5.0E-5, 0.0];
   Kc    : constant N.Real_Array := [0.0, 2.0, -1.0, 0.0];
   function Near (Got, Want : Long_Float) return Boolean
   is (abs (Got - Want) <= 1.0E-9 * abs Want + 1.0E-12);
   procedure Replay (Object : in out Test) is
      pragma Unreferenced (Object);
      Rows : constant Table := Read ("tests/data/mixing_ge.tsv");
      Seen : Natural := 0;
      procedure Check (Row : Positive);
      procedure Check (Row : Positive) is
         Model  : constant Family :=
           Family'Val (Natural (Number (Rows, Row, 2)));
         Comps  : constant N.Component_Array :=
           Pairs (Natural (Number (Rows, Row, 3)));
         T      : constant Long_Float := Number (Rows, Row, 4);
         P      : constant Long_Float := Number (Rows, Row, 5);
         X1     : constant Long_Float := Number (Rows, Row, 6);
         X      : constant N.Real_Array := [X1, 1.0 - X1];
         Method : constant G.Method_Kind :=
           (if Field (Rows, Row, 7) = "vdw"
            then G.Vdw
            elsif Field (Rows, Row, 7) = "hv"
            then G.Huron_Vidal
            else G.Wong_Sandler);
         Ge     : constant Long_Float :=
           N.Gas_Constant * T * 0.3 * X1 * (1.0 - X1);
         Lg     : constant N.Real_Array := [0.3 * (1.0 - X1)**2, 0.3 * X1**2];
         Work   : N.Real_Array (1 .. 8) := [others => 0.0];
         Output : N.Real_Array (1 .. 2) := [others => 0.0];
         Params : N.Mix_Params;
         Z      : Long_Float;
      begin
         if Field (Rows, Row, 1) = "ln_phi_ge" then
            Assert
              (G.Ge_Ln_Phi
                 (Method,
                  Model,
                  Comps,
                  Ka,
                  Kb,
                  Kc,
                  X,
                  T,
                  P,
                  Vapor,
                  Ge,
                  Lg,
                  Work,
                  Output,
                  Z)
                 .Kind
               = Success,
               "ln phi solve");
            Assert
              (Near (Output (1), Number (Rows, Row, 8))
               and then Near (Output (2), Number (Rows, Row, 9)),
               "ln phi row" & Row'Image);
         else
            Assert
              (G.Ge_Params
                 (Method, Model, Comps, Ka, Kb, Kc, X, T, Ge, Lg, Work, Params)
                 .Kind
               = Success,
               "params solve");
            Assert
              (Near (Params.A, Number (Rows, Row, 8))
               and then Near (Params.B, Number (Rows, Row, 9)),
               "params row" & Row'Image);
            declare
               State : constant N.Reduced := M.Reduced (Params, T, P);
               Root  : constant N.Scalar_Result :=
                 R.Z_Phase (Model, State.A, State.B, Vapor);
            begin
               Assert (Root.Kind = Success, "root");
               Z := Root.Value;
            end;
         end if;
         Assert (Near (Z, Number (Rows, Row, 10)), "z row" & Row'Image);
         Seen := Seen + 1;
      end Check;
   begin
      for Row in 1 .. Row_Count (Rows) loop
         Check (Row);
      end loop;
      Assert (Seen = 288, "all GE rows replayed");
   end Replay;
   procedure Invalid_Inputs (Object : in out Test) is
      pragma Unreferenced (Object);
      Work   : N.Real_Array (1 .. 8) := [others => 0.0];
      Output : N.Real_Array (1 .. 2) := [others => 0.0];
      Params : N.Mix_Params;
      Z      : Long_Float;
   begin
      Assert
        (G.Ge_Params
           (G.Vdw,
            Pr,
            Pairs (0),
            [1.0],
            Kb,
            Kc,
            [0.4, 0.6],
            300.0,
            0.0,
            [],
            Work,
            Params)
           .Kind
         = Invalid_Input,
         "bad matrix length");
      Assert
        (G.Ge_Params
           (G.Vdw,
            Pr,
            Pairs (0),
            [1.0, 0.0, 0.0, 0.0],
            Kb,
            Kc,
            [0.4, 0.6],
            300.0,
            0.0,
            [],
            Work,
            Params)
           .Kind
         = Invalid_Input,
         "bad diagonal");
      Assert
        (G.Ge_Params
           (G.Huron_Vidal,
            Pr,
            Pairs (0),
            Ka,
            Kb,
            Kc,
            [0.4, 0.6],
            300.0,
            0.0,
            [],
            Work,
            Params)
           .Kind
         = Invalid_Input,
         "gamma length");
      Assert
        (G.Ge_Params
           (G.Vdw,
            Pr,
            Pairs (0),
            Ka,
            Kb,
            Kc,
            [0.4, 0.6],
            0.0,
            0.0,
            [],
            Work,
            Params)
           .Kind
         = Invalid_Input,
         "t");
      Assert
        (G.Ge_Params
           (G.Vdw,
            Pr,
            Pairs (0),
            Ka,
            Kb,
            Kc,
            [0.4, 0.6],
            300.0,
            0.0,
            [],
            Work (1 .. 2),
            Params)
           .Kind
         = Invalid_Input,
         "short work");
      Assert
        (G.Ge_Ln_Phi
           (G.Vdw,
            Pr,
            Pairs (0),
            Ka,
            Kb,
            Kc,
            [0.4, 0.6],
            300.0,
            0.0,
            Vapor,
            0.0,
            [],
            Work,
            Output,
            Z)
           .Kind
         = Invalid_Input,
         "p");
      Assert
        (G.Ge_Ln_Phi
           (G.Vdw,
            Pr,
            Pairs (0),
            Ka,
            Kb,
            Kc,
            [0.4, 0.6],
            300.0,
            1.0E6,
            Vapor,
            0.0,
            [],
            Work,
            Output (1 .. 1),
            Z)
           .Kind
         = Invalid_Input,
         "short output");
   end Invalid_Inputs;
end Ge_Tests;
