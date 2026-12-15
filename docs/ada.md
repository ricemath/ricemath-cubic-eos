# Ada user guide for ricemath_cubic_eos

**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library helps you calculate how gases and liquids behave.
It finds the pressure in a tank or the space that a fluid needs.
It can also estimate how much of a mixture becomes gas at a set pressure and temperature.
Engineers and scientists can use it in their own Ada programs.
You must supply the properties of each substance in the mixture.
The library has no table of substance properties.
It is written in Ada 2022 and has no library dependency.

## Install

With Alire, add the crate to your project:

```sh
alr with ricemath_cubic_eos
```

From a clone of the repository, add the project file to your own project file:

```ada
with "path/to/ricemath-cubic-eos/ada/ricemath_cubic_eos.gpr";
```

Build with `gprbuild -P your_project.gpr`. The library uses `Ada 2022` (`-gnat2022`).
The tests need AUnit; the library does not.

## Use

Every function is in a generic package. The package takes a real type and an instance of
`Ricemath_Cubic_Eos.Numerics` for that type. The root package has ready instances:
`Float_32` for `Float` and `Float_64` for `Long_Float`.

```ada
with Ricemath_Cubic_Eos;        use Ricemath_Cubic_Eos;
with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Roots;
with Ricemath_Cubic_Eos.Volume;
with Ricemath_Cubic_Eos.Fugacity;
with Ricemath_Cubic_Eos.Residual;
with Ricemath_Cubic_Eos.Rachford_Rice;
with Ricemath_Cubic_Eos.Wilson;
with Ricemath_Cubic_Eos.Flash;

package N renames Ricemath_Cubic_Eos.Float_64;
package E  is new Ricemath_Cubic_Eos.Eos (Long_Float, N);
package M  is new Ricemath_Cubic_Eos.Mixing (Long_Float, N);
package Z  is new Ricemath_Cubic_Eos.Roots (Long_Float, N);
package V  is new Ricemath_Cubic_Eos.Volume (Long_Float, N);
package F  is new Ricemath_Cubic_Eos.Fugacity (Long_Float, N);
package R  is new Ricemath_Cubic_Eos.Residual (Long_Float, N);
package RR is new Ricemath_Cubic_Eos.Rachford_Rice (Long_Float, N);
package W  is new Ricemath_Cubic_Eos.Wilson (Long_Float, N);
package Fl is new Ricemath_Cubic_Eos.Flash (Long_Float, N);
```

The examples below use these names. Arrays are `N.Real_Array`, and a substance is an
`N.Component` with the fields `Tc` (K), `Pc` (Pa) and `Omega` (no unit).
A model is a `Family`: `Van_Der_Waals`, `Srk`, `Pr` or `Pr78`.
A mixture borrows its component array and its `Kij` array, so keep both alive
(declare them at package level, as in the example below).
Functions that need scratch space take a `Work` array that you supply.
The library never allocates. `Mix_Work` is 3 and `Flash_Work` is 6 (entries for each substance).

## Errors

A function returns either an `Error` or an `N.Scalar_Result`. Check `Kind` first.

| Kind | Meaning |
|---|---|
| `Success` | The call worked. A `Scalar_Result` then holds `Value`. |
| `Invalid_Input` | An input broke a rule. `Name` names the first bad input. |
| `No_Value` | The result is not finite, or no physical root exists. |
| `No_Convergence` | An iteration used all its steps. |

`Display (Fault)` gives the same text as the Rust library, for example
`invalid input omega: must be finite and in [-1, 3]`. Read `Fault` only when `Kind` is not `Success`.

## Example

The program in [ada/examples/cubic_example.adb](../ada/examples/cubic_example.adb) uses the main
functions and one error case. Build it with `gprbuild -P ada/examples/examples.gpr`.
An AUnit test keeps the code and the output below equal to the files.

<!-- example code of ada/examples/cubic_example.adb -->
```ada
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
```

The two components are illustrative inputs, not data for real substances.
The last call gives an error, because `Omega` 5.0 is outside [-1, 3].

<!-- expected output of ada/examples/cubic_example.adb -->
```text
omega_a 0.421875
pure_b 0.000042928
pressure 2262562.2
z_vapor 0.960452
m_factor invalid input omega: must be finite and in [-1, 3]
```

