# Ada user guide for ricemath_cubic_eos

**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cubic-eos/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cubic-eos/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cubic-eos/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cubic-eos/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)

## In plain words

This library helps you calculate how gases and liquids behave.
It finds the pressure in a tank or the space that a fluid needs.
It can also estimate how much of a mixture becomes gas at a set pressure and temperature.
Engineers and scientists can use it in their own Ada programs.
You must supply the properties of each substance in the mixture.
The library has no table of substance properties.
It is written in Ada 2022 and has no library dependency.

## Install

Make a copy of this repository. Then use one of these two ways.

With Alire, add the crate `ricemath_cubic_eos` (the name in `ada/alire.toml`) and point to the `ada` folder of the copy:

```sh
alr with ricemath_cubic_eos --use=<path of the copy>/ada
```

Or add the project file to your own project file:

```ada
with "path/to/ricemath-cubic-eos/ada/ricemath_cubic_eos.gpr";
```

The crate is not in the Alire index yet, so `alr with ricemath_cubic_eos` without `--use` does not work.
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

Not in this language: m_factor_batch, alpha_batch, ln_phi_shift_batch, force_scalar_kernel, critical_point, critical_point_from, phase_envelope, phase_envelope_with_options, ph_flash, ps_flash.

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

### mixture_params, Mixture_Params

**In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.

**Ada call:** `function Mixture_Params (Mix : N.Mixture; X : N.Real_Array; T : Real; Work : in out N.Real_Array; Params : out N.Mix_Params) return Error` in `Mixing`.
**Units:** `X` holds n finite amounts of 0 or more, with a sum above 0 (any unit; it is normalized). `T` is in K above 0. `Work` has at least `Mix_Work * n` entries. `Params.A` is in Pa m^6/mol^2, `Params.B` in m^3/mol and `Params.Da_Dt` in Pa m^6/(mol^2 K).
**Errors:** `Invalid_Input` for `x`, `t`, `work` or a root factor that is not positive; `No_Value` for a result that is not finite.

```ada
Fault : constant Error := M.Mixture_Params (Mix, X, 300.0, Work, Params);
```

### mixture_d2a_dt2, Mixture_D2a_Dt2

**In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.

**Ada call:** `function Mixture_D2a_Dt2 (Mix : N.Mixture; X : N.Real_Array; T : Real; Work : in out N.Real_Array) return N.Scalar_Result` in `Mixing`.
**Units:** As `Mixture_Params`. The result is in Pa m^6/(mol^2 K^2).
**Errors:** As `Mixture_Params`.

```ada
D2 : constant N.Scalar_Result := M.Mixture_D2a_Dt2 (Mix, X, 300.0, Work);
```

### reduced, Reduced

**In plain words:** Converts mixture values into the scale used by the root solvers. Use it with the same temperature that made the mixture values.

**Ada call:** `function Reduced (Params : N.Mix_Params; T, P : Real) return N.Reduced` in `Mixing`.
**Units:** `T` in K above 0, `P` in Pa above 0. `Da_Dt` is not used. The result has the dimensionless fields `A` and `B`.
**Errors:** None. It does not check its inputs. Bad inputs or overflow can give values that are not finite.

```ada
State : constant N.Reduced := M.Reduced (Params, 300.0, 1.0e6);
```

## Volumes and phase roots

### z_roots, Z_Roots

**In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.

**Ada call:** `function Z_Roots (Model : Family; A, B : Real; Result : out N.Roots) return Error` in `Roots`.
**Units:** `A` is finite and 0 or more. `B` is finite and above 0. Both are dimensionless. `Result.Count` is 1 to 3 and `Result.Z` holds that many values in ascending order; the other slots are zero.
**Errors:** `Invalid_Input` for `a` or `b`; `No_Value` when no root is above B or a root is not finite.

```ada
Fault : constant Error := Z.Z_Roots (Pr, 0.06, 0.02, Found);
```

### z_phase, Z_Phase

**In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.

**Ada call:** `function Z_Phase (Model : Family; A, B : Real; Choice : Phase) return N.Scalar_Result` in `Roots`.
**Units:** As `Z_Roots`. `Choice` is `Liquid` (smallest root), `Vapor` (largest root) or `Stable` (least residual Gibbs energy; the first root wins a tie).
**Errors:** As `Z_Roots`; `No_Value` also for a Gibbs energy that is not finite.

```ada
Zv : constant N.Scalar_Result := Z.Z_Phase (Pr, 0.06, 0.02, Vapor);
```

### pressure, Pressure

**In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.

**Ada call:** `function Pressure (Mix : N.Mixture; X : N.Real_Array; T, V : Real; Work : in out N.Real_Array) return N.Scalar_Result` in `Volume`.
**Units:** `T` in K above 0. `V` in m^3/mol, above 0 and above the mixture co-volume. `Work` as `Mixture_Params`. The result is in Pa and can be negative.
**Errors:** `Invalid_Input` for `x`, `t`, `v`, `work` or a bad mixture value; `No_Value` for a result that is not finite.

