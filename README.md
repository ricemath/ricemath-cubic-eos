# ricemath-cubic-eos

**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cubic-eos/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cubic-eos/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cubic-eos/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cubic-eos/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)

This library helps you calculate how gases and liquids behave.
It helps you find the pressure in a tank or the space that a gas or liquid needs.
It can also estimate how much of a mixture becomes gas when you cool it.
Engineers and scientists can use it in their own programs.
For example, an engineer can estimate how much liquid forms when a gas mixture cools in a tank.
You must supply the properties of each substance in the mixture.
The library has no table of substance properties.

- `no_std` means the crate can run without the Rust standard library. Disable the default `std` feature.
- No memory allocation: you supply all work and output slices. A slice borrows a sequence of values.
- No unsafe code with the default features.
- `f32` and `f64` give about seven and sixteen significant digits. The sealed `Float` trait supplies their number operations. You cannot implement it for other types.
- Same bits on every platform: logarithms, roots and other elementary math use `libm`. The crate has two dependencies: `libm`, for the elementary functions, and `ricemath-core`, for the measured-value and fraction types used by the uncertain API.
- No component data: the caller supplies all component constants.

## Install

Run this command in your project:

```sh
cargo add ricemath-cubic-eos
```

Or add this line to `Cargo.toml`:

```toml
[dependencies]
ricemath-cubic-eos = "0.1"
```

- Versions: the crate needs Rust 1.85 or newer (edition 2024). The newest release on crates.io is 0.1.2.
- Platforms: the default build is plain Rust with no unsafe code. It gives the same bits on every platform.
- `no_std`: use `default-features = false` in the dependency.

### Optional SIMD batch functions

Enable the feature in `Cargo.toml`:

```toml
[dependencies]
ricemath-cubic-eos = { version = "0.1", features = ["simd"] }
```

The `simd` feature is off by default. It gives the batch functions NEON kernels on ARM64.
x86-64 and other targets use the scalar kernels: every AVX2 kernel was slower than the plain loop
and was removed (see `docs/benchmarks.md`).
The batch functions are `batch::m_factor_batch`, `batch::alpha_batch` and
`batch::ln_phi_shift_batch`. They support `f32` and `f64`.
Each result has the same bits as the scalar functions. Errors also match for each element.
The SIMD kernels use unsafe processor instructions. The default build forbids unsafe code.
Speed depends on the function and batch size. See the [measured results](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/benchmarks.md).

Import the crate in your code:

```rust
use ricemath_cubic_eos as eos;
```

Other languages use the same method in the same repository. Use the Languages line at the top of this page. Python: `pip install pyrmathcubiceos`. JavaScript: `npm install @ricemath/cubic-eos`. Perl: `cpanm Math::RiceMath::CubicEos` ([install instructions](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md)).

## Quick start

The component constants in these programs are example inputs. They are not a property database.

### A program that gets a result

This program uses the Peng-Robinson pressure model. It calculates the vapor (gas) compressibility factor `Z`.
This factor compares the molar volume with that of an ideal gas, which ignores particle size and attraction.
Molar volume means volume per mole (amount of substance).
The factor has no unit; this is called dimensionless.
The temperature is 300 kelvin (K). The pressure is 5 million pascals (Pa), or 5 MPa.

```rust
use ricemath_cubic_eos as eos;

fn main() -> Result<(), eos::Error> {
    let comps = [eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    }];
    let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
    let mut work = [0.0; eos::MIX_WORK];
    let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
    let r = params.reduced(300.0, 5e6);
    let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
    println!("Z = {z}");
    Ok(())
}
```

```text
Z = 0.9018278227398957
```

### A program that shows an error

This program gives a negative temperature. The function returns an error, and the program prints it.

```rust
use ricemath_cubic_eos as eos;

fn main() {
    let comp = eos::Component {
        tc: 190.564_f64,
        pc: 4.5992e6,
        omega: 0.011_42,
    };
    match eos::pure_a(eos::Family::Pr, &comp, -5.0) {
        Ok(a) => println!("a = {a}"),
        Err(e) => println!("error: {e}"),
    }
}
```

```text
error: invalid input t: must be finite and greater than 0
```

## Functions

Words used in this reference:

- **Fluid:** a gas or a liquid.
- **Component:** one substance in a mixture.
- **Mole (mol):** a unit for an amount of substance, based on the number of particles.
- **Mole fraction:** a component's share of the total amount, counted in moles.
- **Composition:** the amounts or mole fractions of all components.
- **Feed:** the mixture before it separates.
- **Separator:** a container with separate outlets for liquid and vapor.
- **Phase:** a part of a fluid with one physical form, such as liquid or gas.
- **Vapor:** the gas phase of a substance that can also be liquid.
- **Equilibrium:** a state with no net transfer of a component between phases.
- **Equation of state (EOS):** a mathematical model that relates pressure, temperature and volume.
- **Cubic:** a model whose volume equation has a highest power of three.
- **Family:** one model choice, named van der Waals, SRK, PR or PR78 in this library.
- **SRK:** the Soave-Redlich-Kwong model.
- **PR:** the Peng-Robinson model.
- **PR78:** the Peng-Robinson model with a revised rule for some substances.
- **Critical point:** the temperature and pressure where liquid and vapor become the same phase.
- **Acentric factor (omega):** a number that describes a substance's vapor-pressure behavior.
- **Attraction parameter (a):** a model value that describes forces that draw particles together.
- **Co-volume (b):** a model value that accounts for the space taken by particles.
- **Alpha:** the multiplier that changes attraction with temperature.
- **Root factor:** the positive square root of alpha used by this model.
- **Binary interaction (kij):** a supplied adjustment for the attraction between two components.
- **Reduced parameters (A and B):** versions of a and b scaled by pressure and temperature, with no units.
- **Compressibility factor (Z):** a ratio that compares a fluid's molar volume with that of an ideal gas.
- **Ideal gas:** a reference model that ignores particle size and attraction.
- **Root:** a value that satisfies an equation.
- **Stable root:** the available root with the least Gibbs energy in the model.
- **Fugacity coefficient (phi):** a factor that corrects ideal-gas behavior in phase-equilibrium calculations.
- **Natural logarithm (ln):** a logarithm with base e, where e is about 2.718.
- **Enthalpy:** an energy measure used to calculate heat transfer at constant pressure.
- **Entropy:** a property used to track energy spread and reversible heat transfer.
- **Helmholtz energy:** an energy measure used at fixed temperature and volume.
- **Gas constant:** the constant that relates pressure, volume, amount and temperature in an ideal gas.
- **Geometric mean:** the square root of the product of two values.
- **Deflation:** removal of a known root to reduce the degree of an equation.
- **Polynomial:** a sum of terms with whole-number powers of a variable.
- **Iteration:** one repeat of a solver update.
- **Convergence:** a solver reaching its required small change or error.
- **Gibbs energy:** an energy measure used to compare equilibrium states at fixed temperature and pressure.
- **Residual property:** the difference from the ideal gas at the same temperature and pressure.
- **Derivative:** the rate at which one value changes as another value changes.
- **Tangent-plane distance:** a dimensionless energy test that compares a trial composition with the feed.
- **Bubble point:** the state where the first vapor forms from a liquid.
- **Dew point:** the state where the first liquid forms from a vapor.
- **Saturation:** the state where liquid and vapor coexist in equilibrium.
- **K value:** the ratio of a component's vapor mole fraction to its liquid mole fraction.
- **Wilson estimate:** a quick estimate of K values from supplied critical properties and omega.
- **Rachford-Rice equation:** the amount balance used to find the vapor share from K values.
- **Flash:** a calculation of the liquid and vapor shares and their compositions.
- **PT flash:** a flash at a specified pressure and temperature.
- **Negative flash:** an extended balance calculation whose vapor share can be outside zero to one.
- **Successive substitution:** a method that repeatedly updates estimates from the previous result.
- **Newton step:** a solver update that uses a derivative to choose the next estimate.
- **Bisection:** a solver step that halves an interval containing a solution.
- **Volume translation:** a supplied shift of the model's molar volume.
- **Molar volume:** volume per mole, in cubic metres per mole (m³/mol).
- **Kelvin (K):** the unit of absolute temperature; do not supply degrees Celsius.
- **Pascal (Pa):** the pressure unit; do not supply bar.
- **Joule (J):** a unit of energy.
- **Cosine:** a ratio of the side next to an angle to the longest side in a right triangle.
- **Pi:** the ratio of a circle's circumference to its diameter.
- **Radian (rad):** an angle unit, with a full turn equal to twice pi.
- **Dimensionless (1):** a value with no physical unit.
- **Finite:** a value that is neither infinity nor NaN, which means an undefined number.
- **Slice:** a borrowed array of values supplied by the caller.
- **Work slice:** a caller-owned slice used for temporary values.
- **f32 and f64:** Rust number types with about seven and sixteen significant decimal digits.
- **Float:** the library trait that provides number operations for f32 and f64.
- **libm:** the math library used for the elementary number operations.


The tables below are the index. Each name links to its section. `1` means dimensionless; `T` is temperature, `P` pressure, `v` molar volume, `x` composition, and `K` the vapor/liquid mole-fraction ratio. All free functions are re-exported by the crate root. Some functions are in a module (`fugacity`, `wilson` or `mixing`); the section names the module.