## Functions

Not in this language: wilson_bubble_pressure, wilson_bubble_temperature, wilson_dew_pressure, wilson_dew_temperature, wilson_vapor_fraction, wilson_flash, tangent_plane_distance, stability_test, saturation_pressure, saturation_z, saturation_temperature, bubble_pressure, dew_pressure, m_factor_batch, alpha_batch, ln_phi_shift_batch, force_scalar_kernel.

Each section gives the Ada call, the units, the errors and an example.
A call that returns `Error` writes its results to `out` or `in out` parameters.
The Rust names are in the headings, so that you can find a function on the other pages.

### deltas, Deltas

**In plain words:** Gives the two constants that set the shape of the chosen pressure model. Use them when you build your own calculation.

**Ada call:** `function Deltas (Model : Family) return Delta_Pair` in `Eos`; the record has `D1` and `D2`.
**Units:** `Model` has no unit. The result is dimensionless.
**Errors:** None.

```ada
Pair : constant E.Delta_Pair := E.Deltas (Pr);
```

### Delta_Diff

**Ada call:** `function Delta_Diff (Model : Family) return Real` in `Eos`.
It gives d1 - d2, dimensionless, with no errors.

```ada
Gap : constant Long_Float := E.Delta_Diff (Srk);
```

### omega_a, Omega_A

**In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.

**Ada call:** `function Omega_A (Model : Family) return Real` in `Eos`.
**Units:** `Model` has no unit. The result is dimensionless.
**Errors:** None.

```ada
Oa : constant Long_Float := E.Omega_A (Van_Der_Waals);  --  0.421875
```

### omega_b, Omega_B

**In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.

**Ada call:** `function Omega_B (Model : Family) return Real` in `Eos`.
**Units:** `Model` has no unit. The result is dimensionless.
**Errors:** None.

```ada
Ob : constant Long_Float := E.Omega_B (Van_Der_Waals);  --  0.125
```

### m_factor, M_Factor

**In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.

**Ada call:** `function M_Factor (Model : Family; Omega : Real) return N.Scalar_Result` in `Eos`.
**Units:** `Omega` is the acentric factor, finite and in [-1, 3]. The result is dimensionless.
**Errors:** `Invalid_Input` named `omega`, also for `Van_Der_Waals`.

```ada
Check : constant N.Scalar_Result := E.M_Factor (Pr, 0.2);
```

### alpha, Alpha

**In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.

**Ada call:** `function Alpha (Model : Family; Omega, Tr : Real) return N.Scalar_Result` in `Eos`.
**Units:** `Omega` in [-1, 3]. `Tr` is T/Tc, finite and above 0. The result is dimensionless.
**Errors:** `Invalid_Input` for `omega` or `tr`, or when the root factor is not positive.

```ada
Check : constant N.Scalar_Result := E.Alpha (Pr, 0.2, 0.8);
```

### pure_a, Pure_A

**In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.

**Ada call:** `function Pure_A (Model : Family; Comp : N.Component; T : Real) return N.Scalar_Result` in `Eos`.
**Units:** `Tc` and `T` in K above 0, `Pc` in Pa above 0, `Omega` in [-1, 3]. The result is in Pa m^6/mol^2.
**Errors:** `Invalid_Input` for `tc`, `pc`, `omega`, `t` or a root factor that is not positive; `No_Value` for a result that is not finite.

```ada
A : constant N.Scalar_Result := E.Pure_A (Srk, (190.0, 4.6e6, 0.01), 150.0);
```

### pure_da_dt, Pure_Da_Dt

**In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.

**Ada call:** `function Pure_Da_Dt (Model : Family; Comp : N.Component; T : Real) return N.Scalar_Result` in `Eos`.
**Units:** As `Pure_A`. The result is in Pa m^6/(mol^2 K).
**Errors:** As `Pure_A`.

```ada
D : constant N.Scalar_Result := E.Pure_Da_Dt (Srk, (190.0, 4.6e6, 0.01), 150.0);
```

### pure_b, Pure_B

**In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.