```ada
P : constant N.Scalar_Result := V.Pressure (Mix, X, 300.0, 0.001, Work);
```

### translated_volume, Translated_Volume

**In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.

**Ada call:** `function Translated_Volume (X, C : N.Real_Array; V : Real) return N.Scalar_Result` in `Volume`.
**Units:** `X` finite amounts of 0 or more with a sum above 0. `C` has one finite shift for each entry of `X`, in m^3/mol, either sign. `V` is in m^3/mol, either sign. The result is in m^3/mol.
**Errors:** `Invalid_Input` for `x`, `c` or `v`; `No_Value` for a result that is not finite.

```ada
Vs : constant N.Scalar_Result := V.Translated_Volume ([0.5, 0.5], [1.0e-6, 2.0e-6], 1.0e-3);
```

### ln_phi_shift, Ln_Phi_Shift

**In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.

**Ada call:** `function Ln_Phi_Shift (C, T, P : Real) return N.Scalar_Result` in `Volume`.
**Units:** `C` in m^3/mol, either sign. `T` in K above 0. `P` in Pa above 0. The result is dimensionless.
**Errors:** `Invalid_Input` for `c`, `t` or `p`; `No_Value` for a result that is not finite.

```ada
Shift : constant N.Scalar_Result := V.Ln_Phi_Shift (1.0e-6, 300.0, 1.0e6);
```

## Fugacity and residual properties

### ln_phi, Ln_Phi

**In plain words:** Finds how each substance departs from ideal-gas behavior in one phase. Use it to compare the tendency of substances to move between liquid and vapor.

**Ada call:** `function Ln_Phi (Mix : N.Mixture; X : N.Real_Array; T, P, Z : Real; Work, Output : in out N.Real_Array) return Error` in `Fugacity`.
**Units:** `X` as `Mixture_Params`. `T` in K above 0. `P` in Pa above 0. `Z` is dimensionless and above 0 and above B. `Work` has at least `Mix_Work * n` entries. `Output` has at least n entries and receives dimensionless values of ln phi.
**Errors:** `Invalid_Input` for `x`, `t`, `p`, `z`, `work` or `output`; `No_Value` for a result that is not finite.

```ada
Fault : constant Error := F.Ln_Phi (Mix, X, 300.0, 1.0e6, 0.96, Work, Output);
```

### residual_enthalpy, Residual_Enthalpy

**In plain words:** Finds the energy correction to an ideal-gas heat calculation. Add it to the ideal-gas enthalpy at the same temperature and pressure.

**Ada call:** `function Residual_Enthalpy (Mix : N.Mixture; X : N.Real_Array; T, P, Z : Real; Work : in out N.Real_Array) return N.Scalar_Result` in `Residual`.
**Units:** As `Ln_Phi`. The result is in J/mol.
**Errors:** `Invalid_Input` for `x`, `t`, `p`, `z`, `work` or a bad mixture value, in this order; `No_Value` for a result that is not finite.

```ada
H : constant N.Scalar_Result := R.Residual_Enthalpy (Mix, X, 300.0, 1.0e6, 0.96, Work);
```

### residual_entropy, Residual_Entropy

**In plain words:** Finds the entropy correction to an ideal-gas calculation. Add it to ideal-gas entropy at the same temperature and pressure.

**Ada call:** `function Residual_Entropy (Mix : N.Mixture; X : N.Real_Array; T, P, Z : Real; Work : in out N.Real_Array) return N.Scalar_Result` in `Residual`.
**Units:** As `Ln_Phi`. The result is in J/(mol K).
**Errors:** As `Residual_Enthalpy`.

```ada
S : constant N.Scalar_Result := R.Residual_Entropy (Mix, X, 300.0, 1.0e6, 0.96, Work);
```

### residual_gibbs, Residual_Gibbs

**In plain words:** Finds the energy correction used to compare phase states. Use it with the ideal-gas Gibbs energy at the same temperature and pressure.

**Ada call:** `function Residual_Gibbs (Mix : N.Mixture; X : N.Real_Array; T, P, Z : Real; Work : in out N.Real_Array) return N.Scalar_Result` in `Residual`.
**Units:** As `Ln_Phi`. The result is in J/mol.
**Errors:** As `Residual_Enthalpy`.

```ada
G : constant N.Scalar_Result := R.Residual_Gibbs (Mix, X, 300.0, 1.0e6, 0.96, Work);
```

## Phase amounts from supplied ratios

### rachford_rice, Rachford_Rice

**In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.