- [`omega_a`](#omega_a): returns Attraction constant Ωa (1); inputs Family. Critical cubic triple-root constant; returns a scalar.
- [`omega_b`](#omega_b): returns Covolume constant Ωb (1); inputs Family. Critical cubic triple-root constant; returns a scalar.
- [`m_factor`](#m_factor): returns Alpha factor m (1); inputs Family, omega (1). PR78 switches polynomial above omega = 0.491.
- [`alpha`](#alpha): returns Attraction multiplier (1); inputs Family, omega (1), T/Tc (1). Soave or Peng-Robinson alpha; van der Waals gives one.
- [`pure_a`](#pure_a): returns Attraction a (Pa m⁶/mol²); inputs Family, component, T (K). Includes alpha(T).
- [`pure_da_dt`](#pure_da_dt): returns da/dT (Pa m⁶/(mol² K)); inputs Family, component, T (K). Analytic temperature derivative.
- [`pure_b`](#pure_b): returns Covolume b (m³/mol); inputs Family, component. Independent of temperature.
- [`mixture_params`](#mixture_params): returns a (Pa m⁶/mol²), b (m³/mol), da/dT (Pa m⁶/(mol² K)); inputs mix, x (1), T (K), work. One-fluid geometric-mean mixing; work ≥ MIX_WORK × n.
- [`z_roots`](#z_roots): returns Root count and Z roots (1); inputs Family, reduced A and B (1). Keeps real roots Z > B, ascending; Cardano/trigonometric method.
- [`z_phase`](#z_phase): returns Selected Z (1); inputs Family, reduced A and B (1), phase. Liquid: smallest; vapor: largest; stable: least residual Gibbs energy.
- [`ln_phi`](#ln_phi): writes ln φᵢ (1); inputs mix, x (1), T (K), P (Pa), Z (1), work, out. Natural log of component fugacity coefficients; requires Z > B.
- [`residual_enthalpy`](#residual_enthalpy): returns Departure enthalpy (J/mol); inputs mix, x (1), T (K), P (Pa), Z (1), work. Relative to ideal gas at the same T and P.
- [`residual_entropy`](#residual_entropy): returns Departure entropy (J/(mol K)); inputs mix, x (1), T (K), P (Pa), Z (1), work. Relative to ideal gas at the same T and P.
- [`residual_gibbs`](#residual_gibbs): returns Departure Gibbs energy (J/mol); inputs mix, x (1), T (K), P (Pa), Z (1), work. On a root, g_res/(RT) = sum xᵢ ln φᵢ.
- [`pressure`](#pressure): returns P (Pa); inputs mix, x (1), T (K), v (m³/mol), work. Untranslated EOS; requires v > b.
- [`translated_volume`](#translated_volume): returns Shifted v (m³/mol); inputs x (1), shifts cᵢ (m³/mol), v (m³/mol). Peneloux form v − sum xᵢ cᵢ; shifts are caller inputs.
- [`ln_phi_shift`](#ln_phi_shift): returns Additive correction to ln φᵢ (1); inputs cᵢ (m³/mol), T (K), P (Pa). −cᵢ P/(RT).
- [`rachford_rice`](#rachford_rice): returns Vapor fraction V (1); inputs Feed z (1), Kᵢ (1). Guarded Newton/bisection; unconstrained V may lie outside [0, 1].
- [`phase_compositions`](#phase_compositions): writes liquid x and vapor y (1); inputs Feed z (1), Kᵢ (1), V (1), out x/y. Rachford-Rice material balance; output slices need n entries.
- [`wilson_k`](#wilson_k): returns K estimate (1); inputs Component, T (K), P (Pa). Wilson correlation; starts the flash.
- [`wilson_ln_k`](#wilson_ln_k): returns Natural log of K estimate (1); inputs Component, T (K), P (Pa). Logarithmic Wilson form.
- [`wilson_pressure`](#wilson_pressure): returns Estimated vapor pressure (Pa); inputs Component, T (K). Pressure where the Wilson K estimate is one.
- [`pt_flash`](#pt_flash): returns Phase, V (1), liquid/vapor Z (1), iteration count; writes x/y (1); inputs mix, feed z (1), T (K), P (Pa), work, out x/y. Successive substitution; work ≥ FLASH_WORK × n.

The root also exports supporting types, `Float`, `GAS_CONSTANT` (J/(mol K)), `MIX_WORK`,
`FLASH_WORK` and `VERSION`. Public methods on those types are:

- [`Family::deltas`](#deltas): returns d1, d2 (1); inputs Family. Shape constants.
- [`Reduced::log_term`](#log_term): returns L (1); inputs Reduced A/B (1), family, Z (1). Stable logarithmic attraction term.
- [`Reduced::ln_z_minus_b`](#ln_z_minus_b): returns ln(Z − B) (1); inputs Reduced B (1), Z (1). Stable logarithm near the ideal gas.
- [`Mixture::new`](#new): returns Validated mixture; inputs Family, components, kij (1). Borrows caller slices.
- [`Mixture::family`](#family): returns Family; inputs Mixture. EOS family.
- [`Mixture::components`](#components): returns Components: tc (K), pc (Pa), omega (1); inputs Mixture. Borrowed component slice.
- [`Mixture::count`](#count): returns Component count; inputs Mixture. Number of components.
- [`Mixture::kij`](#kij): returns Interaction parameter (1); inputs Mixture, indices i/j. Zero for an omitted interaction matrix.
- [`MixParams::reduced`](#reduced): returns A, B (1); inputs Parameters, T (K), P (Pa). A = aP/(RT)²; B = bP/(RT).

More functions:

| Function | What it does |
|---|---|
| [`mixture_d2a_dt2`](#mixture_d2a_dt2) | Finds how the temperature rate of attraction itself changes. |
| [`wilson_bubble_pressure`](#wilson_bubble_pressure) | Estimates the pressure where the first vapor forms from a liquid. |
| [`wilson_bubble_temperature`](#wilson_bubble_temperature) | Estimates the temperature where the first vapor forms from a liquid. |
| [`wilson_dew_pressure`](#wilson_dew_pressure) | Estimates the pressure where the first liquid forms from a vapor. |
| [`wilson_dew_temperature`](#wilson_dew_temperature) | Estimates the temperature where the first liquid forms from a vapor. |
| [`wilson_vapor_fraction`](#wilson_vapor_fraction) | Estimates the vapor share from temperature, pressure and substance data. |
| [`wilson_flash`](#wilson_flash) | Estimates the vapor share and the contents of both phases. |
| [`tangent_plane_distance`](#tangent_plane_distance) | Tests whether a proposed composition has an energy advantage over the feed. |
| [`stability_test`](#stability_test) | Checks two trial splits for evidence that the feed can separate. |
| [`saturation_pressure`](#saturation_pressure) | Finds the pressure where a pure substance has liquid and vapor together. |
| [`saturation_z`](#saturation_z) | Finds the liquid and vapor volume factors where a pure substance boils. |
| [`saturation_temperature`](#saturation_temperature) | Finds the boiling temperature of a pure substance at a pressure. |
| [`bubble_pressure`](#bubble_pressure) | Finds the pressure where the first vapor forms from a liquid mixture. |
| [`dew_pressure`](#dew_pressure) | Finds the pressure where the first liquid forms from a vapor mixture. |
| [`from_f64`](#from_f64) | Converts a number to the precision used by your calculation. |
| [`to_f64`](#to_f64) | Converts a stored number to f64. |
| [`abs`](#abs) | Gives the size of a number without its sign. |
| [`sqrt`](#sqrt) | Finds the nonnegative number whose square is your input. |
| [`cbrt`](#cbrt) | Finds the number whose cube is your input. |
| [`exp`](#exp) | Converts a natural logarithm back to its value. |
| [`ln`](#ln) | Finds the natural logarithm of a positive value. |
| [`ln_1p`](#ln_1p) | Finds the logarithm of one plus a small change. |
| [`cos`](#cos) | Finds the cosine of an angle. |
| [`acos`](#acos) | Finds the angle with a given cosine. |
| [`mul_add`](#mul_add) | Multiplies two numbers and adds a third with one final rounding. |
| [`is_finite`](#is_finite) | Tells you whether a number can be used as a finite value. |

These guides show common tasks:

- [Compute pure and mixture EOS parameters](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/compute-pure-and-mixture-eos-parameters.md)
  with van der Waals one-fluid mixing and caller-supplied binary interactions.
- [Compute compressibility factors and fugacity](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/compute-compressibility-factors-and-fugacity.md)
  for liquid, vapor or the root with least residual Gibbs energy.
- [Compute residual enthalpy, entropy and Gibbs energy](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/compute-residual-properties.md).
- [Compute pressure and translated molar volume](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/compute-pressure-and-translated-volume.md)
  with the Peneloux volume shift.
- [Estimate Wilson K values and solve Rachford-Rice](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/estimate-k-values-and-solve-rachford-rice.md).
- [Compute a PT flash](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/compute-pt-flash.md) by successive substitution.

The [guide index](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/index.md) maps questions and synonyms to these pages.

Use `f32` or `f64` for physical values in a call. Counts and indices use integer types.
A work slice holds temporary numbers; its entries have the units of the intermediate calculation.
Output slices can be partly written if a function returns an error.
The attraction root factor is `1 + m (1 - sqrt(t / tc))`; it must be positive when a function checks it.
`GAS_CONSTANT` is 8.31446261815324 J/(mol K).
`Family`, `Phase` and `FlashPhase` are non-exhaustive enums; keep a fallback arm when you match them.

Each section below has the same form. `f32` and `f64` work in every function through `Float`; `T` stands for either type.

### `deltas`

- **In plain words:** Gives the two constants that set the shape of the chosen pressure model. Use them when you build your own calculation.

- **Call:**

```rust
pub fn deltas<T: Float>(self) -> (T, T)
```

Method of `Family`.

- **Inputs:**

  - `self`: type `Family`; unit none. Any Family choice.

- **Result:** Type: `(T, T)`. Two dimensionless constants, d1 and d2.

  Types: `Family` is an enum with the choices `VanDerWaals`, `Srk`, `Pr` and `Pr78`. It has no unit.

- **Errors:** It has no error return.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let (d1, d2) = eos::Family::Pr.deltas::<f64>();
println!("d1 = {d1}, d2 = {d2}");
```

```text
d1 = 2.414213562373095, d2 = -0.41421356237309503
```

- **Method:** Selects stored constants for the family.

### `omega_a`

- **In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.

- **Call:**

```rust
pub fn omega_a<T: Float>(family: Family) -> T
```

- **Inputs:**

  - `family`: type `Family`; unit none. Any Family choice.

- **Result:** Type: `T`. The dimensionless attraction constant.

- **Errors:** It has no error return.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let oa: f64 = eos::omega_a(eos::Family::Pr);
println!("omega_a = {oa}");
```

```text
omega_a = 0.4572355289213822
```

- **Method:** Selects the family constant and rounds it to the chosen precision.

### `omega_b`

- **In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.

- **Call:**

```rust
pub fn omega_b<T: Float>(family: Family) -> T
```

- **Inputs:**

  - `family`: type `Family`; unit none. Any Family choice.

- **Result:** Type: `T`. The dimensionless co-volume constant.

- **Errors:** It has no error return.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let ob: f64 = eos::omega_b(eos::Family::Pr);
println!("omega_b = {ob}");
```

```text
omega_b = 0.07779607390388846
```

- **Method:** Selects the family constant and rounds it to the chosen precision.

### `m_factor`

- **In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.

- **Call:**

```rust
pub fn m_factor<T: Float>(family: Family, omega: T) -> Result<T, Error>
```

- **Inputs:**

  - `family`: type `Family`; unit none. Any Family choice.
  - `omega`: type `T`; unit 1. Finite acentric factor in [-1, 3].

- **Result:** Type: `T`. The dimensionless factor m.

  Types: fallible calls return `Result<value type, Error>`. `Ok` holds the result; `Err` holds an `Error`.
  `Error::InvalidInput` has `name: &'static str` (the input name) and `reason: &'static str` (what is wrong).
  `Error::NoValue` and `Error::NoConvergence` each have `reason: &'static str`. These text fields have no unit.
  `Error` is non-exhaustive; keep a fallback arm when you match its variants.

- **Errors:** `InvalidInput`: omega is not finite or is outside [-1, 3]. Supply a finite acentric factor in that range. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let m = eos::m_factor(eos::Family::Pr, 0.011_42_f64)?;
println!("m = {m}");
```

```text
m = 0.39221740720531195
```

- **Method:** Evaluates the family polynomial in f64 and rounds once; PR78 changes its rule above omega = 0.491.

### `alpha`

- **In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.

- **Call:**

```rust
pub fn alpha<T: Float>(
    family: Family,
    omega: T,
    tr: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `family`: type `Family`; unit none. Any Family choice.
  - `omega`: type `T`; unit 1. Finite acentric factor in [-1, 3].
  - `tr`: type `T`; unit 1. Finite temperature ratio T/Tc > 0; its root factor must be positive.

- **Result:** Type: `T`. The dimensionless attraction multiplier.

- **Errors:** `InvalidInput`: omega or tr breaks a stated limit, or the root factor is not positive. Correct omega or the temperature ratio. Overflow can give infinity without an error. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let a = eos::alpha(eos::Family::Pr, 0.011_42_f64, 0.8)?;
println!("alpha = {a}");
```

```text
alpha = 1.084529567345901
```

- **Method:** Squares the temperature root factor.

### `pure_a`

- **In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.

- **Call:**

```rust
pub fn pure_a<T: Float>(
    family: Family,
    comp: &Component<T>,
    t: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `family`: type `Family`; unit none. Any Family choice.
  - `comp`: type `&Component<T>`; unit mixed; see fields. Tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.
  - `t`: type `T`; unit K. Finite temperature > 0. The root factor must be positive.

- **Result:** Type: `T`. Attraction a in Pa m⁶/mol².

  Types: `Component<T>` has three public fields: `tc: T` (critical temperature, K), `pc: T` (critical pressure, Pa) and `omega: T` (acentric factor, 1).

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table, including a nonpositive attraction root factor. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comp =
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let a = eos::pure_a(eos::Family::Pr, &comp, 300.0)?;
println!("a = {a} Pa m^6/mol^2");
```

```text
a = 0.20220463615294132 Pa m^6/mol^2
```

- **Method:** Scales the critical attraction parameter by alpha.

### `pure_da_dt`

- **In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.

- **Call:**

```rust
pub fn pure_da_dt<T: Float>(
    family: Family,
    comp: &Component<T>,
    t: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `family`: type `Family`; unit none. Any Family choice.
  - `comp`: type `&Component<T>`; unit mixed; see fields. Tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.
  - `t`: type `T`; unit K. Finite temperature > 0. The root factor must be positive.

- **Result:** Type: `T`. The derivative da/dT in Pa m⁶/(mol² K).

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table, including a nonpositive attraction root factor. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comp =
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let d = eos::pure_da_dt(eos::Family::Pr, &comp, 300.0)?;
println!("da/dT = {d} Pa m^6/(mol^2 K)");
```

```text
da/dT = -0.0003685065770772211 Pa m^6/(mol^2 K)
```

- **Method:** Differentiates the attraction rule analytically.

### `pure_b`

- **In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.

- **Call:**

```rust
pub fn pure_b<T: Float>(
    family: Family,
    comp: &Component<T>,
) -> Result<T, Error>
```

- **Inputs:**

  - `family`: type `Family`; unit none. Any Family choice.
  - `comp`: type `&Component<T>`; unit mixed; see fields. Tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.

- **Result:** Type: `T`. Co-volume b in m³/mol.

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comp =
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let b = eos::pure_b(eos::Family::Pr, &comp)?;
println!("b = {b} m^3/mol");
```

```text
b = 0.00002680096489317975 m^3/mol
```

- **Method:** Scales the critical molar volume by the family constant.

### `new`

- **In plain words:** Checks your substance data and makes a mixture that other functions can use. Call it before you calculate mixture properties.

- **Call:**

```rust
pub fn new(
    family: Family,
    comps: &'a [Component<T>],
    kij: &'a [T],
) -> Result<Self, Error>
```

Method of `Mixture`.

- **Inputs:**

  - `family`: type `Family`; unit none. Any Family choice.
  - `comps`: type `&'a [Component<T>]`; unit mixed; see fields. At least one; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3].
  - `kij`: type `&'a [T]`; unit 1. Empty for zeros, or n * n finite entries < 1 in row order; exact symmetry and zero diagonal.

- **Result:** Type: `Mixture<'a, T>`. A Mixture that borrows the input slices. It has no physical unit. Its fields are private; use `family`, `components`, `count` and `kij` to inspect it.

  Types: `Mixture` holds the family, the components and `kij`. Its fields are private. Read them with `family`, `components`, `count` and `kij`.

- **Errors:** `InvalidInput`: the component slice is empty, a component field is invalid, or kij breaks a stated limit. Supply at least one valid component and correct the interaction table. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let kij = [0.0, 0.02, 0.02, 0.0];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &kij)?;
println!("{} components", mix.count());
```

```text
2 components
```

- **Method:** Validates the component fields and interaction table before borrowing them.

### `family`

- **In plain words:** Tells you which model a mixture uses. Use it to select matching root calculations.

- **Call:**

```rust
pub fn family(&self) -> Family
```

Method of `Mixture`.

- **Inputs:**

  - `self`: type `Mixture`; unit none. A checked Mixture.

- **Result:** Type: `Family`. The stored Family choice. No physical unit.

- **Errors:** It has no error return.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
println!("family = {:?}", mix.family());
```

```text
family = Pr
```

- **Method:** Reads the stored mixture data.

### `components`

- **In plain words:** Gives you the original substance data in their input order. Use it to inspect the mixture inputs.

- **Call:**

```rust
pub fn components(&self) -> &'a [Component<T>]
```

Method of `Mixture`.

- **Inputs:**

  - `self`: type `Mixture`; unit none. A checked Mixture.

- **Result:** Type: `&'a [Component<T>]`. A borrowed slice of the checked Component values. No physical unit.

- **Errors:** It has no error return.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let c = mix.components();
println!("tc of component 1 = {} K", c[1].tc);
```

```text
tc of component 1 = 425.12 K
```

- **Method:** Reads the stored mixture data.

### `count`

- **In plain words:** Tells you how many substances the mixture contains. Use it to size your arrays.

- **Call:**

```rust
pub fn count(&self) -> usize
```

Method of `Mixture`.

- **Inputs:**

  - `self`: type `Mixture`; unit none. A checked Mixture.

- **Result:** Type: `usize`. An integer n >= 1 (no unit).

- **Errors:** It has no error return.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
println!("count = {}", mix.count());
```

```text
count = 2
```

- **Method:** Reads the stored mixture data.

### `kij`

- **In plain words:** Gives the adjustment for attraction between two substances. Use it to inspect one pair in your mixture.

- **Call:**

```rust
pub fn kij(&self, i: usize, j: usize) -> T
```

Method of `Mixture`.

- **Inputs:**

  - `self`: type `Mixture`; unit none. A checked Mixture.
  - `i`, `j`: type `usize`, `usize`; unit none. zero-based indices; use each in 0..n.

- **Result:** Type: `T`. The dimensionless interaction value, or zero for an empty table or a missing flattened entry.

- **Errors:** It does not check indices. Keep i and j below `count()`. Larger values can overflow the index calculation and panic, or read a different row. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let kij = [0.0, 0.02, 0.02, 0.0];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &kij)?;
println!("kij(0, 1) = {}", mix.kij(0, 1));
```

```text
kij(0, 1) = 0.02
```

- **Method:** Looks up the flattened row-order offset, with zero for a missing entry.

### `mixture_params`

- **In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.

- **Call:**

```rust
pub fn mixture_params<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    work: &mut [T],
) -> Result<MixParams<T>, Error>
```

- **Inputs:**

  - `mix`: type `&Mixture<'_, T>`; unit none. A checked Mixture, made with new.
  - `x`: type `&[T]`; unit 1 or mol. Composition with n finite entries >= 0 and a finite sum > 0.
  - `t`: type `T`; unit K. Finite temperature > 0.
  - `work`: type `&mut [T]`; unit varies. At least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.

- **Result:** Type: `MixParams<T>`. MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K).

  Types: `MixParams<T>` has three public fields: `a: T` (attraction, Pa m⁶/mol²), `b: T` (co-volume, m³/mol) and `da_dt: T` (temperature derivative of attraction, Pa m⁶/(mol² K)).

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table, including a nonpositive attraction root factor. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; 2 * eos::MIX_WORK];
let p = eos::mixture_params(&mix, &[0.4, 0.6], 300.0, &mut work)?;
println!("{p:?}");
```

```text
MixParams { a: 0.9901495099055153, b: 5.418426155350088e-5, da_dt: -0.001704971211962825 }
```

- **Method:** Uses the van der Waals one-fluid mixing rule with geometric-mean attraction and supplied interactions.

### `mixture_d2a_dt2`

- **In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.

- **Call:**

```rust
pub fn mixture_d2a_dt2<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    work: &mut [T],
) -> Result<T, Error>
```

Module `ricemath_cubic_eos::mixing`.

- **Inputs:**

  - `mix`: type `&Mixture<'_, T>`; unit none. A checked Mixture, made with new.
  - `x`: type `&[T]`; unit 1 or mol. Composition with n finite entries >= 0 and a finite sum > 0.
  - `t`: type `T`; unit K. Finite temperature > 0.
  - `work`: type `&mut [T]`; unit varies. At least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.

- **Result:** Type: `T`. The second derivative of a in Pa m⁶/(mol² K²).

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table, including a nonpositive attraction root factor. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; 2 * eos::MIX_WORK];
let d2 =
    eos::mixing::mixture_d2a_dt2(&mix, &[0.4, 0.6], 300.0, &mut work)?;
println!("d2a/dT2 = {d2} Pa m^6/(mol^2 K^2)");
```

```text
d2a/dT2 = 0.000004309541866155328 Pa m^6/(mol^2 K^2)
```

- **Method:** Differentiates the one-fluid attraction sum twice at fixed composition.

### `reduced`

- **In plain words:** Converts mixture values into the scale used by the root solvers. Use it with the same temperature that made the mixture values.

- **Call:**

```rust
pub fn reduced(&self, t: T, p: T) -> Reduced<T>
```

Method of `MixParams`.

- **Inputs:**

  - `self`: type `&MixParams<T>`; unit mixed; see fields. Finite a >= 0, b > 0 and finite da_dt; see mixture_params.
  - `t`: type `T`; unit K. Finite temperature > 0.
  - `p`: type `T`; unit Pa. Finite pressure > 0.

- **Result:** Type: `Reduced<T>`. Reduced with dimensionless A and B.

  Types: `Reduced<T>` has two public fields: `a: T` (reduced attraction A, 1) and `b: T` (reduced co-volume B, 1).

- **Errors:** It has no checks or error return; bad inputs or overflow can give nonfinite values.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps =
    [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; eos::MIX_WORK];
let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
let r = params.reduced(300.0, 5e6);
println!("A = {}, B = {}", r.a, r.b);
```

```text
A = 0.16249882823036804, B = 0.05372358608533586
```

- **Method:** Scales a and b with temperature, pressure and the gas constant.

### `log_term`

- **In plain words:** Gives the attraction part of a property calculation without losing small changes at low pressure. Use it when you build a residual-property calculation.

- **Call:**

```rust
pub fn log_term(&self, family: Family, z: T) -> T
```

Method of `Reduced`.

- **Inputs:**

  - `self`: type `&Reduced<T>`; unit mixed; see fields. Finite reduced A >= 0 and B > 0; use the same state as z.
  - `family`: type `Family`; unit none. Any Family choice.
  - `z`: type `T`; unit 1. Finite compressibility factor > B.

- **Result:** Type: `T`. The dimensionless attraction logarithm L.

- **Errors:** It has no checks or error return; invalid inputs can give NaN or infinity.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps =
    [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; eos::MIX_WORK];
let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
let r = params.reduced(300.0, 5e6);
let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
println!("L = {}", r.log_term(eos::Family::Pr, z));
```

```text
L = 0.05634153201344375
```

- **Method:** Uses ln_1p for the log ratio, with the van der Waals limit handled directly.

### `ln_z_minus_b`

- **In plain words:** Gives the particle-space part of a property calculation with care near ideal-gas behavior. Use it when you build a residual-property calculation.

- **Call:**

```rust
pub fn ln_z_minus_b(&self, z: T) -> T
```

Method of `Reduced`.

- **Inputs:**

  - `self`: type `&Reduced<T>`; unit mixed; see fields. Finite reduced A >= 0 and B > 0; use the same state as z.
  - `z`: type `T`; unit 1. Finite compressibility factor > B.

- **Result:** Type: `T`. The dimensionless natural logarithm of Z minus B.

- **Errors:** It has no checks or error return; invalid inputs can give NaN or infinity.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps =
    [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; eos::MIX_WORK];
let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
let r = params.reduced(300.0, 5e6);
let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
println!("ln(Z - B) = {}", r.ln_z_minus_b(z));
```

```text
ln(Z - B) = -0.16475173016114247
```

- **Method:** Uses ln_1p near the ideal-gas limit and the ordinary logarithm elsewhere.

### `z_roots`

- **In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.

- **Call:**

```rust
pub fn z_roots<T: Float>(
    family: Family,
    a: T,
    b: T,
) -> Result<Roots<T>, Error>
```

- **Inputs:**

  - `family`: type `Family`; unit none. Any Family choice.
  - `a`: type `T`; unit 1. Finite reduced attraction A >= 0.
  - `b`: type `T`; unit 1. Finite reduced co-volume B > 0.

- **Result:** Type: `Roots<T>`. Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots.

  Types: `Roots<T>` has two public fields: `count: usize` (the number of real roots kept, no unit) and `z: [T; 3]` (three Z values, 1). A successful call keeps 1 to 3 roots. Only the first `count` entries are roots, in ascending order.

- **Errors:** `InvalidInput`: A or B breaks a stated limit. Correct the reduced parameters. `NoValue`: no root is greater than B, or a required value is not finite. Change A or B, or use f64. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let roots = eos::z_roots(eos::Family::Pr, 0.3_f64, 0.03)?;
println!("{} roots: {:?}", roots.count, &roots.z[..roots.count]);
```

```text
3 roots: [0.04042036551251, 0.33710456824275953, 0.5924750662447305]
```

- **Method:** Solves the cubic, recovers the smaller roots by deflation, and refines the roots with Newton steps.

### `z_phase`

- **In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.

- **Call:**

```rust
pub fn z_phase<T: Float>(
    family: Family,
    a: T,
    b: T,
    phase: Phase,
) -> Result<T, Error>
```

- **Inputs:**

  - `family`: type `Family`; unit none. Any Family choice.
  - `a`: type `T`; unit 1. Finite reduced attraction A >= 0.
  - `b`: type `T`; unit 1. Finite reduced co-volume B > 0.
  - `phase`: type `Phase`; unit none. Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie.

- **Result:** Type: `T`. One dimensionless compressibility factor Z > B.

  Types: `Phase` is an enum with the choices `Liquid`, `Vapor` and `Stable`.

- **Errors:** `InvalidInput`: A or B breaks a stated limit. Correct the reduced parameters. `NoValue`: no root is greater than B, or a required value is not finite. Change A or B, or use f64. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let z =
    eos::z_phase(eos::Family::Pr, 0.3_f64, 0.03, eos::Phase::Vapor)?;
println!("Z = {z}");
```

```text
Z = 0.5924750662447305
```

- **Method:** Selects from z_roots by size or residual Gibbs energy.

### `pressure`

- **In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.

- **Call:**

```rust
pub fn pressure<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    v: T,
    work: &mut [T],
) -> Result<T, Error>
```

- **Inputs:**

  - `mix`: type `&Mixture<'_, T>`; unit none. A checked Mixture, made with new.
  - `x`: type `&[T]`; unit 1 or mol. Composition with n finite entries >= 0 and a finite sum > 0.
  - `t`: type `T`; unit K. Finite temperature > 0.
  - `v`: type `T`; unit m³/mol. Finite volume > 0 and > the computed co-volume b.
  - `work`: type `&mut [T]`; unit varies. At least 3 * n entries (MIX_WORK * n).

- **Result:** Type: `T`. Pressure in Pa; the returned finite value can be negative.

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table, including a nonpositive attraction root factor. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps =
    [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; eos::MIX_WORK];
let p = eos::pressure(&mix, &[1.0], 300.0, 4.0e-4, &mut work)?;
println!("P = {p} Pa");
```

```text
P = 5564800.70245336 Pa
```

- **Method:** Evaluates the chosen cubic pressure model without volume translation.

### `translated_volume`

- **In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.

- **Call:**

```rust
pub fn translated_volume<T: Float>(
    x: &[T],
    c: &[T],
    v: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `x`: type `&[T]`; unit 1 or mol. Finite amounts >= 0, with a finite sum > 0.
  - `c`: type `&[T]`; unit m³/mol. One finite shift per entry of x; either sign.
  - `v`: type `T`; unit m³/mol. Finite unshifted volume; either sign.

- **Result:** Type: `T`. The shifted molar volume in m³/mol; it can be zero or negative.

- **Errors:** `InvalidInput`: x, c or v breaks a stated limit. Correct the composition, the shift slice or the volume. `NoValue`: the result is not finite. Use less extreme shifts or volume, or use f64. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let v =
    eos::translated_volume(&[0.4_f64, 0.6], &[1.0e-6, 2.0e-6], 1.0e-4)?;
println!("v = {v} m^3/mol");
```

```text
v = 0.0000984 m^3/mol
```

- **Method:** Subtracts the composition-weighted shift from v.

### `ln_phi_shift`

- **In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.

- **Call:**

```rust
pub fn ln_phi_shift<T: Float>(c: T, t: T, p: T) -> Result<T, Error>
```

- **Inputs:**

  - `c`: type `T`; unit m³/mol. Finite component shift; either sign.
  - `t`: type `T`; unit K. Finite temperature > 0.
  - `p`: type `T`; unit Pa. Finite pressure > 0.

- **Result:** Type: `T`. An additive dimensionless correction to ln phi.

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let d = eos::ln_phi_shift(1.0e-6_f64, 300.0, 5e6)?;
println!("shift = {d}");
```

```text
shift = -0.002004539250712101
```

- **Method:** Scales the negative component shift by pressure divided by the gas constant and temperature.

### `ln_phi`

- **In plain words:** Finds how each substance departs from ideal-gas behavior in one phase. Use it to compare the tendency of substances to move between liquid and vapor.

- **Call:**

```rust
pub fn ln_phi<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    p: T,
    z: T,
    work: &mut [T],
    out: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `mix`: type `&Mixture<'_, T>`; unit none. A checked Mixture, made with new.
  - `x`: type `&[T]`; unit 1 or mol. Composition with n finite entries >= 0 and a finite sum > 0.
  - `t`: type `T`; unit K. Finite temperature > 0.
  - `p`: type `T`; unit Pa. Finite pressure > 0.
  - `z`: type `T`; unit 1. Finite compressibility factor > 0 and > B at this state.
  - `work`: type `&mut [T]`; unit varies. At least 3 * n entries (MIX_WORK * n).
  - `out`: type `&mut [T]`; unit 1. Writable output with at least n entries.

- **Result:** Type: `()`. Writes n dimensionless natural logarithms of fugacity coefficients.

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table, including a nonpositive attraction root factor. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps =
    [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; eos::MIX_WORK];
let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
let r = params.reduced(300.0, 5e6);
let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
let mut out = [0.0];
eos::ln_phi(&mix, &[1.0], 300.0, 5e6, z, &mut work, &mut out).unwrap();
println!("ln(phi) = {}", out[0]);
```

```text
ln(phi) = -0.10383782985419461
```

- **Method:** Uses the derivative of residual Helmholtz energy with stable logarithms.

### `residual_enthalpy`

- **In plain words:** Finds the energy correction to an ideal-gas heat calculation. Add it to the ideal-gas enthalpy at the same temperature and pressure.

- **Call:**

```rust
pub fn residual_enthalpy<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    p: T,
    z: T,
    work: &mut [T],
) -> Result<T, Error>
```

- **Inputs:**

  - `mix`: type `&Mixture<'_, T>`; unit none. A checked Mixture, made with new.
  - `x`: type `&[T]`; unit 1 or mol. Composition with n finite entries >= 0 and a finite sum > 0.
  - `t`: type `T`; unit K. Finite temperature > 0.
  - `p`: type `T`; unit Pa. Finite pressure > 0.
  - `z`: type `T`; unit 1. Finite compressibility factor > 0 and > B at this state.
  - `work`: type `&mut [T]`; unit varies. At least 3 * n entries (MIX_WORK * n).

- **Result:** Type: `T`. Residual enthalpy in J/mol.

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table, including a nonpositive attraction root factor. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps =
    [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; eos::MIX_WORK];
let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
let r = params.reduced(300.0, 5e6);
let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
let h = eos::residual_enthalpy(&mix, &[1.0], 300.0, 5e6, z, &mut work)?;
println!("h_res = {h} J/mol");
```

```text
h_res = -902.3579571828144 J/mol
```

- **Method:** Combines the cubic residual-property terms with stable logarithms.

### `residual_entropy`

- **In plain words:** Finds the entropy correction to an ideal-gas calculation. Add it to ideal-gas entropy at the same temperature and pressure.

- **Call:**

```rust
pub fn residual_entropy<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    p: T,
    z: T,
    work: &mut [T],
) -> Result<T, Error>
```

- **Inputs:**

  - `mix`: type `&Mixture<'_, T>`; unit none. A checked Mixture, made with new.
  - `x`: type `&[T]`; unit 1 or mol. Composition with n finite entries >= 0 and a finite sum > 0.
  - `t`: type `T`; unit K. Finite temperature > 0.
  - `p`: type `T`; unit Pa. Finite pressure > 0.
  - `z`: type `T`; unit 1. Finite compressibility factor > 0 and > B at this state.
  - `work`: type `&mut [T]`; unit varies. At least 3 * n entries (MIX_WORK * n).

- **Result:** Type: `T`. Residual entropy in J/(mol K).

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table, including a nonpositive attraction root factor. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps =
    [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; eos::MIX_WORK];
let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
let r = params.reduced(300.0, 5e6);
let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
let s = eos::residual_entropy(&mix, &[1.0], 300.0, 5e6, z, &mut work)?;
println!("s_res = {s} J/(mol K)");
```

```text
s_res = -2.1445041026031904 J/(mol K)
```

- **Method:** Combines the cubic residual-property terms with stable logarithms.

### `residual_gibbs`

- **In plain words:** Finds the energy correction used to compare phase states. Use it with the ideal-gas Gibbs energy at the same temperature and pressure.

- **Call:**

```rust
pub fn residual_gibbs<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    p: T,
    z: T,
    work: &mut [T],
) -> Result<T, Error>
```

- **Inputs:**

  - `mix`: type `&Mixture<'_, T>`; unit none. A checked Mixture, made with new.
  - `x`: type `&[T]`; unit 1 or mol. Composition with n finite entries >= 0 and a finite sum > 0.
  - `t`: type `T`; unit K. Finite temperature > 0.
  - `p`: type `T`; unit Pa. Finite pressure > 0.
  - `z`: type `T`; unit 1. Finite compressibility factor > 0 and > B at this state.
  - `work`: type `&mut [T]`; unit varies. At least 3 * n entries (MIX_WORK * n).

- **Result:** Type: `T`. Residual Gibbs energy in J/mol.

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table, including a nonpositive attraction root factor. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps =
    [eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 }];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; eos::MIX_WORK];
let params = eos::mixture_params(&mix, &[1.0], 300.0, &mut work)?;
let r = params.reduced(300.0, 5e6);
let z = eos::z_phase(eos::Family::Pr, r.a, r.b, eos::Phase::Vapor)?;
let g = eos::residual_gibbs(&mix, &[1.0], 300.0, 5e6, z, &mut work)?;
println!("g_res = {g} J/mol");
```

```text
g_res = -259.0067264018573 J/mol
```

- **Method:** Combines the cubic residual-property terms with stable logarithms.

### `rachford_rice`

- **In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.

- **Call:**

```rust
pub fn rachford_rice<T: Float>(z: &[T], k: &[T]) -> Result<T, Error>
```

- **Inputs:**

  - `z`: type `&[T]`; unit 1 or mol. Feed composition with one or more finite entries >= 0 and a finite sum > 0.
  - `k`: type `&[T]`; unit 1. Exactly one finite K value > 0 per feed entry.

- **Result:** Type: `T`. A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash.

- **Errors:** `InvalidInput`: the feed or K values break a stated limit, including the need for active K values on both sides of one. Correct the named slice. `NoValue`: the result is not finite; try less extreme K values or f64. `NoConvergence`: 200 steps do not meet the stop rule; change the K values or state. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let v = eos::rachford_rice(&[0.5_f64, 0.5], &[2.0, 0.5])?;
println!("V = {v}");
```

```text
V = 0.5
```

- **Method:** Solves the Rachford-Rice balance with guarded Newton steps and bisection.

### `phase_compositions`

- **In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.

- **Call:**

```rust
pub fn phase_compositions<T: Float>(
    z: &[T],
    k: &[T],
    v: T,
    x: &mut [T],
    y: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `z`: type `&[T]`; unit 1 or mol. Feed composition with one or more finite entries >= 0 and a finite sum > 0.
  - `k`: type `&[T]`; unit 1. Exactly one finite K value > 0 per feed entry.
  - `v`: type `T`; unit 1. Finite vapor fraction; for each positive feed entry, 1 + v * (k - 1) must be > 0.
  - `x`, `y`: type `&mut [T]`, `&mut [T]`; unit 1. Writable liquid and vapor outputs, each with at least one slot per feed entry.

- **Result:** Type: `()`. Writes dimensionless liquid x and vapor y into the first n output entries. With a balance root, each phase sums to one.

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let (z, k) = ([0.5_f64, 0.5], [2.0, 0.5]);
let v = eos::rachford_rice(&z, &k)?;
let (mut x, mut y) = ([0.0; 2], [0.0; 2]);
eos::phase_compositions(&z, &k, v, &mut x, &mut y)?;
println!("x = {x:?}");
println!("y = {y:?}");
```

```text
x = [0.3333333333333333, 0.6666666666666666]
y = [0.6666666666666666, 0.3333333333333333]
```

- **Method:** Uses the component amount balance and multiplies liquid fractions by K.

### `wilson_k`

- **In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.

- **Call:**

```rust
pub fn wilson_k<T: Float>(
    comp: &Component<T>,
    t: T,
    p: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `comp`: type `&Component<T>`; unit mixed; see fields. Tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.
  - `t`: type `T`; unit K. Finite temperature > 0.
  - `p`: type `T`; unit Pa. Finite pressure > 0.

- **Result:** Type: `T`. A dimensionless K estimate.

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. An exponential can become zero without an error. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comp =
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let k = eos::wilson_k(&comp, 150.0, 1e5)?;
println!("K = {k}");
```

```text
K = 10.579008420831839
```

- **Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `wilson_ln_k`

- **In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.

- **Call:**

```rust
pub fn wilson_ln_k<T: Float>(
    comp: &Component<T>,
    t: T,
    p: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `comp`: type `&Component<T>`; unit mixed; see fields. Tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.
  - `t`: type `T`; unit K. Finite temperature > 0.
  - `p`: type `T`; unit Pa. Finite pressure > 0.

- **Result:** Type: `T`. The dimensionless natural logarithm of the K estimate.

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comp =
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let k = eos::wilson_ln_k(&comp, 150.0, 1e5)?;
println!("ln K = {k}");
```

```text
ln K = 2.35887169999939
```

- **Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `wilson_pressure`

- **In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.

- **Call:**

```rust
pub fn wilson_pressure<T: Float>(
    comp: &Component<T>,
    t: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `comp`: type `&Component<T>`; unit mixed; see fields. Tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.
  - `t`: type `T`; unit K. Finite temperature > 0.

- **Result:** Type: `T`. An estimated vapor pressure in Pa.

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. An exponential can become zero without an error. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comp =
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let p = eos::wilson_pressure(&comp, 150.0)?;
println!("P = {p} Pa");
```

```text
P = 1057900.842083184 Pa
```

- **Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `wilson_bubble_pressure`

- **In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

- **Call:**

```rust
pub fn wilson_bubble_pressure<T: Float>(
    comps: &[Component<T>],
    x: &[T],
    t: T,
) -> Result<T, Error>
```

Module `ricemath_cubic_eos::wilson`.

- **Inputs:**

  - `comps`: type `&[Component<T>]`; unit mixed; see fields. A nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3].
  - `x`: type `&[T]`; unit 1 or mol. Composition with n finite entries >= 0 and a finite sum > 0.
  - `t`: type `T`; unit K. Finite temperature > 0.

- **Result:** Type: `T`. The estimated bubble pressure in Pa.

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let p =
    eos::wilson::wilson_bubble_pressure(&comps, &[0.4, 0.6], 300.0)?;
println!("P = {p} Pa");
```

```text
P = 13510853.153575536 Pa
```

- **Method:** Combines pure Wilson pressures with composition weights.

### `wilson_bubble_temperature`

- **In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

- **Call:**

```rust
pub fn wilson_bubble_temperature<T: Float>(
    comps: &[Component<T>],
    x: &[T],
    p: T,
) -> Result<T, Error>
```

Module `ricemath_cubic_eos::wilson`.

- **Inputs:**

  - `comps`: type `&[Component<T>]`; unit mixed; see fields. A nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3].
  - `x`: type `&[T]`; unit 1 or mol. Composition with n finite entries >= 0 and a finite sum > 0.
  - `p`: type `T`; unit Pa. Finite pressure > 0.

- **Result:** Type: `T`. The estimated bubble temperature in K.

- **Errors:** `InvalidInput`: a component, composition or pressure breaks a stated limit. Correct that input. `NoValue`: no finite positive temperature is found. Change the pressure or composition. `NoConvergence`: the solver reaches 100 steps. Try a different state. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let t =
    eos::wilson::wilson_bubble_temperature(&comps, &[0.4, 0.6], 2e6)?;
println!("T = {t} K");
```

```text
T = 193.52139918867172 K
```

- **Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### `wilson_dew_pressure`

- **In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

- **Call:**

```rust
pub fn wilson_dew_pressure<T: Float>(
    comps: &[Component<T>],
    y: &[T],
    t: T,
) -> Result<T, Error>
```

Module `ricemath_cubic_eos::wilson`.

- **Inputs:**

  - `comps`: type `&[Component<T>]`; unit mixed; see fields. A nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3].
  - `y`: type `&[T]`; unit 1 or mol. Composition with n finite entries >= 0 and a finite sum > 0.
  - `t`: type `T`; unit K. Finite temperature > 0.

- **Result:** Type: `T`. The estimated dew pressure in Pa.

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let p = eos::wilson::wilson_dew_pressure(&comps, &[0.4, 0.6], 300.0)?;
println!("P = {p} Pa");
```

```text
P = 427653.58289664367 Pa
```

- **Method:** Combines pure Wilson pressures with composition weights.

### `wilson_dew_temperature`

- **In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

- **Call:**

```rust
pub fn wilson_dew_temperature<T: Float>(
    comps: &[Component<T>],
    y: &[T],
    p: T,
) -> Result<T, Error>
```

Module `ricemath_cubic_eos::wilson`.

- **Inputs:**

  - `comps`: type `&[Component<T>]`; unit mixed; see fields. A nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3].
  - `y`: type `&[T]`; unit 1 or mol. Composition with n finite entries >= 0 and a finite sum > 0.
  - `p`: type `T`; unit Pa. Finite pressure > 0.

- **Result:** Type: `T`. The estimated dew temperature in K.

- **Errors:** `InvalidInput`: a component, composition or pressure breaks a stated limit. Correct that input. `NoValue`: no finite positive temperature is found. Change the pressure or composition. `NoConvergence`: the solver reaches 100 steps. Try a different state. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let t = eos::wilson::wilson_dew_temperature(&comps, &[0.4, 0.6], 2e6)?;
println!("T = {t} K");
```

```text
T = 361.33343574847527 K
```

- **Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### `wilson_vapor_fraction`

- **In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.

- **Call:**

```rust
pub fn wilson_vapor_fraction<T: Float>(
    comps: &[Component<T>],
    z: &[T],
    t: T,
    p: T,
    k: &mut [T],
) -> Result<T, Error>
```

Module `ricemath_cubic_eos::wilson`.

- **Inputs:**

  - `comps`: type `&[Component<T>]`; unit mixed; see fields. A nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3].
  - `z`: type `&[T]`; unit 1 or mol. Feed composition with n finite entries >= 0 and a finite sum > 0.
  - `t`: type `T`; unit K. Finite temperature > 0.
  - `p`: type `T`; unit Pa. Finite pressure > 0.
  - `k`: type `&mut [T]`; unit 1. Writable K output with at least n entries.

- **Result:** Type: `T`. A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1].

- **Errors:** `InvalidInput`: the feed or K values break a stated limit, including the need for active K values on both sides of one. Correct the named slice. `NoValue`: the result is not finite; try less extreme K values or f64. `NoConvergence`: 200 steps do not meet the stop rule; change the K values or state. Component and state errors from the Wilson calculation also pass through. Check the supplied critical properties, temperature and pressure. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let mut k = [0.0; 2];
let v = eos::wilson::wilson_vapor_fraction(
    &comps,
    &[0.5, 0.5],
    300.0,
    2e6,
    &mut k,
)?;
println!("V = {v}");
println!("K = {k:?}");
```

```text
V = 0.5421672848638713
K = [16.695131343597307, 0.12895673224807602]
```

- **Method:** Computes Wilson K values, then solves the Rachford-Rice balance.

### `wilson_flash`

- **In plain words:** Estimates the vapor share and the contents of both phases. Use it for a quick separation estimate without an EOS equilibrium solve.

- **Call:**

```rust
pub fn wilson_flash<T: Float>(
    comps: &[Component<T>],
    z: &[T],
    t: T,
    p: T,
    k: &mut [T],
    x: &mut [T],
    y: &mut [T],
) -> Result<T, Error>
```

Module `ricemath_cubic_eos::wilson`.

- **Inputs:**

  - `comps`: type `&[Component<T>]`; unit mixed; see fields. A nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3].
  - `z`: type `&[T]`; unit 1 or mol. Feed composition with n finite entries >= 0 and a finite sum > 0.
  - `t`: type `T`; unit K. Finite temperature > 0.
  - `p`: type `T`; unit Pa. Finite pressure > 0.
  - `k`: type `&mut [T]`; unit 1. Writable K output with at least n entries.
  - `x`, `y`: type `&mut [T]`, `&mut [T]`; unit 1. Writable liquid and vapor outputs, each with at least n entries.

- **Result:** Type: `T`. A dimensionless vapor fraction; writes K and liquid x and vapor y. The fraction can be outside [0, 1].

- **Errors:** `InvalidInput`: the feed or K values break a stated limit, including the need for active K values on both sides of one. Correct the named slice. `NoValue`: the result is not finite; try less extreme K values or f64. `NoConvergence`: 200 steps do not meet the stop rule; change the K values or state. Component and state errors from the Wilson calculation also pass through. Check the supplied critical properties, temperature and pressure. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let (mut k, mut x, mut y) = ([0.0; 2], [0.0; 2], [0.0; 2]);
let v = eos::wilson::wilson_flash(
    &comps,
    &[0.5, 0.5],
    300.0,
    2e6,
    &mut k,
    &mut x,
    &mut y,
)?;
println!("V = {v}");
println!("x = {x:?}");
println!("y = {y:?}");
```

```text
V = 0.5421672848638713
x = [0.05257962614707594, 0.9474203738529243]
y = [0.877823764522676, 0.12217623547732365]
```

- **Method:** Computes Wilson K values, then solves the Rachford-Rice balance and phase compositions.

### `pt_flash`

- **In plain words:** Finds how a feed divides into liquid and vapor at a set pressure and temperature. Use it to estimate a separator outlet.

- **Call:**

```rust
pub fn pt_flash<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    t: T,
    p: T,
    work: &mut [T],
    x: &mut [T],
    y: &mut [T],
) -> Result<Flash<T>, Error>
```

- **Inputs:**

  - `mix`: type `&Mixture<'_, T>`; unit none. A checked Mixture, made with new.
  - `z`: type `&[T]`; unit 1 or mol. Feed composition with n finite entries >= 0 and a finite sum > 0.
  - `t`: type `T`; unit K. Finite temperature > 0.
  - `p`: type `T`; unit Pa. Finite pressure > 0.
  - `work`: type `&mut [T]`; unit varies. At least 6 * n entries (FLASH_WORK * n).
  - `x`, `y`: type `&mut [T]`, `&mut [T]`; unit 1. Writable liquid and vapor outputs, each with at least n entries.

- **Result:** Type: `Flash<T>`. Flash with phase, vapor fraction v, liquid and vapor Z, and iteration count; writes x and y. Liquid and Vapor give both compositions as the normalized feed; Single marks a trivial solution and has a NaN vapor fraction.

  Types: `Flash<T>` has the public fields `phase` (a `FlashPhase`), `v: T` (vapor fraction, 1), `z_liquid: T` (liquid compressibility factor, 1), `z_vapor: T` (vapor compressibility factor, 1) and `iterations: u32` (update count, no unit). `FlashPhase` is an enum with the choices `Liquid`, `Vapor`, `TwoPhase` and `Single`.

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table, including a nonpositive attraction root factor. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. `NoConvergence`: the flash reaches 500 updates, or a Rachford-Rice solve reaches 200. Change temperature, pressure or feed. Convergence can be slow near a critical point. This function does not run `stability_test`. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; 2 * eos::FLASH_WORK];
let (mut x, mut y) = ([0.0; 2], [0.0; 2]);
let f = eos::pt_flash(
    &mix,
    &[0.5, 0.5],
    300.0,
    2e6,
    &mut work,
    &mut x,
    &mut y,
)?;
println!("{:?}, V = {}, iterations = {}", f.phase, f.v, f.iterations);
println!("x = {x:?}");
println!("y = {y:?}");
```

```text
TwoPhase, V = 0.5442038103078857, iterations = 12
x = [0.10121189358292618, 0.8987881064170737]
y = [0.8340037242602192, 0.1659962757397809]
```

- **Method:** Starts with Wilson log K values and updates them by successive substitution of phase fugacity coefficients.

### `tangent_plane_distance`

- **In plain words:** Tests whether a proposed composition has an energy advantage over the feed. Use a negative result as evidence that the feed can separate.

- **Call:**

```rust
pub fn tangent_plane_distance<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    w: &[T],
    t: T,
    p: T,
    work: &mut [T],
) -> Result<T, Error>
```

Module `ricemath_cubic_eos::fugacity`.

- **Inputs:**

  - `mix`: type `&Mixture<'_, T>`; unit none. A checked Mixture, made with new.
  - `z`: type `&[T]`; unit 1 or mol. Feed composition with n finite entries >= 0 and a finite sum > 0.
  - `w`: type `&[T]`; unit 1 or mol. Trial composition with n finite entries >= 0 and a finite sum > 0.
  - `t`: type `T`; unit K. Finite temperature > 0.
  - `p`: type `T`; unit Pa. Finite pressure > 0.
  - `work`: type `&mut [T]`; unit varies. At least 5 * n entries.

- **Result:** Type: `T`. A dimensionless tangent-plane distance. Zero trial fractions contribute zero.

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table, including a nonpositive attraction root factor. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. `NoValue` also occurs when a positive trial amount has zero feed amount. Set that trial amount to zero. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; 2 * eos::FLASH_WORK];
let d = eos::fugacity::tangent_plane_distance(
    &mix,
    &[0.5, 0.5],
    &[0.9, 0.1],
    300.0,
    2e6,
    &mut work,
)?;
println!("distance = {d}");
```

```text
distance = 0.29412107415374134
```

- **Method:** Compares the feed and trial using stable-root log fugacity coefficients.

### `stability_test`

- **In plain words:** Checks two trial splits for evidence that the feed can separate. Use it before accepting a single-phase state.

- **Call:**

```rust
pub fn stability_test<T: Float>(
    mix: &Mixture<'_, T>,
    z: &[T],
    t: T,
    p: T,
    work: &mut [T],
    out: &mut [T],
) -> Result<T, Error>
```

Module `ricemath_cubic_eos::fugacity`.

- **Inputs:**

  - `mix`: type `&Mixture<'_, T>`; unit none. A checked Mixture, made with new.
  - `z`: type `&[T]`; unit 1 or mol. Feed composition with n finite entries >= 0 and a finite sum > 0.
  - `t`: type `T`; unit K. Finite temperature > 0.
  - `p`: type `T`; unit Pa. Finite pressure > 0.
  - `work`: type `&mut [T]`; unit varies. At least 6 * n entries.
  - `out`: type `&mut [T]`; unit 1. Writable trial-composition output with at least n entries.

- **Result:** Type: `T`. The smaller dimensionless trial energy and its normalized composition in out; a negative value indicates instability. Zero can indicate a trivial trial, so this is a two-trial test, not a global proof.

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table, including a nonpositive attraction root factor. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. `NoValue` also occurs when a trial amount becomes zero through underflow; try f64 or a different state. `NoConvergence`: a trial reaches 500 updates. Change temperature, pressure or feed. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; 2 * eos::FLASH_WORK];
let mut w = [0.0; 2];
let d = eos::fugacity::stability_test(
    &mix,
    &[0.5, 0.5],
    300.0,
    2e6,
    &mut work,
    &mut w,
)?;
println!("distance = {d}");
println!("trial = {w:?}");
```

```text
distance = -1.315529693138261
trial = [0.027813692196593902, 0.9721863078034062]
```

- **Method:** Refines vapor-like and liquid-like Wilson trials by successive substitution.

### `saturation_pressure`

- **In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.

- **Call:**

```rust
pub fn saturation_pressure<T: Float>(
    family: Family,
    comp: &Component<T>,
    t: T,
) -> Result<T, Error>
```

Module `ricemath_cubic_eos::fugacity`.

- **Inputs:**

  - `family`: type `Family`; unit none. Any Family choice.
  - `comp`: type `&Component<T>`; unit mixed; see fields. Tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.
  - `t`: type `T`; unit K. Finite temperature > 0 and < tc.

- **Result:** Type: `T`. Saturation pressure in Pa.

- **Errors:** `InvalidInput`: a component or state input breaks a stated limit, including the attraction root factor. Correct the named input. `NoValue`: temperature at or above tc, or no finite phase state is available. Use a temperature below tc, or try f64. `NoConvergence`: 100 solver steps do not find distinct phases and meet the stop rule. Try a different state. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comp =
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let p =
    eos::fugacity::saturation_pressure(eos::Family::Pr, &comp, 150.0)?;
println!("P = {p} Pa");
```

```text
P = 1046929.9909660994 Pa
```

- **Method:** Balances liquid and vapor fugacity with guarded Newton steps in log pressure.

### `saturation_z`

- **In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.

- **Call:**

```rust
pub fn saturation_z<T: Float>(
    family: Family,
    comp: &Component<T>,
    t: T,
) -> Result<[T; 2], Error>
```

Module `ricemath_cubic_eos::fugacity`.

- **Inputs:**

  - `family`: type `Family`; unit none. Any Family choice.
  - `comp`: type `&Component<T>`; unit mixed; see fields. Tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.
  - `t`: type `T`; unit K. Finite temperature > 0 and < tc.

- **Result:** Type: `[T; 2]`. Two dimensionless Z values in liquid, vapor order.

- **Errors:** `InvalidInput`: a component or state input breaks a stated limit, including the attraction root factor. Correct the named input. `NoValue`: temperature at or above tc, or no finite phase state is available. Use a temperature below tc, or try f64. `NoConvergence`: 100 solver steps do not find distinct phases and meet the stop rule. Try a different state. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comp =
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let z = eos::fugacity::saturation_z(eos::Family::Pr, &comp, 150.0)?;
println!("Z = {z:?}");
```

```text
Z = [0.034652611976999335, 0.8152987030599984]
```

- **Method:** Solves saturation pressure, then selects the smallest and largest roots.

### `saturation_temperature`

- **In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.

- **Call:**

```rust
pub fn saturation_temperature<T: Float>(
    family: Family,
    comp: &Component<T>,
    p: T,
) -> Result<T, Error>
```

Module `ricemath_cubic_eos::fugacity`.

- **Inputs:**

  - `family`: type `Family`; unit none. Any Family choice.
  - `comp`: type `&Component<T>`; unit mixed; see fields. Tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.
  - `p`: type `T`; unit Pa. Finite pressure > 0 and < pc.

- **Result:** Type: `T`. Saturation temperature in K.

- **Errors:** `InvalidInput`: a component or state input breaks a stated limit, including the attraction root factor. Correct the named input. `NoValue`: pressure at or above pc, or no finite phase state is available. Use a pressure below pc, or try f64. `NoConvergence`: 100 solver steps do not find distinct phases and meet the stop rule. Try a different state. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comp =
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 };
let t =
    eos::fugacity::saturation_temperature(eos::Family::Pr, &comp, 1e6)?;
println!("T = {t} K");
```

```text
T = 148.99505939485744 K
```

- **Method:** Solves the saturation pressure relation with guarded Newton steps in temperature.

### `bubble_pressure`

- **In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.

- **Call:**

```rust
pub fn bubble_pressure<T: Float>(
    mix: &Mixture<'_, T>,
    x: &[T],
    t: T,
    work: &mut [T],
    y: &mut [T],
) -> Result<T, Error>
```

Module `ricemath_cubic_eos::fugacity`.

- **Inputs:**

  - `mix`: type `&Mixture<'_, T>`; unit none. A checked Mixture, made with new.
  - `x`: type `&[T]`; unit 1 or mol. Composition with n finite entries >= 0 and a finite sum > 0.
  - `t`: type `T`; unit K. Finite temperature > 0.
  - `work`: type `&mut [T]`; unit varies. At least SATURATION_WORK * n entries, which is 6 * n.
  - `y`: type `&mut [T]`; unit 1. Writable new-phase composition with at least n entries.

- **Result:** Type: `T`. Pressure in Pa. Writes the normalized dimensionless vapor composition into the first n entries of y.

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table, including a nonpositive attraction root factor. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. `NoValue` also occurs for a trivial solution with equal phase ratios, or for one component with t >= tc. Change temperature or composition. `NoConvergence`: 500 updates do not meet the stop rule; change the state. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; 2 * eos::FLASH_WORK];
let mut y = [0.0; 2];
let p = eos::fugacity::bubble_pressure(
    &mix,
    &[0.4, 0.6],
    300.0,
    &mut work,
    &mut y,
)?;
println!("P = {p} Pa");
println!("y = {y:?}");
```

```text
P = 7746756.2323732935 Pa
y = [0.9021345426144797, 0.09786545738552037]
```

- **Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### `dew_pressure`

- **In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.

- **Call:**

```rust
pub fn dew_pressure<T: Float>(
    mix: &Mixture<'_, T>,
    y: &[T],
    t: T,
    work: &mut [T],
    x: &mut [T],
) -> Result<T, Error>
```

Module `ricemath_cubic_eos::fugacity`.

- **Inputs:**

  - `mix`: type `&Mixture<'_, T>`; unit none. A checked Mixture, made with new.
  - `y`: type `&[T]`; unit 1 or mol. Composition with n finite entries >= 0 and a finite sum > 0.
  - `t`: type `T`; unit K. Finite temperature > 0.
  - `work`: type `&mut [T]`; unit varies. At least SATURATION_WORK * n entries, which is 6 * n.
  - `x`: type `&mut [T]`; unit 1. Writable new-phase composition with at least n entries.

- **Result:** Type: `T`. Pressure in Pa. Writes the normalized dimensionless liquid composition into the first n entries of x.

- **Errors:** `InvalidInput`: an input breaks a limit in the Inputs table, including a nonpositive attraction root factor. Correct the named input. `NoValue`: a calculated value is not finite. Try a different state or number type. `NoValue` also occurs for a trivial solution with equal phase ratios, or for one component with t >= tc. Change temperature or composition. `NoConvergence`: 500 updates do not meet the stop rule; change the state. See [Errors](#errors) for the error fields.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let comps = [
    eos::Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
    eos::Component { tc: 425.12, pc: 3.796e6, omega: 0.2 },
];
let mix = eos::Mixture::new(eos::Family::Pr, &comps, &[])?;
let mut work = [0.0; 2 * eos::FLASH_WORK];
let mut x = [0.0; 2];
let p = eos::fugacity::dew_pressure(
    &mix,
    &[0.4, 0.6],
    300.0,
    &mut work,
    &mut x,
)?;
println!("P = {p} Pa");
println!("x = {x:?}");
```

```text
P = 445507.90751479135 Pa
x = [0.011248600685661771, 0.9887513993143382]
```

- **Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### `from_f64`

- **In plain words:** Converts a number to the precision used by your calculation. Use it when a generic function needs a constant.

- **Call:**

```rust
fn from_f64(v: f64) -> Self
```

Method of the `Float` trait.

- **Inputs:**

  - `v`: type `f64`; unit units unchanged. Any f64 value, including NaN and infinity.

- **Result:** Type: `T`. The nearest value in the target f32 or f64 type. Units are the same as the input.

- **Errors:** It has no error return; values beyond the target range can become infinity.

- **Example:**

```rust
use ricemath_cubic_eos::Float;
let v = <f32 as Float>::from_f64(0.1);
println!("f32 value = {v}");
```

```text
f32 value = 0.1
```

- **Method:** Rounds f64 once to the target type.

### `to_f64`

- **In plain words:** Converts a stored number to f64. Use it to inspect or report a generic result.

- **Call:**

```rust
fn to_f64(self) -> f64
```

Method of the `Float` trait.

- **Inputs:**

  - `self`: type `f32` or `f64`; unit units unchanged. Any f32 or f64 value.

- **Result:** Type: `f64`. The value as f64, exact for finite input. Units are the same as the input.

- **Errors:** It has no error return; special values remain special values.

- **Example:**

```rust
use ricemath_cubic_eos::Float;
let v = Float::to_f64(0.1_f32);
println!("f64 value = {v}");
```

```text
f64 value = 0.10000000149011612
```

- **Method:** Widens f32 exactly or keeps f64 unchanged.

### `abs`

- **In plain words:** Gives the size of a number without its sign. Use it to compare errors.

- **Call:**

```rust
fn abs(self) -> Self
```

Method of the `Float` trait.

- **Inputs:**

  - `self`: type `f32` or `f64`; unit units unchanged. Any number.

- **Result:** Type: `T`. The absolute value. Units are the same as the input.

- **Errors:** It has no error return; NaN stays NaN.

- **Example:**

```rust
use ricemath_cubic_eos::Float;
let v = Float::abs(-2.5_f64);
println!("abs = {v}");
```

```text
abs = 2.5
```

- **Method:** Clears the sign through the number type.

### `sqrt`

- **In plain words:** Finds the nonnegative number whose square is your input. Use it in model calculations.

- **Call:**

```rust
fn sqrt(self) -> Self
```

Method of the `Float` trait.

- **Inputs:**

  - `self`: type `f32` or `f64`; unit input units. Use a value >= 0 for a real result.

- **Result:** Type: `T`. The square root; its units are the square root of the input units.

- **Errors:** It has no error return; negative input gives NaN.

- **Example:**

```rust
use ricemath_cubic_eos::Float;
let v = Float::sqrt(2.0_f64);
println!("sqrt = {v}");
```

```text
sqrt = 1.4142135623730951
```

- **Method:** Calls libm square root.

### `cbrt`

- **In plain words:** Finds the number whose cube is your input. Use it when solving cubic expressions.

- **Call:**

```rust
fn cbrt(self) -> Self
```

Method of the `Float` trait.

- **Inputs:**

  - `self`: type `f32` or `f64`; unit input units. Any number, including negative values.

- **Result:** Type: `T`. The cube root; its units are the cube root of the input units.

- **Errors:** It has no error return; NaN stays NaN.

- **Example:**

```rust
use ricemath_cubic_eos::Float;
let v = Float::cbrt(27.0_f64);
println!("cbrt = {v}");
```

```text
cbrt = 3
```

- **Method:** Calls libm cube root.

### `exp`

- **In plain words:** Converts a natural logarithm back to its value. Use it to recover K or phi from a log value.

- **Call:**

```rust
fn exp(self) -> Self
```

Method of the `Float` trait.

- **Inputs:**

  - `self`: type `f32` or `f64`; unit 1. Any exponent.

- **Result:** Type: `T`. The dimensionless exponential.

- **Errors:** It has no error return; overflow gives infinity, underflow can give zero, and NaN stays NaN.

- **Example:**

```rust
use ricemath_cubic_eos::Float;
let v = Float::exp(1.0_f64);
println!("exp = {v}");
```

```text
exp = 2.7182818284590455
```

- **Method:** Calls libm exponential.

### `ln`

- **In plain words:** Finds the natural logarithm of a positive value. Use it to work with large ratios.

- **Call:**

```rust
fn ln(self) -> Self
```

Method of the `Float` trait.

- **Inputs:**

  - `self`: type `f32` or `f64`; unit 1. Use a value > 0 for a finite result.

- **Result:** Type: `T`. The dimensionless natural logarithm.

- **Errors:** It has no error return; zero gives negative infinity, negative input gives NaN, and infinity stays infinity.

- **Example:**

```rust
use ricemath_cubic_eos::Float;
let v = Float::ln(10.0_f64);
println!("ln = {v}");
```

```text
ln = 2.302585092994046
```

- **Method:** Calls libm natural logarithm.

### `ln_1p`

- **In plain words:** Finds the logarithm of one plus a small change. Use it to keep small changes accurate.

- **Call:**

```rust
fn ln_1p(self) -> Self
```

Method of the `Float` trait.

- **Inputs:**

  - `self`: type `f32` or `f64`; unit 1. Use a value > -1 for a finite result.

- **Result:** Type: `T`. The dimensionless natural logarithm of one plus the input.

- **Errors:** It has no error return; -1 gives negative infinity, smaller input gives NaN, and positive infinity stays infinity.

- **Example:**

```rust
use ricemath_cubic_eos::Float;
let v = Float::ln_1p(1.0e-10_f64);
println!("ln_1p = {v}");
```

```text
ln_1p = 0.00000000009999999999500001
```

- **Method:** Calls libm log-one-plus.

### `cos`

- **In plain words:** Finds the cosine of an angle. Use it in the three-root cubic calculation.

- **Call:**

```rust
fn cos(self) -> Self
```

Method of the `Float` trait.

- **Inputs:**

  - `self`: type `f32` or `f64`; unit rad. Any finite angle for a defined result.

- **Result:** Type: `T`. A dimensionless value in [-1, 1] for finite input.

- **Errors:** It has no error return; infinite or NaN input gives NaN.

- **Example:**

```rust
use ricemath_cubic_eos::Float;
let v = Float::cos(1.0_f64);
println!("cos = {v}");
```

```text
cos = 0.5403023058681398
```

- **Method:** Calls libm cosine.

### `acos`

- **In plain words:** Finds the angle with a given cosine. Use it in the three-root cubic calculation.

- **Call:**

```rust
fn acos(self) -> Self
```

Method of the `Float` trait.

- **Inputs:**

  - `self`: type `f32` or `f64`; unit 1. Use a finite value in [-1, 1].

- **Result:** Type: `T`. An angle in rad in [0, pi].

- **Errors:** It has no error return; input outside [-1, 1] or NaN gives NaN.

- **Example:**

```rust
use ricemath_cubic_eos::Float;
let v = Float::acos(0.5_f64);
println!("acos = {v}");
```

```text
acos = 1.0471975511965979
```

- **Method:** Calls libm inverse cosine.

### `mul_add`

- **In plain words:** Multiplies two numbers and adds a third with one final rounding. Use it to keep a small balance accurate.

- **Call:**

```rust
fn mul_add(self, a: Self, b: Self) -> Self
```

Method of the `Float` trait.

- **Inputs:**

  - `self`: type `T`; unit any. First factor; any number.
  - `a`: type `T`; unit any. Second factor; any number.
  - `b`: type `T`; unit units of self * a. Added value; any number.

- **Result:** Type: `T`. The rounded product plus b, in the units of b.

- **Errors:** It has no error return; undefined operations give NaN and overflow can give infinity.

- **Example:**

```rust
use ricemath_cubic_eos::Float;
let v = Float::mul_add(2.0_f64, 3.0, 4.0);
println!("mul_add = {v}");
```

```text
mul_add = 10
```

- **Method:** Calls libm fused multiply-add.

### `is_finite`

- **In plain words:** Tells you whether a number can be used as a finite value. Use it to detect infinity or an undefined result.

- **Call:**

```rust
fn is_finite(self) -> bool
```

Method of the `Float` trait.

- **Inputs:**

  - `self`: type `f32` or `f64`; unit any units. Any number.

- **Result:** Type: `bool`. True for finite values and false for infinity or NaN.

- **Errors:** It has no error return.

- **Example:**

```rust
use ricemath_cubic_eos::Float;
let v = Float::is_finite(f64::NAN);
println!("is_finite = {v}");
```

```text
is_finite = false
```

- **Method:** Uses the number type's finite-value test.

### `m_factor_batch`

- **In plain words:** Runs `m_factor` for many acentric factors in one call. Use it when you have a list of components.

- **Call:**

```rust
pub fn m_factor_batch<T: Float>(
    family: Family,
    omega: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError>
```

- **Inputs:**

  - `family`: type `Family`; unit none. The equation family.
  - `omega`: type `&[T]`; unit none. Acentric factors, each finite in [-1, 3].
  - `out`: type `&mut [Result<T, Error>]`; unit none. One result per lane; same length as `omega`.

- **Result:** Type: `Result<(), BatchError>`. Each lane of `out` holds the value or the error of `m_factor`.

- **It fails when:** `out` has a different length; nothing is written.

- **Errors:** `BatchError` when a slice length differs; nothing is written. A bad element gives its scalar error in its own lane. See [Errors](#errors).

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let mut out = [Ok(0.0_f64); 2];
eos::batch::m_factor_batch(eos::Family::Pr, &[0.0, 0.1], &mut out)
    .unwrap();
println!("first = {:?}", out[0]);
```

```text
first = Ok(0.37464)
```

- **Method:** Runs the single-value function on each lane, in chunks of at most 64.

### `alpha_batch`

- **In plain words:** Runs `alpha` for many pairs of acentric factor and reduced temperature in one call.

- **Call:**

```rust
pub fn alpha_batch<T: Float>(
    family: Family,
    omega: &[T],
    tr: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError>
```

- **Inputs:**

  - `family`: type `Family`; unit none. The equation family.
  - `omega`: type `&[T]`; unit none. Acentric factors, each finite in [-1, 3].
  - `tr`: type `&[T]`; unit none. Reduced temperatures, each finite and > 0; same length as `omega`.
  - `out`: type `&mut [Result<T, Error>]`; unit none. One result per lane; same length as `omega`.

- **Result:** Type: `Result<(), BatchError>`. Each lane of `out` holds the value or the error of `alpha`.

- **It fails when:** A slice has a different length; nothing is written.

- **Errors:** `BatchError` when a slice length differs; nothing is written. A bad element gives its scalar error in its own lane. See [Errors](#errors).

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let mut out = [Ok(0.0_f64); 1];
eos::batch::alpha_batch(eos::Family::Pr, &[0.2], &[1.0], &mut out)
    .unwrap();
println!("alpha = {:?}", out[0]);
```

```text
alpha = Ok(1.0)
```

- **Method:** Runs the single-value function on each lane, in chunks of at most 64.

### `ln_phi_shift_batch`

- **In plain words:** Runs `ln_phi_shift` for many volume shifts and states in one call.

- **Call:**

```rust
pub fn ln_phi_shift_batch<T: Float>(
    c: &[T],
    t: &[T],
    p: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError>
```

- **Inputs:**

  - `c`: type `&[T]`; unit m^3/mol. Volume shifts, each finite.
  - `t`: type `&[T]`; unit K. temperatures, each finite and > 0; same length as `c`.
  - `p`: type `&[T]`; unit Pa. pressures, each finite and > 0; same length as `c`.
  - `out`: type `&mut [Result<T, Error>]`; unit none. One result per lane; same length as `c`.

- **Result:** Type: `Result<(), BatchError>`. Each lane of `out` holds the value or the error of `ln_phi_shift`.

- **It fails when:** A slice has a different length; nothing is written.

- **Errors:** `BatchError` when a slice length differs; nothing is written. A bad element gives its scalar error in its own lane. See [Errors](#errors).

- **Example:**

```rust
use ricemath_cubic_eos as eos;
let mut out = [Ok(0.0_f64); 1];
eos::batch::ln_phi_shift_batch(&[3e-5], &[300.0], &[1e5], &mut out)
    .unwrap();
println!("negative = {}", out[0].is_ok_and(|v| v < 0.0));
```

```text
negative = true
```

- **Method:** Runs the single-value function on each lane, in chunks of at most 64.

### `force_scalar_kernel`

- **In plain words:** Makes the batch functions use the scalar kernel. It exists with the `simd` feature. Tests use it to compare the kernels.

- **Call:**

```rust
pub fn force_scalar_kernel(on: bool)
```

- **Inputs:**

  - `on`: type `bool`; unit none. True forces the scalar kernel; false lets the processor check choose.

- **Result:** Type: `()`. `batch_kernel` then names the kernel in use.

- **It fails when:** It does not fail.

- **Errors:** None.

- **Example:**

```rust
use ricemath_cubic_eos as eos;
eos::batch::force_scalar_kernel(true);
println!("kernel = {}", eos::batch::batch_kernel());
```

```text
kernel = scalar
```

- **Method:** Sets a flag that the kernel choice reads.

## Errors

Fallible functions return `Result<_, Error>`; `omega_a` and `omega_b` return scalars.
`Error` is non-exhaustive. Match specific variants and keep a fallback arm.

| Error | Trigger |
|---|---|
| `InvalidInput { name, reason }` | Nonfinite or out-of-domain arguments, wrong slice lengths, or insufficient work/output space. |
| `NoValue { reason }` | A nonfinite computed result or no admissible cubic root. |
| `NoConvergence { reason }` | A balance, flash, stability or saturation solver reaches its iteration limit. |

What to correct:

- `InvalidInput`: read `name` to find the argument and `reason` to see the rule. Fix that argument.
- `NoValue`: the inputs are valid but no result exists. Move the state, for example change T or P.
- `NoConvergence`: the solver reached its limit. Change the feed, T or P, or check the K values.

Rules for inputs:

Components require finite tc > 0, pc > 0 and omega in [−1, 3]. Temperatures and pressures
must be finite and positive. Composition slices need one finite nonnegative entry per component
and a finite positive sum; the functions normalize them. The crate supplies no component data.
`kij` is empty for zero interactions, or a symmetric row-major n × n matrix with zero diagonal;
each entry must be finite and less than one, and symmetry is checked exactly.
Pure and mixture attraction functions reject a nonpositive alpha root factor.
Fugacity and residual functions need Z > B; pressure needs v > b. Rachford-Rice needs positive
finite K values with values on both sides of one among active feed components.
Volume translation accepts finite caller shifts; it does not enforce a positive translated volume.
Helpers such as `MixParams::reduced` and the `Reduced` logarithms do not validate their inputs.
Model validity ranges are documented in [spec/](https://github.com/ricemath/ricemath-cubic-eos/blob/main/spec/), not enforced by input checks.

## Number types

Each plain function `name` takes `f64`; `name_f32` takes `f32` and rounds the result one time;
`name_u` takes measured numbers; and `name_ratio` takes integers and exact ratios. For example,
`omega_a(Family::Pr)` returns `0.4572355289213822`, `m_factor_f32(Family::Pr, 0.0_f32)` returns
`0.37464`, and `eos::m_factor_u(Family::Pr, Measured::new(0.0_f64, 0.1)?)` returns a measured
value centered at `0.37464`. `ln_phi_shift_ratio((3, 100_000), 300, 100_000)` returns the exact
fraction `-250_000_000_000/207_861_565_453_831`. A ratio form keeps an exact result when its
formula uses only integer arithmetic and whole powers; other ratio forms return an `f64`. A 64-bit integer that
`f64` cannot hold is an error. The complete list is in `docs/number-forms.tsv`.

Use `f32` or `f64` through the sealed `Float` trait; an `_f32` or `_f64` input literal chooses
the type. The crate allocates nothing. Mixture, fugacity and residual work slices need
`MIX_WORK × n` entries; flash needs `FLASH_WORK × n`. Component output slices need at least n.
For `no_std`, use `default-features = false` in the dependency.
All transcendental math uses `libm`. The crate has two dependencies: `libm`, for the elementary functions, and `ricemath-core`, for the measured-value and fraction types used by the uncertain API.

`Float` supplies `from_f64`, `to_f64`, `abs`, `sqrt`, `cbrt`, `exp`, `ln`, `ln_1p`, `cos`, `acos`, `mul_add` and `is_finite`. For `f64`, the inherent method wins on a plain call. Use `Float::sqrt(x)` or `<f32 as Float>::from_f64(v)` to call the trait method.

`pt_flash` does not run a stability test. Its single-phase labels come from K signs or the
vapor fraction; a trivial solution returns `FlashPhase::Single` with NaN vapor fraction.
It may return `NoConvergence` near critical points. PH flash is outside this release.

## Accuracy

We compared each function that has reference values with those values. The [validation report](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/validation-report.json) lists each of them in each number type that its tests cover. For the 23 core functions of the first release the report has 3,153 test rows per type, and 291 of them check that an error is returned.

- The reference values come from 60-digit calculations that a second 80-digit calculation checked.
- A separate program uses numpy and scipy in float64 to check the same mathematics. Other checks test properties and material balances.
- The report gives the error in units of machine epsilon times the size of the reference value. The report states a bound for each function.

Of the 23 core functions, the largest error is in `pressure`. For `f64` it is 152,700 units, about 3.4e-11 of the value (bound: 1,049,000 units). For `f32` it is 61,890 units, about 7.4e-03 of the value (bound: 262,100 units).

These are measurements on test cases. They are not global accuracy guarantees. Near-double roots and Gibbs energy ties are not in the test set.

## Sources

The methods are the cubic equations of state of van der Waals, Soave (SRK) and Peng and Robinson (PR and PR78), the Peneloux volume shift, the Wilson K-value estimate, the Rachford-Rice equation, successive substitution for the flash, textbook cubic-root solutions and van der Waals one-fluid mixing. The code was written new from these formulas as the authors recalled them. No book or paper was read, and no code of another library was ported. Reference values for the tests come from the Python packages mpmath, numpy and scipy, which the authors called but did not read. [PROVENANCE.md](https://github.com/ricemath/ricemath-cubic-eos/blob/main/PROVENANCE.d/_frame.md) has the citation table with a Read column, and [NOTICE](https://github.com/ricemath/ricemath-cubic-eos/blob/main/NOTICE) has the licence notices.

### ph_flash
**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar enthalpy.

See the [caloric flash reference](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/functions.md#ph_flash) for caller heat capacities, units and temperature bounds.

### ps_flash
**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar entropy.

See the [caloric flash reference](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/functions.md#ps_flash) for caller heat capacities, units and temperature bounds.

## Excess-Gibbs mixing rules and asymmetric interaction matrices

Import from `mixing_ge`. Call `value` on a KijModel; `new` makes a KijModel or a MixtureGe.

### value

**Availability:** Rust only.

**In plain words:** Gives the interaction parameter k_ij of one pair at one temperature. The matrix may be asymmetric.

**Inputs:** `i`, `j` (index): component numbers. `t` (K): temperature > 0.

**Result:** k_ij = A_ij + B_ij t + C_ij / t, dimensionless. An index outside the matrix gives 0.

**It fails when:** It has no error return; a nonpositive t gives a nonfinite value that the rules reject.

**Method:** Evaluates the stated form with the caller's A, B and C.

### vdw_asym_params

**Availability:** Rust only.

**In plain words:** Finds the mixture a and b with the van der Waals one-fluid rule and an asymmetric, temperature-dependent k_ij. Call it first, then ln_phi_ge.

**Inputs:** `mix` (no unit): a MixtureGe. `x` (1 or mol): n finite entries >= 0 with a sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 4 * n entries (GE_WORK * n).

**Result:** GeParams with a in Pa m⁶/mol² and b in m³/mol; work holds the partial terms for ln_phi_ge.

**It fails when:** An input breaks a stated rule, k_ij(t) is not finite or is >= 1, or the result is not finite.

**Method:** a = sum x_i x_j (1 - k_ij) sqrt(a_i a_j); b = sum x_i b_i.

### huron_vidal_params

**Availability:** Rust only.

**In plain words:** Finds a and b with the Huron-Vidal rule from the molar excess Gibbs energy and ln gamma that you give. The interaction matrix is not used.

**Inputs:** `mix`, `x`, `t`, `work` as for vdw_asym_params. `ge` (J/mol): finite molar excess Gibbs energy. `ln_gamma` (1): n finite values at the same t and x.

**Result:** GeParams (a in Pa m⁶/mol², b in m³/mol); work holds the partial terms.

**It fails when:** An input breaks a stated rule, or a is not finite and > 0 (no value).

**Method:** b = sum x_i b_i and a / b = sum x_i a_i / b_i - gE / L; the derivation is in the module doc.

### wong_sandler_params

**Availability:** Rust only.

**In plain words:** Finds a and b with the Wong-Sandler rule from the molar excess Gibbs energy and ln gamma that you give, with the interaction matrix k_ij(T).

**Inputs:** As for huron_vidal_params.

**Result:** GeParams (a in Pa m⁶/mol², b in m³/mol); work holds the partial terms.

**It fails when:** An input breaks a stated rule, k_ij(t) is not finite or is >= 1, D is not finite or equals 1, or a or b is not finite and > 0.

**Method:** b = Q / (1 - D) and a = D b R T; the derivation is in the module doc.

### ln_phi_ge

**Availability:** Rust only.

**In plain words:** Finds the natural log of the fugacity coefficient of each component for any rule of this module.

**Inputs:** `mix`, `params` (the result of the rule), `t` (K), `p` (Pa), `z` (1): a root of the cubic with z > B, `work` (the slice that the rule filled), `out` (1): n entries.

**Result:** ln phi for each component in out.

**It fails when:** An input breaks a stated rule, z is not above B, a or b is not > 0, or a result is not finite.

**Method:** Uses the partial terms of a and b from the rule in the cubic fugacity expression.

## Numbers with an uncertainty

The calls above take plain numbers and do not change. If an input is a measured number, you can give its standard deviation and get the spread of the result. The plain call comes first and the uncertain call has the same name and the same argument order, with one measured number for each input.

The measured-value types are shared by the ricemath libraries (`ricemath_core::measured`). `Measured::new` gives the shared error; `?` changes it into the `UncertainError` of this library. `Measured::from_fraction` makes an input with no uncertainty from an exact fraction.

```rust
let a = eos::pure_a(eos::Family::Pr, &comp, 300.0)?;
let t = Measured::new(300.0, 0.5)?;
let a_u = eos::pure_a_u(eos::Family::Pr, tc, pc, omega, t)?;
println!("{} +/- {}", a_u.value, a_u.std_dev);
```

The value of the uncertain result has the same bits as the plain result. Read [Numbers with an uncertainty](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and linked inputs.

## Release notes

See [Worked examples](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/examples.md) for complete Rust and Python calculations.

### Next release

- Read the new [function reference](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/functions.md) for plain explanations,
  input limits, units, results and errors.

### 0.1.1 — 2026-12-08

- Use the Rust crate at version 0.1.1 from crates.io.
- The Rust API continues to provide the gas, liquid and phase-split calculations below.

### 0.1.0 — 2026-12-07

- Calculate gas and liquid properties with four cubic equations of state:
  van der Waals, Soave-Redlich-Kwong (SRK), Peng-Robinson (PR), and PR78.
- Supply your own substance properties and pair interaction values.
  The crate includes no substance data table.
- Calculate pure-fluid and mixture attraction and co-volume values.
- Find liquid and vapor volume states, or select the root with the least residual Gibbs energy.
- Calculate fugacity coefficients to compare components between phases.
- Calculate enthalpy, entropy and Gibbs energy differences from an ideal gas.
- Calculate pressure from molar volume and apply caller-supplied volume shifts.
- Estimate vapor-to-liquid ratios with Wilson correlations.
- Solve the Rachford-Rice balance for phase amounts and compositions.
- Run a pressure-temperature flash by successive substitution.
  Convergence can be slow near a critical point.
- Use f32 or f64 numbers, including builds without the Rust standard library.
  The core allocates no memory and uses caller-owned work slices.
- Choose either the MIT licence or Apache Licence 2.0.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-cubic-eos/blob/main/CHANGELOG.d/_frame.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cubic-eos/issues).

### pt_flash_stable

**In plain words:** Finds liquid and vapor compositions at a set temperature and pressure after checking the feed for instability.

**Availability:** Rust only.

**Inputs:** A mixture, nonnegative feed amounts, temperature in K, pressure in Pa, caller scratch with `n*n + 12*n` entries, and two output slices with `n` entries each. Temperature and pressure must be finite and positive.

**Result:** Normalized liquid and vapor compositions, dimensionless roots and vapor fraction. A nonnegative stability screen returns `Single` with NaN vapor fraction and the normalized feed in both outputs. The screen uses two trial compositions and cannot prove global stability.

**It fails when:** An input or buffer length is invalid, the component alpha factor is invalid, arithmetic is nonfinite, a root is missing, stability iteration fails, or the split cannot converge within 500 iterations.

**Method:** Stability screening, followed by successive substitution with safeguarded dominant-eigenvalue acceleration and Newton steps near convergence. The original `pt_flash` remains available.

```rust
use ricemath_cubic_eos::{Component, Family, Mixture};
use ricemath_cubic_eos::flash_stable::pt_flash_stable;
let comps = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
let result = pt_flash_stable(&mix, &[1.0], 300.0, 1e5,
    &mut [0.0; 13], &mut [0.0], &mut [0.0]).unwrap();
assert!(result.v.is_nan());
```

### phase_envelope

**In plain words:** Follows a chosen number of points where a fixed liquid mixture begins to form vapor.

**Availability:** Rust only.

**Inputs:** A mixture, feed amounts, seed temperature in K, scratch with `(n+2)^2+8*(n+2)+7*n` entries, a point buffer, and a flat composition buffer. Feed amounts must be finite, nonnegative, with positive finite sum. Temperature must be finite and positive.

**Result:** Bubble points with temperature in K, pressure in Pa, dimensionless phase roots, and normalized vapor compositions. The summary marks the highest temperature and pressure among returned samples only. It does not locate a critical point or the global extrema of an envelope.

**It fails when:** Inputs or scratch are invalid, output space runs out, the seed cannot converge, or regular continuation fails. The error gives the number of complete points written.

**Method:** Newton correction of equal fugacities, with a step in the fastest changing log coordinate. The plain call fills the point buffer with a positive step of 1/32. See `phase_envelope_with_options` for branch and step choices.

```rust
use ricemath_cubic_eos::{Component, Family, Mixture};
use ricemath_cubic_eos::envelope::{phase_envelope, EnvelopePoint};
let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
let mut points = [EnvelopePoint::default(); 4];
let summary = phase_envelope(&mix, &[1.0], 140.0, &mut [0.0; 40],
    &mut points, &mut [0.0; 4]).unwrap();
assert_eq!(summary.written, 4);
```

### phase_envelope_with_options

**In plain words:** Follows part of a bubble or dew curve, with a chosen direction, step size and number of points.

**Availability:** Rust only.

**Inputs:** The same buffers and seed as `phase_envelope`, plus `EnvelopeOptions` with a branch, positive point count, and finite nonzero signed step with absolute value at most one. Each point requires n entries in the composition buffer.

**Result:** A regular segment of the chosen branch, incipient compositions and indices of sampled maxima. Positive step initially raises temperature; negative step initially lowers it. No critical point or global extrema are certified.

**It fails when:** An argument is invalid, either output buffer is exhausted, or the Newton solver reaches a singular or nonconvergent boundary. The error preserves the count and prefix of complete samples.

**Method:** Uses the same continuation equations as `phase_envelope`; selecting `EnvelopeBranch::Dew` fixes the vapor feed instead of the liquid feed. The derivation is in `src/envelope.rs`.

### critical_work_size

**In plain words:** Tells you how many scratch entries the mixture critical-point solver needs.

**Availability:** Rust only.

**Inputs:** The number of components `n`.

**Result:** A number of entries, independent of the floating-point type.

**It fails when:** It has no error return; an overflowing size saturates at `usize::MAX`.

**Method:** Computes `2*n*n + 10*n` with saturating integer arithmetic.

### critical_point

**In plain words:** Finds the temperature, pressure and molar volume where the two phases of a mixture become identical.

**Availability:** Rust only.

**Inputs:** A mixture, `n` finite positive feed amounts with a finite sum, and scratch with `critical_work_size(n)` entries. Feed amounts are normalized internally.

**Result:** A `CriticalPoint` with temperature in K, pressure in Pa and molar volume in m³/mol.

**It fails when:** Feed amounts or scratch are invalid, arithmetic has no finite value, or the critical-point iteration does not converge.

**Method:** Starts at the feed-weighted component critical temperature and a volume of 3.9 times the mixture covolume, then calls `critical_point_from`.

### critical_point_from

**In plain words:** Finds the critical point of a mixture from your temperature and volume estimate.

**Availability:** Rust only.

**Inputs:** A mixture, positive feed amounts, a finite positive `(temperature, molar volume)` estimate in K and m³/mol, and scratch with `critical_work_size(n)` entries.

**Result:** Critical temperature in K, pressure in Pa and molar volume in m³/mol. Numerical differences limit relative accuracy to about the square root of machine epsilon.

**It fails when:** Feed amounts, the estimate or scratch are invalid, arithmetic has no finite value, or the damped Newton iteration does not converge.

**Method:** Solves for a zero smallest eigenvalue of the scaled chemical-potential derivative matrix and a zero cubic derivative along its null direction, using Newton steps in log temperature and log volume.

### full_envelope_work_size

**In plain words:** Tells you how many scratch entries the joined bubble and dew curve needs.

**Availability:** Rust only.

**Inputs:** The number of components `n`.

**Result:** Enough entries for both critical-point solving and branch continuation.

**It fails when:** It has no error return; a size overflow gives `usize::MAX`.

**Method:** Takes the larger of `critical_work_size(n)` and `(n+2)^2 + 8*(n+2) + 7*n`.

### full_phase_envelope

**In plain words:** Joins the bubble and dew curves at the critical point and refines their highest temperature and pressure.

**Availability:** Rust only.

**Inputs:** A mixture, positive feed amounts, a finite positive seed temperature in K below the critical point where both branches converge, and `FullEnvelopeOptions` with a finite positive step at most one and a positive point limit per branch. Scratch needs `full_envelope_work_size(n)` entries; output space needs `2*points+1` points and `n` composition entries per point.

**Result:** Bubble samples, one critical point with identical phase roots and feed composition, then dew samples in reverse order toward the seed. The summary gives the written count, critical index and point, and refined temperature and pressure maxima in K and Pa.

**It fails when:** Inputs or buffers are invalid, the critical-point solve fails, either branch cannot reach the critical neighbourhood within its point limit, or extremum refinement fails. Errors include a count of complete samples written.

**Method:** Solves the critical conditions, continues each equal-fugacity branch toward that point, joins them, and refines interior sampled maxima between neighbouring points with golden-section search. Near the critical singularity, continuation stops within one step of the critical point, or within eight steps if the corrector fails.

## Caller-supplied alpha functions

These functions are in `alpha`. Use `Family::Srk` with `AlphaForm::Rk1949` for the
Redlich-Kwong 1949 model. Twu and Mathias-Copeman parameters are caller inputs;
there is no parameter table. Each example shows a plain call. To choose another
alpha form, replace `AlphaForm::Rk1949` with its parameterized variant.

### alpha_derivs

**In plain words:** Calculates how the attraction multiplier changes with temperature for a chosen alpha form.

**Availability:** Rust only.

**Inputs:** `form`: `AlphaForm::Rk1949`, `Twu { l, m, n }`, or `MathiasCopeman { c1, c2, c3 }`, with finite dimensionless parameters; finite positive `tc` and `t` in K.

**Result:** `AlphaDerivs` with dimensionless `value`, `d1` in 1/K and `d2` in 1/K².

**It fails when:** Temperature or a parameter is invalid, the Mathias-Copeman root factor is nonpositive, or arithmetic is nonfinite.

**Method:** Evaluates the chosen alpha definition and its analytic first and second temperature derivatives.

```rust
use ricemath_cubic_eos::alpha::{AlphaForm, alpha_derivs};
let d = alpha_derivs(AlphaForm::Rk1949, 190.0_f64, 190.0).unwrap();
assert_eq!(d.value, 1.0);
assert!((d.d1 + 0.5 / 190.0).abs() < 1e-15);
```

### pure_a_derivs

**In plain words:** Calculates attraction and its temperature changes for one substance using a chosen alpha form.

**Availability:** Rust only.

**Inputs:** `family`, `form`, a component with finite positive `tc` in K and `pc` in Pa and finite `omega` in [-1, 3], and finite positive `t` in K.

**Result:** `AlphaDerivs` with attraction in Pa m⁶/mol², its first derivative in Pa m⁶/(mol² K), and its second derivative in Pa m⁶/(mol² K²).

**It fails when:** Component data, temperature or form parameters are invalid, the root factor is nonpositive, or arithmetic is nonfinite.

**Method:** Scales `alpha_derivs` by the critical attraction constant of the selected family.

```rust
use ricemath_cubic_eos::alpha::{AlphaForm, pure_a_derivs};
use ricemath_cubic_eos::{Component, Family, pure_a};
let c = Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 };
let d = pure_a_derivs(Family::Srk, AlphaForm::Rk1949, &c,
    c.tc).unwrap();
let a = pure_a(Family::Srk, &c, c.tc).unwrap();
assert!((d.value - a).abs() <= 1e-12 * a);
```

### pressure_alpha

**In plain words:** Calculates the pressure of one substance using a chosen alpha form.

**Availability:** Rust only.

**Inputs:** `family`, `form`, valid component data, finite positive `t` in K, and finite positive molar volume `v` in m³/mol greater than the co-volume b.

**Result:** Pressure in Pa; a finite negative model pressure can be returned.

**It fails when:** Component data, temperature, form parameters or volume are invalid, or arithmetic is nonfinite.

**Method:** Uses the attraction from `pure_a_derivs` in the cubic pressure equation.

```rust
use ricemath_cubic_eos::alpha::{AlphaForm, pressure_alpha};
use ricemath_cubic_eos::{Component, Family};
let c = Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 };
let p = pressure_alpha(Family::Srk, AlphaForm::Rk1949, &c, 250.0,
    1e-3).unwrap();
assert!(p > 0.0);
```

### z_alpha

**In plain words:** Finds the volume ratio of one substance to an ideal gas using a chosen alpha form.

**Availability:** Rust only.

**Inputs:** `family`, `form`, valid component data, finite positive `t` in K and `p` in Pa, and `phase` (`Liquid`, `Vapor`, or `Stable`).

**Result:** The dimensionless compressibility factor Z for the selected phase.

**It fails when:** Inputs or the root factor are invalid, arithmetic is nonfinite, or no physical root is available.

**Method:** Builds reduced attraction and co-volume, then selects a cubic root with `z_phase`.

```rust
use ricemath_cubic_eos::alpha::{AlphaForm, z_alpha};
use ricemath_cubic_eos::{Component, Family, Phase};
let c = Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 };
let z = z_alpha(Family::Srk, AlphaForm::Rk1949, &c, 300.0, 1e5,
    Phase::Vapor).unwrap();
assert!(z > 0.9 && z < 1.0);
```

### ln_phi_alpha

**In plain words:** Calculates a correction for the tendency of one substance to leave a phase using a chosen alpha form.

**Availability:** Rust only.

**Inputs:** The same family, form, component, temperature in K, pressure in Pa and phase as `z_alpha`.

**Result:** A pair `(ln_phi, z)` of dimensionless values.

**It fails when:** The inputs are invalid, arithmetic is nonfinite, or no physical root is available.

**Method:** Selects the phase root and evaluates the residual Helmholtz derivative for that root.

```rust
use ricemath_cubic_eos::alpha::{AlphaForm, ln_phi_alpha};
use ricemath_cubic_eos::{Component, Family, Phase};
let c = Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 };
let (lp, z) = ln_phi_alpha(Family::Srk, AlphaForm::Rk1949, &c, 300.0,
    1e5, Phase::Vapor).unwrap();
assert!(lp < 0.0 && lp > -0.1 && z < 1.0);
```

### mixture_pressure_alpha

**In plain words:** Calculates mixture pressure with a chosen alpha form for each substance.

**Availability:** Rust only.

**Inputs:** A valid `Mixture`, at least n `forms`, exactly n finite nonnegative amounts `x` with finite positive sum, finite positive `t` in K, finite positive `v` in m³/mol greater than mixture b, and at least `ALPHA_WORK * n` scratch entries.

**Result:** Mixture pressure in Pa; a finite negative model pressure can be returned.

**It fails when:** An amount, temperature, form parameter, volume or buffer length is invalid, or arithmetic is nonfinite.

**Method:** Normalizes amounts and mixes attraction by geometric means with the supplied kij and co-volume by mole fractions before evaluating pressure.

```rust
use ricemath_cubic_eos::alpha::{ALPHA_WORK, AlphaForm,
    mixture_pressure_alpha};
use ricemath_cubic_eos::{Component, Family, Mixture};
let comps = [
    Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 },
    Component { tc: 425.1, pc: 3.8e6, omega: 0.2 },
];
let mix = Mixture::new(Family::Srk, &comps, &[]).unwrap();
let forms = [AlphaForm::Rk1949; 2];
let mut work = [0.0; 2 * ALPHA_WORK];
let p = mixture_pressure_alpha(&mix, &forms, &[0.4, 0.6], 300.0, 1e-3,
    &mut work).unwrap();
assert!(p > 0.0);
```

### mixture_z_alpha

**In plain words:** Finds the volume ratio of a mixture to an ideal gas with a chosen alpha form for each substance.

**Availability:** Rust only.

**Inputs:** A valid `Mixture`, at least n `forms`, exactly n finite nonnegative amounts `x` with finite positive sum, `Conditions` with finite positive temperature in K and pressure in Pa and a phase choice, and at least `ALPHA_WORK * n` scratch entries.

**Result:** The dimensionless mixture compressibility factor Z for the chosen phase.

**It fails when:** An input or buffer length is invalid, arithmetic is nonfinite, or no physical root is available.

**Method:** Mixes attraction and co-volume, builds reduced parameters, and selects the phase root.

```rust
use ricemath_cubic_eos::alpha::{ALPHA_WORK, AlphaForm, Conditions,
    mixture_z_alpha};
use ricemath_cubic_eos::{Component, Family, Mixture, Phase};
let comps = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
let mix = Mixture::new(Family::Srk, &comps, &[]).unwrap();
let mut work = [0.0; ALPHA_WORK];
let cond = Conditions { t: 300.0, p: 1e5, phase: Phase::Vapor };
let z = mixture_z_alpha(&mix, &[AlphaForm::Rk1949], &[1.0], &cond, &mut
    work).unwrap();
assert!(z > 0.9 && z < 1.0);
```

### mixture_ln_phi_alpha

**In plain words:** Calculates phase corrections for every substance in a mixture using chosen alpha forms.

**Availability:** Rust only.

**Inputs:** The mixture, forms, amounts, conditions and scratch of `mixture_z_alpha`, plus `out` with at least n entries.

**Result:** Returns dimensionless Z and writes dimensionless ln phi for each component into `out`.

**It fails when:** An input or buffer length is invalid, arithmetic is nonfinite, or no physical root is available. Output and scratch can be partly written on failure.

**Method:** Uses geometric-mean mixture attraction and the residual Helmholtz composition derivative at the selected phase root.

```rust
use ricemath_cubic_eos::alpha::{ALPHA_WORK, AlphaForm, Conditions,
    mixture_ln_phi_alpha};
use ricemath_cubic_eos::{Component, Family, Mixture, Phase};
let comps = [
    Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 },
    Component { tc: 425.1, pc: 3.8e6, omega: 0.2 },
];
let mix = Mixture::new(Family::Srk, &comps, &[]).unwrap();
let forms = [AlphaForm::Rk1949; 2];
let (mut work, mut out) = ([0.0; 2 * ALPHA_WORK], [0.0; 2]);
let cond = Conditions { t: 300.0, p: 1e5, phase: Phase::Vapor };
let z = mixture_ln_phi_alpha(&mix, &forms, &[0.4, 0.6], &cond, &mut
    work, &mut out).unwrap();
assert!(z > 0.0 && out.iter().all(|lp| lp.is_finite()));
```

## Numbers with an uncertainty (Rust)

Each plain function above keeps its form. The `_u` functions take one measured number (value and standard deviation) for each real input, in the order of the plain function. The `_propagate` functions take arrays and an optional correlation matrix, and also return the gradient. The value of the result has the same bits as the plain result. Details are in [the function reference](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/functions.md).

### exact

**In plain words:** Makes a measured number with no uncertainty.

**Inputs:** `value`: the number.

**Result:** A measured number with standard deviation 0.

**It fails when:** It does not fail.

**Method:** Stores the value and a standard deviation of 0.

### std_dev

**In plain words:** Reads the standard deviation of a measured number.

**Inputs:** A measured number.

**Result:** Its standard deviation.

**It fails when:** It does not fail.

**Method:** Returns the stored field.

### m_factor_u

**In plain words:** Gives the temperature-rule factor m with its uncertainty, for an acentric factor with a standard deviation.

**Inputs:** `family`; `omega`: measured acentric factor in [-1, 3].

**Result:** The value of `m_factor` with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is bad, or the PR78 switch is a jump.

**Method:** Exact derivative of the polynomial, computed in f64.

### m_factor_propagate

**In plain words:** Gives the same as `m_factor_u` from arrays, with a correlation matrix, and the gradient.

**Inputs:** `family`; arrays of one value and one standard deviation; an optional correlation matrix.

**Result:** The result of `m_factor_u` and the gradient.

**It fails when:** As `m_factor_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

### alpha_u

**In plain words:** Gives the temperature multiplier alpha with its uncertainty, for a measured omega and a measured reduced temperature.

**Inputs:** `family`; `omega` and `tr`, each measured.

**Result:** The value of `alpha` with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or the PR78 switch is a jump.

**Method:** Exact partial derivatives of (1 + m (1 - sqrt(tr)))^2.

### alpha_propagate

**In plain words:** Gives the same as `alpha_u` from arrays, with a correlation matrix, and the gradient.

**Inputs:** `family`; arrays of two values and two standard deviations; an optional correlation matrix.

**Result:** The result of `alpha_u` and the gradient.

**It fails when:** As `alpha_u`, or the matrix is not valid.

**Method:** Variance with the full gradient and the matrix.

### pure_a_u

**In plain words:** Gives the attraction parameter with its uncertainty, for a measured critical temperature, critical pressure, acentric factor and temperature.

**Inputs:** `family`; `tc`, `pc`, `omega`, `t`, each measured.

**Result:** The value of `pure_a` with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or the PR78 switch is a jump.

**Method:** Exact partial derivatives of ac (1 + m (1 - sqrt(t / tc)))^2.

### pure_a_propagate

**In plain words:** Gives the same as `pure_a_u` from arrays, with a correlation matrix, and the gradient.

**Inputs:** `family`; arrays of four values and four standard deviations; an optional correlation matrix.

**Result:** The result of `pure_a_u` and the gradient.

**It fails when:** As `pure_a_u`, or the matrix is not valid.

**Method:** Variance with the full gradient and the matrix.

### pure_da_dt_u

**In plain words:** Gives the temperature derivative of the attraction parameter with its uncertainty.

**Inputs:** `family`; `tc`, `pc`, `omega`, `t`, each measured.

**Result:** The value of `pure_da_dt` with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or the PR78 switch is a jump.

**Method:** Exact partial derivatives of -(ac m s) / sqrt(tc t).

### pure_da_dt_propagate

**In plain words:** Gives the same as `pure_da_dt_u` from arrays, with a correlation matrix, and the gradient.

**Inputs:** `family`; arrays of four values and four standard deviations; an optional correlation matrix.

**Result:** The result of `pure_da_dt_u` and the gradient.

**It fails when:** As `pure_da_dt_u`, or the matrix is not valid.

**Method:** Variance with the full gradient and the matrix.

### pure_b_u

**In plain words:** Gives the co-volume b with its uncertainty, for measured inputs.

**More detail:** The gradient with respect to omega is 0: omega is only checked.

**How it fits:** Same inputs as [`pure_b`](#pure_b), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** `family`; measured `tc`, `pc`, `omega`.

**Result:** The value of `pure_b` with its standard deviation and an optional warning.

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

### pure_b_propagate

**In plain words:** Gives the same as `pure_b_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, pc, omega]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`pure_b_u`](#pure_b_u).

**Availability:** Rust only.

**Inputs:** Arrays of 3 values and 3 standard deviations; an optional correlation matrix; plain arguments as for `pure_b_u`.

**Result:** The result of `pure_b_u` and the gradient.

**It fails when:** As `pure_b_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

### z_roots_u

**In plain words:** Gives the real roots of the cubic with their uncertainty, for a measured A and a measured B.

**More detail:** Each of the three result slots is available or has a reason. An unused slot is unavailable with the reason `no such root`. At a double root the slope is not finite: the slot is unavailable. When the number of roots changes within 2 standard deviations, a small step is a corner (warning near_limit) and a larger step is a jump, so the slot is unavailable. A or B within 2 standard deviations of its limit gives the warning near_limit.

**How it fits:** Same inputs as [`z_roots`](#z_roots), each as a measured number.

**Availability:** Rust only.

**Inputs:** `family`; `a`: measured A, at least 0; `b`: measured B, above 0.

**Result:** The count of roots and, for each slot, the root with its standard deviation and an optional warning.

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact slope of each root from the derivative of the cubic, computed in f64.

### z_roots_propagate

**In plain words:** Gives the same as `z_roots_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[a, b]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite. This form promises the full gradient, so a slot at a double root is unavailable also when the inputs are exact.

**How it fits:** Lower-level form of [`z_roots_u`](#z_roots_u).

**Availability:** Rust only.

**Inputs:** `family`; arrays of 2 values and 2 standard deviations; an optional correlation matrix.

**Result:** The result of `z_roots_u` and the gradient of each slot.

**It fails when:** As `z_roots_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

### z_phase_u

**In plain words:** Gives the chosen root of the cubic with its uncertainty, for a measured A and a measured B.

**More detail:** The root count changes at a fold, and the stable root switches where the Gibbs energies of two roots are equal. A change within 2 standard deviations is a corner (warning near_limit) when the step is small and a jump (an error) when it is larger. A or B within 2 standard deviations of its limit gives the warning near_limit.

**How it fits:** Same inputs as [`z_phase`](#z_phase); the phase stays a plain argument.

**Availability:** Rust only.

**Inputs:** `family`; `a` and `b`, each measured; `phase`.

**Result:** The value of `z_phase` with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or the change of root is a jump.

**Method:** Exact slope of the chosen root from the derivative of the cubic, computed in f64.

### z_phase_propagate

**In plain words:** Gives the same as `z_phase_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[a, b]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`z_phase_u`](#z_phase_u).

**Availability:** Rust only.

**Inputs:** `family`; arrays of 2 values and 2 standard deviations; an optional correlation matrix; `phase`.

**Result:** The result of `z_phase_u` and the gradient.

**It fails when:** As `z_phase_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

### saturation_pressure_u

**In plain words:** Gives the saturation pressure of a pure component with its uncertainty, for measured critical data, acentric factor and temperature.

**More detail:** The slope comes from the condition that the liquid and the vapor have equal fugacity, not from the loop of the solver. A temperature within 2 standard deviations of the critical temperature gives the warning near_limit. For PR78 near omega = 0.491 the polynomial of m changes: a small step is a corner and a larger step is a jump, which gives an error.

**How it fits:** Same inputs as [`saturation_pressure`](#saturation_pressure), each as a measured number.

**Availability:** Rust only.

**Inputs:** `family`; `tc`, `pc`, `omega` and `t`, each measured.

**Result:** The value of `saturation_pressure` with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or the PR78 switch is a jump.

**Method:** Exact implicit derivative of equal fugacity, computed in f64.

### saturation_pressure_propagate

**In plain words:** Gives the same as `saturation_pressure_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs and the gradient are `[tc, pc, omega, t]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`saturation_pressure_u`](#saturation_pressure_u).

**Availability:** Rust only.

**Inputs:** `family`; arrays of 4 values and 4 standard deviations; an optional correlation matrix.

**Result:** The result of `saturation_pressure_u` and the gradient.

**It fails when:** As `saturation_pressure_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

### saturation_z_u

**In plain words:** Gives the liquid and vapor compressibility at saturation with their uncertainty, for measured critical data, acentric factor and temperature.

**More detail:** Each of the two roots is available or has a reason. The slope includes the change of the saturation pressure. For PR78 near omega = 0.491 a root is a corner (warning near_limit) or a jump (unavailable), root by root.

**How it fits:** Same inputs as [`saturation_z`](#saturation_z), each as a measured number.

**Availability:** Rust only.

**Inputs:** `family`; `tc`, `pc`, `omega` and `t`, each measured.

**Result:** The liquid and the vapor root, each with its standard deviation and an optional warning.

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact implicit derivative of the root and of equal fugacity, computed in f64.

### saturation_z_propagate

**In plain words:** Gives the same as `saturation_z_u` from arrays, with a correlation matrix, and the gradient of each root.

**More detail:** The inputs and each gradient are `[tc, pc, omega, t]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`saturation_z_u`](#saturation_z_u).

**Availability:** Rust only.

**Inputs:** `family`; arrays of 4 values and 4 standard deviations; an optional correlation matrix.

**Result:** The result of `saturation_z_u` and a gradient for each root.

**It fails when:** As `saturation_z_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

### saturation_temperature_u

**In plain words:** Gives the saturation temperature of a pure component with its uncertainty, for measured critical data, acentric factor and pressure.

**More detail:** The slope comes from the condition of equal fugacity. A pressure within 2 standard deviations of the critical pressure gives the warning near_limit. For PR78 near omega = 0.491 the result is a corner or a jump, as for `saturation_pressure_u`.

**How it fits:** Same inputs as [`saturation_temperature`](#saturation_temperature), each as a measured number.

**Availability:** Rust only.

**Inputs:** `family`; `tc`, `pc`, `omega` and `p`, each measured.

**Result:** The value of `saturation_temperature` with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or the PR78 switch is a jump.

**Method:** Exact implicit derivative of equal fugacity, computed in f64.

### saturation_temperature_propagate

**In plain words:** Gives the same as `saturation_temperature_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs and the gradient are `[tc, pc, omega, p]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`saturation_temperature_u`](#saturation_temperature_u).

**Availability:** Rust only.

**Inputs:** `family`; arrays of 4 values and 4 standard deviations; an optional correlation matrix.

**Result:** The result of `saturation_temperature_u` and the gradient.

**It fails when:** As `saturation_temperature_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

### alpha_derivs_u

**In plain words:** Gives alpha and its first and second derivatives with respect to T with its uncertainty, for measured inputs.

**More detail:** Each of the three outputs has its own standard deviation. For the Mathias-Copeman form, within 2 standard deviations of T = Tc the value is a corner (warning near_limit) and a second derivative that steps is unavailable.

**How it fits:** Same inputs as [`alpha_derivs`](#alpha_derivs), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** `form` (plain); measured `tc`, `t`.

**Result:** `value`, `d1` and `d2`, each with its standard deviation (or the reason why it is unavailable).

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

### alpha_derivs_propagate

**In plain words:** Gives the same as `alpha_derivs_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, t]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`alpha_derivs_u`](#alpha_derivs_u).

**Availability:** Rust only.

**Inputs:** Arrays of 2 values and 2 standard deviations; an optional correlation matrix; plain arguments as for `alpha_derivs_u`.

**Result:** The result of `alpha_derivs_u` and the gradient.

**It fails when:** As `alpha_derivs_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

### pure_a_derivs_u

**In plain words:** Gives the attraction a and its first and second derivatives with respect to T with its uncertainty, for measured inputs.

**More detail:** Each of the three outputs has its own standard deviation. The Mathias-Copeman switch at T = Tc is a corner or, for an output that steps, unavailable.

**How it fits:** Same inputs as [`pure_a_derivs`](#pure_a_derivs), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** `family`, `form` (plain); measured `tc`, `pc`, `omega`, `t`.

**Result:** `value`, `d1` and `d2`, each with its standard deviation (or the reason why it is unavailable).

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

### pure_a_derivs_propagate

**In plain words:** Gives the same as `pure_a_derivs_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, pc, omega, t]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`pure_a_derivs_u`](#pure_a_derivs_u).

**Availability:** Rust only.

**Inputs:** Arrays of 4 values and 4 standard deviations; an optional correlation matrix; plain arguments as for `pure_a_derivs_u`.

**Result:** The result of `pure_a_derivs_u` and the gradient.

**It fails when:** As `pure_a_derivs_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

### pressure_alpha_u

**In plain words:** Gives the pressure from the volume with a caller alpha form with its uncertainty, for measured inputs.

**More detail:** The Mathias-Copeman switch at T = Tc is a corner and gives the warning near_limit.

**How it fits:** Same inputs as [`pressure_alpha`](#pressure_alpha), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** `family`, `form` (plain); measured `tc`, `pc`, `omega`, `t`, `v`.

**Result:** The value of `pressure_alpha` with its standard deviation and an optional warning.

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

### pressure_alpha_propagate

**In plain words:** Gives the same as `pressure_alpha_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, pc, omega, t, v]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`pressure_alpha_u`](#pressure_alpha_u).

**Availability:** Rust only.

**Inputs:** Arrays of 5 values and 5 standard deviations; an optional correlation matrix; plain arguments as for `pressure_alpha_u`.

**Result:** The result of `pressure_alpha_u` and the gradient.

**It fails when:** As `pressure_alpha_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

### z_alpha_u

**In plain words:** Gives the compressibility factor of a chosen root with a caller alpha form with its uncertainty, for measured inputs.

**More detail:** The slope of the root is the implicit derivative of the cubic. At a fold of the cubic it has no single slope and the call gives an error.

**How it fits:** Same inputs as [`z_alpha`](#z_alpha), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** `family`, `form`, `phase` (plain); measured `tc`, `pc`, `omega`, `t`, `p`.

**Result:** The value of `z_alpha` with its standard deviation and an optional warning.

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

### z_alpha_propagate

**In plain words:** Gives the same as `z_alpha_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, pc, omega, t, p]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`z_alpha_u`](#z_alpha_u).

**Availability:** Rust only.

**Inputs:** Arrays of 5 values and 5 standard deviations; an optional correlation matrix; plain arguments as for `z_alpha_u`.

**Result:** The result of `z_alpha_u` and the gradient.

**It fails when:** As `z_alpha_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

### ln_phi_alpha_u

**In plain words:** Gives the logarithm of the fugacity coefficient and Z with a caller alpha form with its uncertainty, for measured inputs.

**More detail:** Both outputs use the implicit derivative of the root Z. At a fold of the cubic the call gives an error.

**How it fits:** Same inputs as [`ln_phi_alpha`](#ln_phi_alpha), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** `family`, `form`, `phase` (plain); measured `tc`, `pc`, `omega`, `t`, `p`.

**Result:** `ln_phi` and `z`, each with its standard deviation (or the reason why it is unavailable).

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

### ln_phi_alpha_propagate

**In plain words:** Gives the same as `ln_phi_alpha_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, pc, omega, t, p]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`ln_phi_alpha_u`](#ln_phi_alpha_u).

**Availability:** Rust only.

**Inputs:** Arrays of 5 values and 5 standard deviations; an optional correlation matrix; plain arguments as for `ln_phi_alpha_u`.

**Result:** The result of `ln_phi_alpha_u` and the gradient.

**It fails when:** As `ln_phi_alpha_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

### ln_phi_shift_u

**In plain words:** Gives the volume-translation term of ln phi with its uncertainty, for measured inputs.

**More detail:** The function is smooth for `t` > 0 and `p` > 0.

**How it fits:** Same inputs as [`ln_phi_shift`](#ln_phi_shift), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** measured `c`, `t`, `p`.

**Result:** The value of `ln_phi_shift` with its standard deviation and an optional warning.

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

### pressure_u

**In plain words:** Gives the pressure from a measured temperature and molar volume with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`pressure`](#pressure), with a measured number for `t`, `v`; `mix` and `x` are exact.

**Availability:** Rust only.

**Inputs:** measured `t`, `v`; the other arguments as for `pressure`.

**Result:** The value of `pressure`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `pressure`.

### residual_enthalpy_u

**In plain words:** Gives the residual enthalpy with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`residual_enthalpy`](#residual_enthalpy), with a measured number for `t`, `p`, `z`; `mix` and `x` are exact.

**Availability:** Rust only.

**Inputs:** measured `t`, `p`, `z`; the other arguments as for `residual_enthalpy`.

**Result:** The value of `residual_enthalpy`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `residual_enthalpy`.

### residual_entropy_u

**In plain words:** Gives the residual entropy with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`residual_entropy`](#residual_entropy), with a measured number for `t`, `p`, `z`; `mix` and `x` are exact.

**Availability:** Rust only.

**Inputs:** measured `t`, `p`, `z`; the other arguments as for `residual_entropy`.

**Result:** The value of `residual_entropy`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `residual_entropy`.

### residual_gibbs_u

**In plain words:** Gives the residual Gibbs energy with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`residual_gibbs`](#residual_gibbs), with a measured number for `t`, `p`, `z`; `mix` and `x` are exact.

**Availability:** Rust only.

**Inputs:** measured `t`, `p`, `z`; the other arguments as for `residual_gibbs`.

**Result:** The value of `residual_gibbs`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `residual_gibbs`.

### mixture_d2a_dt2_u

**In plain words:** Gives the second temperature derivative of the mixture parameter a with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`mixture_d2a_dt2`](#mixture_d2a_dt2), with a measured number for `t`; `mix` and `x` are exact.

**Availability:** Rust only.

**Inputs:** measured `t`; the other arguments as for `mixture_d2a_dt2`.

**Result:** The value of `mixture_d2a_dt2`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `mixture_d2a_dt2`.

### wilson_bubble_pressure_u

**In plain words:** Gives the Wilson bubble pressure with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`wilson_bubble_pressure`](#wilson_bubble_pressure), with a measured number for `t`; the components and `x` are exact.

**Availability:** Rust only.

**Inputs:** measured `t`; the other arguments as for `wilson_bubble_pressure`.

**Result:** The value of `wilson_bubble_pressure`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `wilson_bubble_pressure`.

### wilson_dew_pressure_u

**In plain words:** Gives the Wilson dew pressure with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`wilson_dew_pressure`](#wilson_dew_pressure), with a measured number for `t`; the components and `y` are exact.

**Availability:** Rust only.

**Inputs:** measured `t`; the other arguments as for `wilson_dew_pressure`.

**Result:** The value of `wilson_dew_pressure`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `wilson_dew_pressure`.

### wilson_bubble_temperature_u

**In plain words:** Gives the Wilson bubble temperature with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`wilson_bubble_temperature`](#wilson_bubble_temperature), with a measured number for `p`; the components and `x` are exact.

**Availability:** Rust only.

**Inputs:** measured `p`; the other arguments as for `wilson_bubble_temperature`.

**Result:** The value of `wilson_bubble_temperature`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `wilson_bubble_temperature`.

### wilson_dew_temperature_u

**In plain words:** Gives the Wilson dew temperature with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`wilson_dew_temperature`](#wilson_dew_temperature), with a measured number for `p`; the components and `y` are exact.

**Availability:** Rust only.

**Inputs:** measured `p`; the other arguments as for `wilson_dew_temperature`.

**Result:** The value of `wilson_dew_temperature`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `wilson_dew_temperature`.

### bubble_pressure_u

**In plain words:** Gives the bubble pressure with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`bubble_pressure`](#bubble_pressure), with a measured number for `t`; `mix` and `x` are exact.

**Availability:** Rust only.

**Inputs:** measured `t`; the other arguments as for `bubble_pressure`.

**Result:** The value of `bubble_pressure`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `bubble_pressure`.

### dew_pressure_u

**In plain words:** Gives the dew pressure with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`dew_pressure`](#dew_pressure), with a measured number for `t`; `mix` and `y` are exact.

**Availability:** Rust only.

**Inputs:** measured `t`; the other arguments as for `dew_pressure`.

**Result:** The value of `dew_pressure`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `dew_pressure`.

### ln_phi_shift_propagate

**In plain words:** Gives the same as `ln_phi_shift_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[c, t, p]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`ln_phi_shift_u`](#ln_phi_shift_u).

**Availability:** Rust only.

**Inputs:** Arrays of 3 values and 3 standard deviations; an optional correlation matrix; plain arguments as for `ln_phi_shift_u`.

**Result:** The result of `ln_phi_shift_u` and the gradient.

**It fails when:** As `ln_phi_shift_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

### wilson_k_u

**In plain words:** Gives the Wilson K value with its uncertainty, for measured inputs.

**More detail:** The function is smooth for `t` > 0 and `p` > 0.

**How it fits:** Same inputs as [`wilson_k`](#wilson_k), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** measured `tc`, `pc`, `omega`, `t`, `p`.

**Result:** The value of `wilson_k` with its standard deviation and an optional warning.

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

### wilson_k_propagate

**In plain words:** Gives the same as `wilson_k_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, pc, omega, t, p]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`wilson_k_u`](#wilson_k_u).

**Availability:** Rust only.

**Inputs:** Arrays of 5 values and 5 standard deviations; an optional correlation matrix; plain arguments as for `wilson_k_u`.

**Result:** The result of `wilson_k_u` and the gradient.

**It fails when:** As `wilson_k_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

### wilson_ln_k_u

**In plain words:** Gives the natural logarithm of the Wilson K value with its uncertainty, for measured inputs.

**More detail:** The function is smooth for `t` > 0 and `p` > 0.

**How it fits:** Same inputs as [`wilson_ln_k`](#wilson_ln_k), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** measured `tc`, `pc`, `omega`, `t`, `p`.

**Result:** The value of `wilson_ln_k` with its standard deviation and an optional warning.

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

### wilson_ln_k_propagate

**In plain words:** Gives the same as `wilson_ln_k_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, pc, omega, t, p]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`wilson_ln_k_u`](#wilson_ln_k_u).

**Availability:** Rust only.

**Inputs:** Arrays of 5 values and 5 standard deviations; an optional correlation matrix; plain arguments as for `wilson_ln_k_u`.

**Result:** The result of `wilson_ln_k_u` and the gradient.

**It fails when:** As `wilson_ln_k_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

### wilson_pressure_u

**In plain words:** Gives the Wilson pressure estimate at which K is 1 with its uncertainty, for measured inputs.

**More detail:** The function is smooth for `t` > 0.

**How it fits:** Same inputs as [`wilson_pressure`](#wilson_pressure), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** measured `tc`, `pc`, `omega`, `t`.

**Result:** The value of `wilson_pressure` with its standard deviation and an optional warning.

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

### wilson_pressure_propagate

**In plain words:** Gives the same as `wilson_pressure_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, pc, omega, t]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`wilson_pressure_u`](#wilson_pressure_u).

**Availability:** Rust only.

**Inputs:** Arrays of 4 values and 4 standard deviations; an optional correlation matrix; plain arguments as for `wilson_pressure_u`.

**Result:** The result of `wilson_pressure_u` and the gradient.

**It fails when:** As `wilson_pressure_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

The [bibliography](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/bibliography/README.md) names the source of each function.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