**Ada call:** `function Pure_B (Model : Family; Comp : N.Component) return N.Scalar_Result` in `Eos`.
**Units:** `Tc` in K, `Pc` in Pa, `Omega` in [-1, 3]. The result is in m^3/mol.
**Errors:** `Invalid_Input` for `tc`, `pc` or `omega`; `No_Value` for a result that is not finite.

```ada
B : constant N.Scalar_Result := E.Pure_B (Pr, (190.0, 4.6e6, 0.01));
```

### log_term, Log_Term

**In plain words:** Gives the attraction part of a property calculation without losing small changes at low pressure. Use it when you build a residual-property calculation.

**Ada call:** `function Log_Term (State : N.Reduced; Model : Family; Z : Real) return Real` in `Eos`.
**Units:** `State.B` is dimensionless and 0 or more. `Z` is dimensionless and above `State.B`. The result is dimensionless.
**Errors:** None. It does not check its inputs. A bad input can give NaN or infinity.

```ada
L : constant Long_Float := E.Log_Term ((A => 0.06, B => 0.02), Pr, 0.95);
```

### ln_z_minus_b, Ln_Z_Minus_B

**In plain words:** Gives the particle-space part of a property calculation with care near ideal-gas behavior. Use it when you build a residual-property calculation.

**Ada call:** `function Ln_Z_Minus_B (State : N.Reduced; Z : Real) return Real` in `Eos`.
**Units:** `State.B` is dimensionless and 0 or more. `Z` is dimensionless and above `State.B`. The result is dimensionless.
**Errors:** None. It does not check its inputs.

```ada
L : constant Long_Float := E.Ln_Z_Minus_B ((A => 0.06, B => 0.02), 0.95);
```

## Mixtures and scaled parameters

### new, New_Mixture

**In plain words:** Checks your substance data and makes a mixture that other functions can use. Call it before you calculate mixture properties.

**Ada call:** `function New_Mixture (Model : Family; Comps : N.Component_View; Kij : N.Real_View; Mix : out N.Mixture) return Error` in `Mixing`.
**Units:** At least one component, each with finite `Tc` above 0 K, `Pc` above 0 Pa and `Omega` in [-1, 3]. `Kij` is empty (all zero) or has n * n finite entries below 1 in row order; it must be symmetric with a zero diagonal. The arrays must stay alive and unchanged while `Mix` is in use.
**Errors:** `Invalid_Input` for an empty component list, a bad component or a bad `kij`.

```ada
Fault : constant Error := M.New_Mixture (Pr, Comps'Access, Kij'Access, Mix);
```

### family, Model

**In plain words:** Tells you which model a mixture uses. Use it to select matching root calculations.

**Ada call:** `function Model (Mix : N.Mixture) return Family` in `Mixing`.
**Units:** `Mix` comes from `New_Mixture`. The result has no unit.
**Errors:** None.

```ada
Chosen : constant Family := M.Model (Mix);
```

### components, Components

**In plain words:** Gives you the original substance data in their input order. Use it to inspect the mixture inputs.

**Ada call:** `function Components (Mix : N.Mixture) return N.Component_View` in `Mixing`.
**Units:** `Mix` comes from `New_Mixture`. Each component keeps its input units.
**Errors:** None.

```ada
View : constant N.Component_View := M.Components (Mix);
```

### count, Count

**In plain words:** Tells you how many substances the mixture contains. Use it to size your arrays.

**Ada call:** `function Count (Mix : N.Mixture) return Natural` in `Mixing`.
**Units:** `Mix` comes from `New_Mixture`. The result is a count of 1 or more.
**Errors:** None.

```ada
Work : N.Real_Array (1 .. Mix_Work * M.Count (Mix));
```

### kij, Kij

**In plain words:** Gives the adjustment for attraction between two substances. Use it to inspect one pair in your mixture.

**Ada call:** `function Kij (Mix : N.Mixture; I, J : Natural) return Real` in `Mixing`.
**Units:** `I` and `J` are zero-based indices from 0 to n - 1. The result is dimensionless. It is zero for an empty table or a missing entry.
**Errors:** None. It does not check the indices.

```ada
Pair : constant Long_Float := M.Kij (Mix, 0, 1);
```