**Ada call:** `function Rachford_Rice (Z, K : N.Real_Array) return N.Scalar_Result` in `Rachford_Rice`.
**Units:** `Z` is a feed with one or more finite amounts of 0 or more and a sum above 0. `K` has one finite value above 0 for each entry of `Z`. The result is a dimensionless vapor fraction. It can be outside [0, 1].
**Errors:** `Invalid_Input` when the positive feed entries do not have K values both above and below 1; `No_Value` for a result that is not finite; `No_Convergence` after 200 steps.

```ada
Vf : constant N.Scalar_Result := RR.Rachford_Rice ([0.5, 0.5], [2.0, 0.5]);
```

### phase_compositions, Phase_Compositions

**In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.

**Ada call:** `function Phase_Compositions (Z, K : N.Real_Array; V : Real; X, Y : in out N.Real_Array) return Error` in `Rachford_Rice`.
**Units:** `Z` and `K` as `Rachford_Rice`. `V` is a finite vapor fraction; for each positive feed entry, 1 + V (K - 1) must be above 0. `X` and `Y` receive the liquid and vapor compositions. They need one slot for each feed entry.
**Errors:** `Invalid_Input` for the first bad input; `No_Value` for an output that is not finite.

```ada
Fault : constant Error := RR.Phase_Compositions ([0.5, 0.5], [2.0, 0.5], 0.4, X, Y);
```

## Wilson estimates

### wilson_k, Wilson_K

**In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.

**Ada call:** `function Wilson_K (Comp : N.Component; T, P : Real) return N.Scalar_Result` in `Wilson`.
**Units:** `Tc` and `T` in K above 0. `Pc` and `P` in Pa above 0. `Omega` in [-1, 3]. The result is dimensionless.
**Errors:** `Invalid_Input` for `tc`, `pc`, `omega`, `t` or `p`; `No_Value` for a result that is not finite.

```ada
K : constant N.Scalar_Result := W.Wilson_K ((190.0, 4.6e6, 0.01), 150.0, 1.0e6);
```

### wilson_ln_k, Wilson_Ln_K

**In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.

**Ada call:** `function Wilson_Ln_K (Comp : N.Component; T, P : Real) return N.Scalar_Result` in `Wilson`.
**Units:** As `Wilson_K`. The result is dimensionless.
**Errors:** As `Wilson_K`.

```ada
LnK : constant N.Scalar_Result := W.Wilson_Ln_K ((190.0, 4.6e6, 0.01), 150.0, 1.0e6);
```

### wilson_pressure, Wilson_Pressure

**In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.

**Ada call:** `function Wilson_Pressure (Comp : N.Component; T : Real) return N.Scalar_Result` in `Wilson`.
**Units:** `Tc` and `T` in K above 0. `Pc` in Pa above 0. `Omega` in [-1, 3]. The result is in Pa.
**Errors:** `Invalid_Input` for `tc`, `pc`, `omega` or `t`; `No_Value` for a result that is not finite.

```ada
Ps : constant N.Scalar_Result := W.Wilson_Pressure ((190.0, 4.6e6, 0.01), 150.0);
```

### wilson_bubble_pressure, Wilson_Bubble_Pressure

**In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**Ada call:** `function Wilson_Bubble_Pressure (Comps : N.Component_Array; X : N.Real_Array; T : Real) return N.Scalar_Result` in `Wilson`.
**Units:** `T` in K above 0. `X` holds one amount per component; the amounts are normalized. The result is in Pa.
**Errors:** `Invalid_Input` for `tc`, `pc`, `omega`, `x` or `t`, in this order; `No_Value` for a result that is not finite.

```ada
P : constant N.Scalar_Result :=
  W.Wilson_Bubble_Pressure ([(300.0, 4.0e6, 0.1)], [2.0], 300.0);
```

### wilson_dew_pressure, Wilson_Dew_Pressure

**In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**Ada call:** `function Wilson_Dew_Pressure (Comps : N.Component_Array; Y : N.Real_Array; T : Real) return N.Scalar_Result` in `Wilson`.
**Units:** As `Wilson_Bubble_Pressure`, with vapor amounts `Y`.
**Errors:** As `Wilson_Bubble_Pressure`; the bad input is named `y`.

```ada
P : constant N.Scalar_Result :=
  W.Wilson_Dew_Pressure ([(300.0, 4.0e6, 0.1)], [1.0], 300.0);
```

### wilson_vapor_fraction, Wilson_Vapor_Fraction

**In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.

**Ada call:** `function Wilson_Vapor_Fraction (Comps : N.Component_Array; Z : N.Real_Array; T, P : Real; K : in out N.Real_Array) return N.Scalar_Result` in `Wilson`.
**Units:** `T` in K, `P` in Pa. `K` receives one dimensionless K value per component. The result is dimensionless and can be outside 0 to 1.
**Errors:** `Invalid_Input` for `comps`, `z`, `t`, `p` or `k` (too short), in this order; the errors of `Wilson_K` and `Rachford_Rice` pass through.

