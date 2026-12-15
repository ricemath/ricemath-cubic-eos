with AUnit.Aions;
with Fixture_Reader;
with Replay_Helper;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Rachford_Rice;
with Ricemath_Cubic_Eos.Float_Ops;

package body Mixing_Rr_Tests is
   use AUnit.Aions;
   use Ricemath_Cubic_Eos;
   generic
      type Real is digits <>;
   procedure Run (Path, Second_Path : String);
   procedure Run (Path, Second_Path : String) is
      package N is new Numerics (Real);
      use type N.Component_Array, N.Real_Array;
      package M is new Mixing (Real, N);
      subtype Scalar is N.Scalar_Result;
      subtype Vec is N.Real_Array;
      subtype Par is N.Mix_Params;
      subtype Mix is N.Mixture;
      package E is new Eos (Real, N);
      package Q is new Rachford_Rice (Real, N);
      package Ops is new Float_Ops (Real);
      use M, Q;
      package R is new Replay_Helper (Real, Ops.Epsilon);
      use Fixture_Reader;
      procedure A (Ok : Boolean; Message : String) renames Assert;
      Cases    : constant Table := Read ("tests/fixtures/cases.tsv");
      function Vector (Code : Natural; Name : String) return Vec;
      function Vector (Code : Natural; Name : String) return Vec is
         Data  : Vec (1 .. 64);
         Count : Natural := 0;
      begin
         for Row in 1 .. Row_Count (Cases) loop
            if Natural (Number (Cases, Row, 1)) = Code
              and then Field (Cases, Row, 2) = Name
            then
               declare
                  Text  : constant String := Field (Cases, Row, 3);
                  Start : Positive := Text'First;
               begin
                  if Text = "-" then
                     return [1 .. 0 => 0.0];
                  end if;
                  for I in Text'Range loop
                     if Text (I) = ',' or else I = Text'Last then
                        Count := Count + 1;
                        Data (Count) :=
                          Real
                            (Number
                               (Text
                                  (Start
                                   .. (if Text (I) = ',' then I - 1 else I))));
                        Start := I + 1;
                     end if;
                  end loop;
                  return Data (1 .. Count);
               end;
            end if;
         end loop;
         return [1 .. 0 => 0.0];
      end Vector;
      Selected : Natural := 0;
      function Bad (F : Error) return R.Outcome is
         Text : constant String :=
           (if F.Kind = Invalid_Input
            then "InvalidInput:" & F.Name
            elsif F.Kind = No_Convergence
            then "NoConvergence"
            else "NoValue");
      begin
         return (Text'Length, 0.0, Text);
      end Bad;
      function Mix_Call (A : R.Real_Array) return R.Outcome is
         Code : constant Natural := Natural (A (2));
         Tc   : constant Vec := Vector (Code, "tc");
         Pc   : constant Vec := Vector (Code, "pc");
         Om   : constant Vec := Vector (Code, "omega");
         Cs   : aliased N.Component_Array :=
           [for I in Tc'Range => (Tc (I), Pc (I), Om (I))];
         Ks   : aliased constant Vec := Vector (Code, "kij");
         Vmix : Mix;
         F    : constant Error :=
           New_Mixture
             (Family'Val (Integer (A (1))),
              Cs'Unchecked_Access,
              Ks'Unchecked_Access,
              Vmix);
         X    : constant Vec := Vector (Code, "x");
         W    : Vec (1 .. 3 * X'Length) := [others => 0.0];
         I    : constant Natural :=
           (if Selected = 0 then Natural (A (4)) else 0);
         P    : Par;
      begin
         if F.Kind /= Success then
            return Bad (F);
         elsif Selected = 1 then
            declare
               D : constant Scalar := Mixture_D2a_Dt2 (Vmix, X, A (3), W);
            begin
               return
                 (if D.Kind = Success then Ok (D.Value) else Bad (D.Fault));
            end;
         end if;
         declare
            Fault : constant Error := Mixture_Params (Vmix, X, A (3), W, P);
         begin
            return
              (if Fault.Kind /= Success
               then Bad (Fault)
               else
                 (0,
                  (case I is
                     when 0      => P.A,
                     when 1      => P.B,
                     when 2      => P.Da_Dt,
                     when others => W (2 * X'Length + I - 2)),
                  ""));
         end;
      end Mix_Call;
      function Near (A, B : Real; Bound : Real := 64.0) return Boolean
      is (abs (A - B) <= Bound * Ops.Epsilon * Real'Max (1.0, abs B));
      function Call (A : R.Real_Array) return R.Outcome is
         X    : constant Vec := Vector (Natural (A (1)), "x");
         K    : constant Vec := Vector (Natural (A (1)), "k");
         L, V : Vec (1 .. X'Length) := [others => 0.0];
      begin
         if Selected < 2 then
            return Mix_Call (A);
         elsif Selected = 2 then
            declare
               F : constant Scalar := Rachford_Rice (X, K);
            begin
               if F.Kind /= Success then
                  return Bad (F.Fault);
               end if;
               declare
                  Fault : constant Error :=
                    Phase_Compositions (X, K, F.Value, L, V);
                  Total : constant Real := X'Reduce ("+", 0.0);
               begin
                  A (Fault.Kind = Success, "phases");
                  for I in X'Range loop
                     A
                       (Near
                          ((1.0 - F.Value) * L (I) + F.Value * V (I),
                           X (I) / Total),
                        "balance");
                  end loop;
                  A
                    (Near (L'Reduce ("+", 0.0), 1.0)
                     and Near (V'Reduce ("+", 0.0), 1.0),
                     "phase sums");
               end;
               return Ok (F.Value);
            end;
         end if;
         declare
            F : constant Error := Phase_Compositions (X, K, A (2), L, V);
            I : constant Natural := Natural (A (3));
         begin
            return
              (if F.Kind /= Success
               then Bad (F)
               else
                 Ok
                   (if I < X'Length then L (I + 1) else V (I - X'Length + 1)));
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
            A
              (Got.Failures = 0,
               Path & " " & Name & " fault at" & Got.First_Fault'Image);
            A
              (Got.Rows = Rows and Got.Error_Rows = Errors and Got.X_Rows = Xs,
               Name & " coverage");
         end;
      end Replay;
      function Num (T : Table; Row, Col : Positive) return Real
      is (Real (Number (T, Row, Col)));
      procedure Second_Replay is
         T              : constant Table := Read (Second_Path);
         Values, Errors : Natural := 0;
      begin
         Selected := 1;
         for Row in 1 .. Row_Count (T) loop
            declare
               A    : constant R.Real_Array :=
                 [Num (T, Row, 2), Num (T, Row, 3), Num (T, Row, 4)];
               Got  : constant R.Outcome := Call (A);
               Want : constant String := Field (T, Row, 5);
            begin
               if Got.Error_Length > 0 then
                  A (Got.Error = Want, "d2 error");
                  Errors := Errors + 1;
               else
                  A
                    (abs (Long_Float (Got.Value) - Number (Want))
                     <= Number (T, Row, 7)
                        * Long_Float (Ops.Epsilon)
                        * Number (T, Row, 6),
                     "d2 bound");
                  Values := Values + 1;
               end if;
            end;
         end loop;
         A (Values = 160 and Errors = 5, "d2 coverage");
      end Second_Replay;
      function Build
        (C : N.Component_View; F : Family; K : N.Real_View := null) return Mix;
      function Build
        (C : N.Component_View; F : Family; K : N.Real_View := null) return Mix
      is
         V     : Mix;
         Fault : constant Error := New_Mixture (F, C, K, V);
      begin
         A (Fault.Kind = Success, "valid mixture");
         return V;
      end Build;
      function Params (V : Mix; X : Vec; T : Real; W : in out Vec) return Par;
      function Params (V : Mix; X : Vec; T : Real; W : in out Vec) return Par
      is
         P : Par;
         F : constant Error := Mixture_Params (V, X, T, W, P);
      begin
         A (F.Kind = Success, "valid parameters");
         return P;
      end Params;
      procedure Root_Properties is
         L, V : Vec (7 .. 10) := [others => 7.0];
         Z    : constant Vec := [0.5, 0.5, 0.0];
         K    : constant Vec := [2.0, 0.5, 3.0];
         F    : constant Error := Phase_Compositions (Z, K, -0.5, L, V);
      begin
         A
           (F.Kind = Success
            and L (9) = 0.0
            and V (9) = 0.0
            and L (10) = 7.0
            and V (10) = 7.0,
            "zero feed, tails");
         A
           (Rachford_Rice (Z, K).Value
            = Rachford_Rice ([2.0, 2.0, 0.0], K).Value,
            "scale");
         for Pair in 1 .. 3 loop
            declare
               Ks  : constant Vec :=
                 (case Pair is
                    when 1      => [2.0, 0.5],
                    when 2      => [10.0, 0.1],
                    when others => [1.5, 0.2]);
               Inv : constant Vec := [for Ki of Ks => 1.0 / Ki];
            begin
               A
                 (Near
                    (Rachford_Rice ([0.5, 0.5], Inv).Value,
                     1.0 - Rachford_Rice ([0.5, 0.5], Ks).Value),
                  "reciprocal");
            end;
         end loop;
         A
           (Rachford_Rice ([0.5, 0.5], [1.2, 0.1]).Value < 0.0
            and Rachford_Rice ([0.5, 0.5], [1.0 / 1.2, 10.0]).Value > 1.0,
            "negative flash");
      end Root_Properties;
      procedure Input_Properties is
         Nan  : constant Real := Real (Number ("nan"));
         L, V : Vec (1 .. 2) := [others => 7.0];
         Z    : constant Vec := [0.5, 0.5];
      begin
         for Id in 1 .. 5 loop
            declare
               Beta : constant Real :=
                 (case Id is
                    when 1      => Nan,
                    when 5      => -1.0,
                    when others => 2.0);
               Nx   : constant Natural :=
                 (if Id = 1 then 0 elsif Id = 2 then 1 else 2);
               Ny   : constant Natural :=
                 (if Id < 3 then 0 elsif Id = 3 then 1 else 2);
               F    : constant Error :=
                 Phase_Compositions
                   (Z, [2.0, 0.5], Beta, L (1 .. Nx), V (1 .. Ny));
            begin
               A
                 (F.Name
                  = (case Id is
                       when 2      => "x",
                       when 3      => "y",
                       when others => "v"),
                  "error order");
               A (L = [7.0, 7.0] and V = L, "no writes on error");
            end;
         end loop;
         A
           (Rachford_Rice ([1.0, 0.0], [2.0, 0.5]).Fault.Name = "k",
            "zero feed straddle");
      end Input_Properties;
      procedure Feed_And_K_Checks is
         Nan            : constant Real := Real (Number ("nan"));
         Inf            : constant Real := Real (Number ("inf"));
         procedure Check (Z, K : Vec; Name, Reason : String);
         procedure Check (Z, K : Vec; Name, Reason : String) is
            Root : constant Scalar := Rachford_Rice (Z, K);
            L, V : Vec (1 .. Z'Length) := [others => 7.0];
            F    : constant Error := Phase_Compositions (Z, K, Nan, L, V);
         begin
    
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 9805 bytes)