```ada
V : constant N.Scalar_Result :=
  W.Wilson_Vapor_Fraction (Cs, [0.4, 0.6], 250.0, 5.0e5, K);
```

### wilson_flash, Wilson_Flash

**In plain words:** Estimates the vapor share and the contents of both phases. Use it for a quick separation estimate without an EOS equilibrium solve.

**Ada call:** `function Wilson_Flash (Comps : N.Component_Array; Z : N.Real_Array; T, P : Real; K, X, Y : in out N.Real_Array) return N.Scalar_Result` in `Wilson`.
**Units:** As `Wilson_Vapor_Fraction`. `X` and `Y` receive the dimensionless compositions.
**Errors:** As `Wilson_Vapor_Fraction`, then `x` or `y` (too short).

```ada
V : constant N.Scalar_Result :=
  W.Wilson_Flash (Cs, [0.4, 0.6], 250.0, 5.0e5, K, X, Y);
```

### wilson_bubble_temperature, Wilson_Bubble_Temperature

**In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**Ada call:** `function Wilson_Bubble_Temperature (Comps : N.Component_Array; X : N.Real_Array; P : Real) return N.Scalar_Result` in `Wilson`.
**Units:** `Tc` in K above 0. `Pc` and `P` in Pa above 0. `Omega` in [-1, 3]. `X` holds one amount of at least 0 for each component (normalized, sum above 0). The result is in K.
**Errors:** `Invalid_Input` for a component field, `x` or `p` (checked in this order); `No_Value` when no finite positive temperature exists; `No_Convergence` after 100 solver steps.

```ada
T : constant N.Scalar_Result :=
  W.Wilson_Bubble_Temperature ([(190.564, 4.5992e6, 0.01142)], [1.0], 1.0e6);
--  T.Value is about 148.787 K (row of tests/data/wilson_saturation.tsv)
```

### wilson_dew_temperature, Wilson_Dew_Temperature

**In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**Ada call:** `function Wilson_Dew_Temperature (Comps : N.Component_Array; Y : N.Real_Array; P : Real) return N.Scalar_Result` in `Wilson`.
**Units and errors:** As `Wilson_Bubble_Temperature`, with `Y` the vapor amounts (an invalid `Y` is named `y`).

```ada
T : constant N.Scalar_Result :=
  W.Wilson_Dew_Temperature ([(190.564, 4.5992e6, 0.01142)], [1.0], 1.0e6);
--  For one component the dew and bubble temperatures are equal.
```

### alpha_derivs, Alpha_Derivs

**In plain words:** Gives the temperature multiplier alpha of the attraction term and its first and second slope in temperature. Use it for the Redlich-Kwong 1949, Twu and Mathias-Copeman forms.

**Ada call:** `function Alpha_Derivs (Form : Alpha_Form; Tc, T : Real) return Derivs_Result` in `Alpha`. `Alpha_Form` has `Kind` (`Rk_1949`, `Twu`, `Mathias_Copeman`) and `P1`, `P2`, `P3` (L, M, N for Twu; c1, c2, c3 for Mathias-Copeman). The result holds `Item.Value`, `Item.D1` and `Item.D2`.
**Units:** `Tc` and `T` in K above 0. `Value` has no unit. `D1` in 1/K. `D2` in 1/K^2.
**Errors:** `Invalid_Input` for `tc`, `t`, a form parameter that is not finite (`l`, `m`, `n` or `c1`, `c2`, `c3`), or `t` when the Mathias-Copeman base is not above 0; `No_Value` when a result is not finite.

```ada
R : constant A.Derivs_Result :=
  A.Alpha_Derivs ((Kind => A.Rk_1949, others => <>), 190.6, 114.36);
--  R.Item.Value = 1.2909944487358, R.Item.D1 = -0.0056444318325
--  (row of tests/data/alpha.tsv)
```

### pure_a_derivs, Pure_A_Derivs

**In plain words:** Gives the attraction term a of a pure fluid and its first and second slope in temperature, for a chosen alpha form.

**Ada call:** `function Pure_A_Derivs (Model : Family; Comp : N.Component; T : Real; Form : Alpha_Form) return Derivs_Result` in `Alpha`.
**Units:** `Value` in Pa m^6/mol^2, `D1` in Pa m^6/(mol^2 K), `D2` in Pa m^6/(mol^2 K^2). `T` in K.
**Errors:** `Invalid_Input` for `tc`, `pc`, `omega` (checked first), then as `Alpha_Derivs`.

```ada
R : constant A.Derivs_Result :=
  A.Pure_A_Derivs (Srk, (190.6, 4.6e6, 0.011), 114.36, (Kind => A.Rk_1949, others => <>));
--  R.Item.Value = 0.30129834339970 (row of tests/data/alpha.tsv)
```

### Functions with another form in Ada

The Ada folder has `Pressure_Alpha`, `Z_Alpha`, `Ln_Phi_Alpha`, `Mixture_Pressure_Alpha`, `Mixture_Z_Alpha`, `Mixture_Ln_Phi_Alpha` (package `Alpha`), `Tangent_Plane_Distance`, `Stability_Test`, `Saturation_Pressure`, `Saturation_Z`, `Saturation_Temperature`, `Bubble_Pressure` and `Dew_Pressure` (package `Fugacity`), `Wilson_Bubble_Pressure`, `Wilson_Dew_Pressure`, `Wilson_Vapor_Fraction` and `Wilson_Flash` (package `Wilson`) and `Pt_Flash_Stable` (package `Flash`). The comment above each declaration in the spec gives the units and errors. Each is replayed against its file in `tests/data/`.

## Flash

### pt_flash, Pt_Flash

**In plain words:** Finds how a feed divides into liquid and vapor at a set pressure and temperature. Use it to estimate a separator outlet.

**Ada call:** `function Pt_Flash (Mix : N.Mixture; Z : N.Real_Array; T, P : Real; Work : in out N.Real_Array; X, Y : in out N.Real_Array; Result : out N.Flash) return Error` in `Flash`.
**Units:** `Z` is the feed (finite amounts of 0 or more, sum above 0). `T` in K above 0. `P` in Pa above 0. `Work` has at least `Flash_Work * n` entries. `X` and `Y` have at least n entries and receive the liquid and vapor compositions. `Result` holds `Phase` (`Liquid`, `Vapor`, `Two_Phase` or `Single`), the vapor fraction `V`, `Z_Liquid`, `Z_Vapor` and `Iterations`.
**Errors:** `Invalid_Input` for `z`, `t`, `p`, `work`, `x` or `y`, in this order; errors of the mixture, `Rachford_Rice`, `Z_Roots` and `Ln_Phi` pass through; `No_Value` for a result that is not finite; `No_Convergence` after 500 steps. `Single` marks a trivial solution and has a NaN vapor fraction. The flash does no stability test and can be slow near a critical point.

```ada
Fault : constant Error := Fl.Pt_Flash (Mix, Z, 250.0, 2.0e6, Work6, X, Y, Outcome);
```

### pt_flash_stable, Pt_Flash_Stable

**In plain words:** Divides a feed into liquid and vapor after a stability test. A stable feed gives one phase. Use it when you do not know if the feed splits.

**Ada call:** `function Pt_Flash_Stable (Mix : N.Mixture; Z : N.Real_Array; T, P : Real; Work : in out N.Real_Array; X, Y : in out N.Real_Array; Result : out N.Flash) return Error` in `Flash`.
**Units:** As `Pt_Flash`, but `Work` has at least `n * n + 12 * n` entries.
**Errors:** `Invalid_Input` for `z`, `t`, `p`, `work`, `x` or `y`, in this order; errors of `Stability_Test`, `Z_Phase` and `Ln_Phi` pass through; `No_Value` for a result that is not finite; `No_Convergence` for a failed line search or after 500 steps. A stable feed gives `Single` with a NaN vapor fraction.

```ada
Fault : constant Error := Fl.Pt_Flash_Stable (Mix, Z, 300.0, 1.0e6, Work, X, Y, Outcome);
```

### bubble_pressure, Bubble_Pressure

**In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.

**Ada call:** `function Bubble_Pressure (Mix : N.Mixture; X : N.Real_Array; T : Real; Work : in out N.Real_Array; Y : in out N.Real_Array) return N.Scalar_Result` in `Fugacity`.
**Units:** The result is in Pa. `X` holds liquid amounts (normalized). `T` in K above 0. `Work` has at least `Saturation_Work * n` entries. `Y` has at least n entries and receives the normalized incipient vapor.
**Errors:** `Invalid_Input` for `x`, `t`, `work` or `y`, in this order; errors of the mixture pass through; `No_Value` for a trivial solution, a result that is not finite, or `T` at or above `Tc` for one component; `No_Convergence` after 500 steps.

```ada
P : constant N.Scalar_Result := F.Bubble_Pressure (Mix, X, 300.0, Work, Y);
```

### dew_pressure, Dew_Pressure

**In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.

**Ada call:** `function Dew_Pressure (Mix : N.Mixture; Y : N.Real_Array; T : Real; Work : in out N.Real_Array; X : in out N.Real_Array) return N.Scalar_Result` in `Fugacity`.
**Units:** As `Bubble_Pressure`, with vapor amounts `Y`; `X` receives the normalized incipient liquid.
**Errors:** As `Bubble_Pressure`; the checks name `y`, `t`, `work` and `x` in this order.

```ada
P : constant N.Scalar_Result := F.Dew_Pressure (Mix, Y, 300.0, Work, X);
```

### tangent_plane_distance, Tangent_Plane_Distance

**In plain words:** Tests whether a proposed composition has an energy advantage over the feed. Use a negative result as evidence that the feed can separate.

**Ada call:** `function Tangent_Plane_Distance (Mix : N.Mixture; Z, W : N.Real_Array; T, P : Real; Work : in out N.Real_Array) return N.Scalar_Result` in `Fugacity`.
**Units:** `T` in K, `P` in Pa, both above 0. `Z` is the feed and `W` the trial amounts. `Work` has at least `5 * n` entries. The result has no unit.
**Errors:** `Invalid_Input` for `z`, `w`, `t`, `p` or `work`, in this order; `No_Value` for a trial amount above 0 where the feed is 0, or a result that is not finite.

```ada
D : constant N.Scalar_Result := F.Tangent_Plane_Distance (Mix, Z, W, 300.0, 1.0e6, Work);
```

### stability_test, Stability_Test

**In plain words:** Checks two trial splits for evidence that the feed can separate. Use it before accepting a single-phase state.

**Ada call:** `function Stability_Test (Mix : N.Mixture; Z : N.Real_Array; T, P : Real; Work : in out N.Real_Array; Output : in out N.Real_Array) return N.Scalar_Result` in `Fugacity`.
**Units:** `T` in K, `P` in Pa, both above 0. `Work` has at least `6 * n` entries. `Output` has at least n entries and receives the trial composition. The result is the lowest trial value; 0 is the trivial solution.
**Errors:** `Invalid_Input` for `z`, `t`, `p`, `work` or `out`, in this order; `No_Convergence` after 500 steps; `No_Value` for a result that is not finite.

```ada
V : constant N.Scalar_Result := F.Stability_Test (Mix, Z, 300.0, 1.0e6, Work, Trial);
```

### saturation_pressure, Saturation_Pressure

**In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.

**Ada call:** `function Saturation_Pressure (Model : Family; Comp : N.Component; T : Real) return N.Scalar_Result` in `Fugacity`.
**Units:** `T` in K above 0 and below `Comp.Tc`. The result is in Pa.
**Errors:** `Invalid_Input` for `tc`, `pc`, `omega` or `t`, in this order; `No_Value` for `T` at or above `Tc`, or no two roots; `No_Convergence` after 100 steps.

```ada
P : constant N.Scalar_Result := F.Saturation_Pressure (Pr, Comp, 140.0);
```

### saturation_z, Saturation_Z

**In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.

**Ada call:** `function Saturation_Z (Model : Family; Comp : N.Component; T : Real; Liquid, Vapor : out Real) return Error` in `Fugacity`.
**Units:** `T` in K. `Liquid` and `Vapor` are compressibility factors; both are 0.0 on an error.
**Errors:** As `Saturation_Pressure`.

```ada
Fault : constant Error := F.Saturation_Z (Pr, Comp, 140.0, Zl, Zv);
```

### saturation_temperature, Saturation_Temperature

**In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.

**Ada call:** `function Saturation_Temperature (Model : Family; Comp : N.Component; P : Real) return N.Scalar_Result` in `Fugacity`.
**Units:** `P` in Pa above 0 and below `Comp.Pc`. The result is in K.
**Errors:** `Invalid_Input` for `tc`, `pc`, `omega` or `p`, in this order; `No_Value` for `P` at or above `Pc`; `No_Convergence` after 100 steps.

```ada
T : constant N.Scalar_Result := F.Saturation_Temperature (Pr, Comp, 1.0e5);
```

## Number operations

These functions are in the generic package `Ricemath_Cubic_Eos.Float_Ops`. Make one instance for your real type:
`package Ops is new Ricemath_Cubic_Eos.Float_Ops (Long_Float);`. Each takes one number of the real type and has no error return.

### from_f64, From_F64

**In plain words:** Converts a number to the precision used by your calculation. Use it when a generic function needs a constant.

**Ada call:** `function From_F64 (V : Long_Float) return Real`. Any value is accepted. The units do not change.

```ada
C : constant Float := Ops32.From_F64 (0.1);
```

### to_f64, To_F64

**In plain words:** Converts a stored number to f64. Use it to inspect or report a generic result.

**Ada call:** `function To_F64 (X : Real) return Long_Float`. Any value is accepted. The units do not change.

```ada
D : constant Long_Float := Ops32.To_F64 (C);
```

### abs, Abs_Of

**In plain words:** Gives the size of a number without its sign. Use it to compare errors.

**Ada call:** `function Abs_Of (X : Real) return Real`. Any value is accepted. The units do not change.

```ada
A : constant Long_Float := Ops.Abs_Of (-2.5);
```

### sqrt, Sqrt

**In plain words:** Finds the nonnegative number whose square is your input. Use it in model calculations.

**Ada call:** `function Sqrt (X : Real) return Real`. Use a value of 0 or more for a real result. The result has the square root of the input units.

```ada
Root : constant Long_Float := Ops.Sqrt (2.0);
```

### cbrt, Cbrt

**In plain words:** Finds the number whose cube is your input. Use it when solving cubic expressions.

**Ada call:** `function Cbrt (X : Real) return Real`. Any value is accepted, also a negative one.

```ada
Root : constant Long_Float := Ops.Cbrt (-8.0);
```

### exp, Exp

**In plain words:** Converts a natural logarithm back to its value. Use it to recover K or phi from a log value.

**Ada call:** `function Exp (X : Real) return Real`. `X` and the result are dimensionless.

```ada
E1 : constant Long_Float := Ops.Exp (1.0);
```

### ln, Ln

**In plain words:** Finds the natural logarithm of a positive value. Use it to work with large ratios.

**Ada call:** `function Ln (X : Real) return Real`. Use a value above 0 for a finite result.

```ada
L : constant Long_Float := Ops.Ln (10.0);
```

### ln_1p, Ln_1p

**In plain words:** Finds the logarithm of one plus a small change. Use it to keep small changes accurate.

**Ada call:** `function Ln_1p (X : Real) return Real`. Use a value above -1 for a finite result.

```ada
L : constant Long_Float := Ops.Ln_1p (1.0e-9);
```

### cos, Cos

**In plain words:** Finds the cosine of an angle. Use it in the three-root cubic calculation.

**Ada call:** `function Cos (X : Real) return Real`. `X` is in radians.

```ada
C : constant Long_Float := Ops.Cos (0.5);
```

### acos, Acos

**In plain words:** Finds the angle with a given cosine. Use it in the three-root cubic calculation.

**Ada call:** `function Acos (X : Real) return Real`. Use a finite value in [-1, 1]. The result is in radians.

```ada
Angle : constant Long_Float := Ops.Acos (0.5);
```

### mul_add, Mul_Add

**In plain words:** Multiplies two numbers and adds a third with one final rounding. Use it to keep a small balance accurate.

**Ada call:** `function Mul_Add (X, A, B : Real) return Real`. It gives X * A + B. The product has the units of `B`.

```ada
Y : constant Long_Float := Ops.Mul_Add (2.0, 3.0, 1.0);
```

### is_finite, Is_Finite

**In plain words:** Tells you whether a number can be used as a finite value. Use it to detect infinity or an undefined result.

**Ada call:** `function Is_Finite (X : Real) return Boolean`. Any value is accepted.

```ada
Ok : constant Boolean := Ops.Is_Finite (1.0);
```

`Epsilon` in the same package returns the machine epsilon of the real type.

## Error and check helpers

These functions are in the root package and in `Eos`. Use `Invalid (Name, Reason)` and
`Failure (Kind, Reason)` to make an `Error`, and `Display` for its text. A `Batch_Error`
(name, expected length, got length) has its own `Display`. `Eos.Check_Fractions`,
`Eos.Check_Positive`, `Eos.Check_Component`, `Eos.Value` and `Eos.From_Error` are the checks that the other
packages share. Each returns an `Error` or a `Scalar_Result`; `Value` wraps a finite number,
and gives `No_Value` for any other number.

```ada
Text : constant String := Display (Invalid ("t", "must be above 0"));
```

## Numbers with an uncertainty

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use this and what the standard deviation means.

The plain calls above do not change. This section is for callers who have a
standard deviation for each input. Instantiate `Ricemath_Cubic_Eos.Uncertain`
over a `Wilson` instance. It adds `Measured` (`Value` and `Std_Dev`, in the units of
the input; a temperature deviation is a difference in K), `Measured_Component`,
`Result`, and `Image`. The calls keep the plain names and the plain argument order:

```ada
Plain : constant Float_64.Scalar_Result := Wilson_K (Comp, 150.0, 2.0e6);
Meas  : constant Result :=
  Wilson_K (Measured_Comp, (150.0, 0.5), (2.0e6, 1.0e4));
```

These Ada functions have an uncertainty form: `Wilson_K`, `Wilson_Ln_K`, `Wilson_Pressure`
(package `Uncertain`) and `M_Factor`, `Alpha`, `Pure_A`, `Pure_Da_Dt`, `Pure_B` (package `Uncertain_Eos`).
`Z_Roots` (with a root `Index`), `Z_Phase` and `Ln_Phi_Shift` (package `Uncertain_Roots`, see
`ada/examples/uncertain_roots_main.adb`) have an uncertainty form too. `Z_Roots` and `Z_Phase`
report `Unavailable` at a double root and when the chosen root changes within 2 standard deviations.
`Alpha_Derivs` and `Pure_A_Derivs` (package `Uncertain_Alpha`, see
`ada/examples/uncertain_alpha_main.adb`) have an uncertainty form too. Pick the output with
`Which` (`Value_Output`, `D1_Output` or `D2_Output`); each output has its own standard deviation
and gradient. For a Mathias-Copeman form within 2 standard deviations of `T = Tc`, an output that
steps across the switch is `Unavailable`.
The other C uncertainty forms have no Ada form, because their plain function is not in Ada:
`Pressure_Alpha`, `Z_Alpha`, `Ln_Phi_Alpha`, `Saturation_Pressure`, `Saturation_Z` and
`Saturation_Temperature`.

`Meas.Value` has the same bits as `Plain.Value`. `Meas.Std_Dev` and `Meas.Gradient`
hold the propagated deviation and the full gradient. Pass `Corr` (row-major, n by n) to
use correlations; the default is the identity. `Exact (X)` gives an input with no
deviation. A negative, infinite or NaN deviation gives `Invalid_Input` naming `std_dev`;
errors of the plain call are kept.

A successful result has a `Note`. `Near_Limit` means the interval of two standard
deviations around an input leaves its range; `Input` names the input and `Image` prints
`near_limit: <input>`. It is not an error. The example `ada/examples/uncertain_main.adb`
also calls the plain functions with unqualified literals. Plain calls do not change.

### ge_params

**In plain words:** Evaluates the interaction coefficient at the supplied temperature.

**Ada call:** `Mixing_Ge.Ge_Params`. Select `Vdw`, `Huron_Vidal` or `Wong_Sandler`. Supply components and the three interaction matrices, amounts, temperature, molar excess Gibbs energy and log activity coefficients. `Work` has four entries per component. `Params` receives A and B; Da_Dt is zero. Errors name components, matrices, x, t, ge, ln_gamma, work or kij; invalid mixed parameters give No_Value.

### ge_ln_phi

**In plain words:** Evaluates the interaction coefficient at the supplied temperature.

**Ada call:** `Mixing_Ge.Ge_Ln_Phi`. Supply the same state as `Ge_Params`, pressure and phase. `Output` receives one log fugacity coefficient per component and `Z` receives the phase root. Errors include those of `Ge_Params`, positive pressure, short output and root selection.

### full_phase_envelope

**In plain words:** Joins the bubble and dew curves at the critical point and refines their highest temperature and pressure.

**Ada call:** `Envelope.Full_Phase_Envelope`. Supply a checked mixture, positive amounts, seed temperature, `Full_Envelope_Options` and caller arrays. Work has at least `max(Envelope.Work_Size(n), Envelope.C.Work_Size(n))` entries. Output arrays have capacity for `2*Points+1` points and n fractions per point. `Full_Envelope_Summary` holds Written, the zero-based Critical_Index, Critical, Max_Temperature and Max_Pressure. Interior extrema are refined. An unsuccessful trace returns an error with the valid prefix count.

### kij_value

**In plain words:** Evaluates the interaction coefficient at the supplied temperature.

**Ada call:** `Mixing.Kij_Value`. Supply Ka, Kb, Kc, component count, zero-based I and J, and positive temperature in K. The unchecked result is Ka + Kb*T + Kc/T; an index outside the matrix returns zero.

## Release notes

Version 0.1.1 is the first Ada release. It gives the model constants, pure and mixture
parameters, the cubic roots, pressure and volume shift, fugacity, residual properties, the
Rachford-Rice solution, the Wilson estimates and the pressure-temperature flash.
For `Float` and `Long_Float`, results lie within the test bounds of the Rust library. They can
differ from Rust in the last bits. Saturation, stability and batch functions are not in this release.

## Licence

You can use the library under the MIT licence or the Apache Licence 2.0, at your option.

## Help

Ask for help or report a fault in the [issue tracker](https://github.com/ricemath/ricemath-cubic-eos/issues).
Package page: https://ricemath.com/cubiceos.

## Technical notes

Run the Ada checks from the repository root with `tools/gate.sh`. The Ada steps build the library
with warnings as errors, check the format, run `gnatcheck` and the SPARK proof, and run the AUnit tests
for `Float` and `Long_Float`. The tests check that this page holds the example code and its output,
that every public function has a section, and the fields of `ada/alire.toml`.
A missing gnatformat, gnatcheck or gnatprove prints SKIPPED. A missing gprbuild or AUnit project (`aunit.gpr`, searched in `/usr/share/gpr`, `/usr/local/share/gpr` and `$HOME/.local/share/gpr`) fails the AUnit step and names the tool. The gate prints the count of the Ada tests that ran. Build output goes to `target/ada` (set `ADA_BUILD_ROOT` to change it).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
