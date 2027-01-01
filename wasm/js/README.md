# @ricemath/cubic-eos, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cubic-eos/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cubic-eos/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cubic-eos/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cubic-eos/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)

This library helps you calculate how gases and liquids behave.
It helps you find the pressure in a tank or the space that a gas or liquid needs.
It can also estimate how much of a mixture becomes gas when you cool it.
Engineers and scientists can use it in their own programs.
For example, an engineer can estimate how much liquid forms when a gas mixture cools in a tank.
You must supply the properties of each substance in the mixture.
The library has no table of substance properties.

This package runs the library in Node and in browsers. Every number comes from a packaged WebAssembly file (`.wasm`). WebAssembly is a compact program format that Node and browsers run at near native speed. The file is built from the Rust crate `ricemath-cubic-eos`. The JavaScript code computes nothing. The package also has TypeScript declarations.

## Install

```sh
npm install @ricemath/cubic-eos
```

- Use Node 22 or later. Browsers that support WebAssembly and ES modules also work.
- The package is an ES module only. It has no `require` entry.
- It runs on every platform that Node 22 or a browser supports. The calculations use only the `libm` maths library, so the bits are the same on every platform.
- Import line: `import { load, CubicEosError, STATUS } from "@ricemath/cubic-eos";`

The package is on npm at https://www.npmjs.com/package/@ricemath/cubic-eos (release 0.1.1, 2026-12-10).

## Quick start

The component values below are example inputs. The package holds no table of substance properties. Temperature is in K and pressure is in Pa. Nothing is converted.

### Node: get a result

```js
import { load } from "@ricemath/cubic-eos";

const m = await load();
const methane = { tc: 190.564, pc: 4.5992e6, omega: 0.01142 };
console.log(m.f64.pureA(2, methane, 250));
```

```text
0.22192806471008755
```

### Node: show an error

A failed call throws `CubicEosError`.

```js
import { CubicEosError, load } from "@ricemath/cubic-eos";

const m = await load();
const methane = { tc: 190.564, pc: 4.5992e6, omega: 0.01142 };
try {
  m.f64.pureA(2, methane, -1);
} catch (error) {
  if (!(error instanceof CubicEosError)) throw error;
  console.log(error.status, error.code, error.input, error.reason);
}
```

```text
769 invalid_input t must be finite and greater than 0
```

### Browser

Call `load()` with no argument. The loader reads `cubic-eos.wasm` from the folder of `cubic-eos.js`. It makes no network request of its own. A bundler can move the `.wasm` file. In that case, give the loader the bytes or a compiled module:

```js
import { load } from "@ricemath/cubic-eos";

const bytes = await (await fetch(wasmUrl)).arrayBuffer(); // wasmUrl is the URL that your bundler gives
const m = await load(bytes);
// or: const m = await load(await WebAssembly.compileStreaming(fetch(wasmUrl)));
```

`load` accepts an `ArrayBuffer`, an ArrayBuffer view (such as a Node Buffer) or a `WebAssembly.Module`.

## Functions

`load` gives an object with `version`, `exports`, `functionNames`, `f64` and `f32`. Both `f64` and `f32` have the same members. Each `f32` member rounds each input to single precision (f32), calculates in f32, and gives the f32 result as a JavaScript number. The member `call(name, args)` calls a function by name with the flat argument list of the module.

Types: a `Component` is `{ tc, pc, omega }`, with `tc` in K, `pc` in Pa and `omega` without unit. A `Mixture` is `{ family, comps, kij? }`. `family` is 0 (van der Waals), 1 (SRK), 2 (PR) or 3 (PR78). `kij` is an optional flat n by n array of binary interaction values (n is the number of components). `Values` is an array of numbers with one entry per component. A mixture has at most 64 components.

| Function | What it does |
|---|---|
| [`omegaA`](#omegaa) | Gives the fixed scale for attraction in your chosen model. |
| [`omegaB`](#omegab) | Gives the fixed scale for co-volume in your chosen model. |
| [`mFactor`](#mfactor) | Tells you how strongly the model changes attraction with temperature for this substance. |
| [`alpha`](#alpha) | Tells you how much to change attraction at a chosen temperature. |
| [`pureA`](#purea) | Finds how strongly one substance attracts itself at a temperature. |
| [`pureDaDt`](#puredadt) | Finds how fast attraction changes as you heat one substance. |
| [`pureB`](#pureb) | Finds the model space taken by particles of one substance. |
| [`mixtureParams`](#mixtureparams) | Combines the substances into one set of model values at your chosen temperature. |
| [`mixtureD2aDt2`](#mixtured2adt2) | Finds how the temperature rate of attraction itself changes. |
| [`zRoots`](#zroots) | Finds the possible volume states in the chosen model. |
| [`zPhase`](#zphase) | Finds the volume state for liquid, vapor or the lowest-energy root. |
| [`pressure`](#pressure) | Finds the pressure of a mixture when you know its temperature and the space per mole. |
| [`translatedVolume`](#translatedvolume) | Adjusts the model volume with shifts that you supply. |
| [`lnPhiShift`](#lnphishift) | Finds the change to a component fugacity coefficient caused by a volume shift. |
| [`lnPhi`](#lnphi) | Finds how each substance departs from ideal-gas behavior in one phase. |
| [`residualEnthalpy`](#residualenthalpy) | Finds the energy correction to an ideal-gas heat calculation. |
| [`residualEntropy`](#residualentropy) | Finds the entropy correction to an ideal-gas calculation. |
| [`residualGibbs`](#residualgibbs) | Finds the energy correction used to compare phase states. |
| [`rachfordRice`](#rachfordrice) | Finds the share of a feed that becomes vapor for K values you already know. |
| [`phaseCompositions`](#phasecompositions) | Finds what is in the liquid and vapor when their relative amounts are known. |
| [`wilsonK`](#wilsonk) | Estimates how much a substance favors vapor over liquid. |
| [`wilsonLnK`](#wilsonlnk) | Estimates the vapor-to-liquid ratio on a logarithmic scale. |
| [`wilsonPressure`](#wilsonpressure) | Estimates the pressure where a pure substance can change between liquid and vapor. |
| [`wilsonBubblePressure`](#wilsonbubblepressure) | Estimates the pressure where the first vapor forms from a liquid. |
| [`wilsonBubbleTemperature`](#wilsonbubbletemperature) | Estimates the temperature where the first vapor forms from a liquid. |
| [`wilsonDewPressure`](#wilsondewpressure) | Estimates the pressure where the first liquid forms from a vapor. |
| [`wilsonDewTemperature`](#wilsondewtemperature) | Estimates the temperature where the first liquid forms from a vapor. |
| [`wilsonVaporFraction`](#wilsonvaporfraction) | Estimates the vapor share from temperature, pressure and substance data. |
| [`wilsonFlash`](#wilsonflash) | Estimates the vapor share and the contents of both phases. |
| [`ptFlash`](#ptflash) | Finds how a feed divides into liquid and vapor at a set pressure and temperature. |
| [`tangentPlaneDistance`](#tangentplanedistance) | Tests whether a proposed composition has an energy advantage over the feed. |
| [`stabilityTest`](#stabilitytest) | Checks two trial splits for evidence that the feed can separate. |
| [`saturationPressure`](#saturationpressure) | Finds the pressure where a pure substance has liquid and vapor together. |
| [`saturationZ`](#saturationz) | Finds the liquid and vapor volume factors where a pure substance boils. |
| [`saturationTemperature`](#saturationtemperature) | Finds the boiling temperature of a pure substance at a pressure. |
| [`bubblePressure`](#bubblepressure) | Finds the pressure where the first vapor forms from a liquid mixture. |
| [`dewPressure`](#dewpressure) | Finds the pressure where the first liquid forms from a vapor mixture. |
| [`phFlash`](#phflash) | Finds temperature and the liquid and vapor amounts from pressure and molar enthalpy. |
| [`psFlash`](#psflash) | Finds temperature and the liquid and vapor amounts from pressure and molar entropy. |
| [`phaseEnvelope`](#phaseenvelope) | Follows a chosen number of points where a fixed liquid mixture begins to form vapor. |
| [`phaseEnvelopeWithOptions`](#phaseenvelopewithoptions) | Follows part of a bubble or dew curve, with a chosen direction, step size and number of points. |
| [`criticalPoint`](#criticalpoint) | Finds the temperature, pressure and molar volume where the two phases of a mixture become identical. |
| [`criticalPointFrom`](#criticalpointfrom) | Finds the critical point of a mixture from your temperature and volume estimate. |
| [`fullPhaseEnvelope`](#fullphaseenvelope) | Joins the bubble and dew curves at the critical point and refines their highest temperature and pressure. |

Not in this language: deltas, new, family, components, count, kij, reduced, log_term, ln_z_minus_b, from_f64, to_f64, abs, sqrt, cbrt, exp, ln, ln_1p, cos, acos, mul_add, is_finite, m_factor_batch, alpha_batch, ln_phi_shift_batch, force_scalar_kernel.

The examples below share this setup. The text block after each example is its real output.

```js setup
import { load } from "@ricemath/cubic-eos";

const m = await load();
const show = value => console.log(JSON.stringify(value));
const methane = { tc: 190.564, pc: 4.5992e6, omega: 0.01142 };
const butane = { tc: 425.125, pc: 3.796e6, omega: 0.201 };
const mix = { family: 2, comps: [methane, butane] }; // family 2 is Peng-Robinson
const z = [0.4, 0.6]; // mole fractions of methane and butane
```

### `omegaA`


- **In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.

- **Call:** `m.f64.omegaA(family: number): number`. The member `m.f32.omegaA` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `family` | `number` | no unit | any Family choice. |


- **Result:** `number`. The dimensionless attraction constant.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: It has no error return. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.omegaA(2));
```

```text
0.4572355289213822
```


- **Method:** Selects the family constant and rounds it to the chosen precision.

### `omegaB`


- **In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.

- **Call:** `m.f64.omegaB(family: number): number`. The member `m.f32.omegaB` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `family` | `number` | no unit | any Family choice. |


- **Result:** `number`. The dimensionless co-volume constant.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: It has no error return. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.omegaB(2));
```

```text
0.07779607390388846
```


- **Method:** Selects the family constant and rounds it to the chosen precision.

### `mFactor`


- **In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.

- **Call:** `m.f64.mFactor(family: number, omega: number): number`. The member `m.f32.mFactor` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `family` | `number` | no unit | any Family choice. |
| `omega` | `number` | 1 | finite acentric factor in [-1, 3]. |


- **Result:** `number`. The dimensionless factor m.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: Omega is nonfinite or outside [-1, 3]. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.mFactor(2, 0.01142));
```

```text
0.39221740720531195
```


- **Method:** Evaluates the family polynomial in f64 and rounds once; PR78 changes its rule above omega = 0.491.

### `alpha`


- **In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.

- **Call:** `m.f64.alpha(family: number, omega: number, tr: number): number`. The member `m.f32.alpha` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `family` | `number` | no unit | any Family choice. |
| `omega` | `number` | 1 | finite acentric factor in [-1, 3]. |
| `tr` | `number` | 1 | finite temperature ratio T/Tc > 0; its root factor must be positive. |


- **Result:** `number`. The dimensionless attraction multiplier.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: Omega or tr breaks a stated rule, or the root factor is not positive; overflow can give infinity without an Error. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.alpha(2, 0.01142, 0.8));
```

```text
1.084529567345901
```


- **Method:** Squares the temperature root factor.

### `pureA`


- **In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.

- **Call:** `m.f64.pureA(family: number, comp: Component, t: number): number`. The member `m.f32.pureA` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `family` | `number` | no unit | any Family choice. |
| `comp` | `Component` | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | `number` | K | finite temperature > 0. The root factor must be positive. |


- **Result:** `number`. Attraction a in Pa m⁶/mol².

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.pureA(2, methane, 250));
```

```text
0.22192806471008755
```


- **Method:** Scales the critical attraction parameter by alpha.

### `pureDaDt`


- **In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.

- **Call:** `m.f64.pureDaDt(family: number, comp: Component, t: number): number`. The member `m.f32.pureDaDt` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `family` | `number` | no unit | any Family choice. |
| `comp` | `Component` | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | `number` | K | finite temperature > 0. The root factor must be positive. |


- **Result:** `number`. The derivative da/dT in Pa m⁶/(mol² K).

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.pureDaDt(2, methane, 250));
```

```text
-0.0004229085107181259
```


- **Method:** Differentiates the attraction rule analytically.

### `pureB`


- **In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.

- **Call:** `m.f64.pureB(family: number, comp: Component): number`. The member `m.f32.pureB` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `family` | `number` | no unit | any Family choice. |
| `comp` | `Component` | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |


- **Result:** `number`. Co-volume b in m³/mol.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: A component field breaks a stated rule or the result is not finite. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.pureB(2, methane));
```

```text
0.00002680096489317975
```


- **Method:** Scales the critical molar volume by the family constant.

### `mixtureParams`


- **In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.

- **Call:** `m.f64.mixtureParams(mix: Mixture, x: Values, t: number): MixParams`. The member `m.f32.mixtureParams` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mix` | `Mixture` | no unit | a checked Mixture, made with new. |
| `x` | `Values` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `number` | K | finite temperature > 0. |


- **Result:** `MixParams`. MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K).

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.mixtureParams(mix, z, 250));
```

```text
{"a":1.0818242397405422,"b":0.000054184772748876255,"da_dt":-0.001955627773485927}
```


- **Method:** Uses the van der Waals one-fluid mixing rule with geometric-mean attraction and supplied interactions.

### `mixtureD2aDt2`


- **In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.

- **Call:** `m.f64.mixtureD2aDt2(mix: Mixture, x: Values, t: number): number`. The member `m.f32.mixtureD2aDt2` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mix` | `Mixture` | no unit | a checked Mixture, made with new. |
| `x` | `Values` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `number` | K | finite temperature > 0. |


- **Result:** `number`. The second derivative of a in Pa m⁶/(mol² K²).

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.mixtureD2aDt2(mix, z, 250));
```

```text
0.000005678862450172118
```


- **Method:** Differentiates the one-fluid attraction sum twice at fixed composition.

### `zRoots`


- **In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.

- **Call:** `m.f64.zRoots(family: number, a: number, b: number): Roots`. The member `m.f32.zRoots` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `family` | `number` | no unit | any Family choice. |
| `a` | `number` | 1 | finite reduced attraction A >= 0. |
| `b` | `number` | 1 | finite reduced co-volume B > 0. |


- **Result:** `Roots`. Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: A or B breaks a stated rule, no root is greater than B, or a required result is not finite. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.zRoots(2, 1.2, 0.05));
```

```text
{"count":1,"z":[0.05499485998619926,0,0]}
```


- **Method:** Solves the cubic, recovers the smaller roots by deflation, and refines the roots with Newton steps.

### `zPhase`


- **In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.

- **Call:** `m.f64.zPhase(family: number, a: number, b: number, phase: number): number`. The member `m.f32.zPhase` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `family` | `number` | no unit | any Family choice. |
| `a` | `number` | 1 | finite reduced attraction A >= 0. |
| `b` | `number` | 1 | finite reduced co-volume B > 0. |
| `phase` | `number` | no unit | Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie. |


- **Result:** `number`. One dimensionless compressibility factor Z > B.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: A or B breaks a stated rule, no root is greater than B, or a required result is not finite. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.zPhase(2, 1.2, 0.05, 1));
```

```text
0.05499485998619926
```


- **Method:** Selects from z_roots by size or residual Gibbs energy.

### `pressure`


- **In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.

- **Call:** `m.f64.pressure(mix: Mixture, x: Values, t: number, v: number): number`. The member `m.f32.pressure` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mix` | `Mixture` | no unit | a checked Mixture, made with new. |
| `x` | `Values` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `number` | K | finite temperature > 0. |
| `v` | `number` | m³/mol | finite volume > 0 and > the computed co-volume b. |


- **Result:** `number`. Pressure in Pa; the returned finite value can be negative.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.pressure(mix, z, 250, 1e-3));
```

```text
1219054.9052604353
```


- **Method:** Evaluates the chosen cubic pressure model without volume translation.

### `translatedVolume`


- **In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.

- **Call:** `m.f64.translatedVolume(x: Values, c: Values, v: number): number`. The member `m.f32.translatedVolume` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `x` | `Values` | 1 or mol | finite amounts >= 0, with a finite sum > 0. |
| `c` | `Values` | m³/mol | one finite shift per entry of x; either sign. |
| `v` | `number` | m³/mol | finite unshifted volume; either sign. |


- **Result:** `number`. The shifted molar volume in m³/mol; it can be zero or negative.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: The composition is invalid, c has the wrong length or a nonfinite value, v is nonfinite, or the result is nonfinite. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.translatedVolume(z, [1e-6, 2e-6], 1e-3));
```

```text
0.0009984
```


- **Method:** Subtracts the composition-weighted shift from v.

### `lnPhiShift`


- **In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.

- **Call:** `m.f64.lnPhiShift(c: number, t: number, p: number): number`. The member `m.f32.lnPhiShift` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `c` | `number` | m³/mol | finite component shift; either sign. |
| `t` | `number` | K | finite temperature > 0. |
| `p` | `number` | Pa | finite pressure > 0. |


- **Result:** `number`. An additive dimensionless correction to ln phi.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule or the result is not finite. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.lnPhiShift(1e-6, 250, 3e6));
```

```text
-0.0014432682605127125
```


- **Method:** Scales the negative component shift by pressure divided by the gas constant and temperature.

### `lnPhi`


- **In plain words:** Finds how each substance departs from ideal-gas behavior in one phase. Use it to compare the tendency of substances to move between liquid and vapor.

- **Call:** `m.f64.lnPhi(mix: Mixture, x: Values, t: number, p: number, z: number): Values`. The member `m.f32.lnPhi` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mix` | `Mixture` | no unit | a checked Mixture, made with new. |
| `x` | `Values` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `number` | K | finite temperature > 0. |
| `p` | `number` | Pa | finite pressure > 0. |
| `z` | `number` | 1 | finite compressibility factor > 0 and > B at this state. |


- **Result:** `Values`. Writes n dimensionless natural logarithms of fugacity coefficients.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.lnPhi(mix, z, 250, 3e6, 0.8));
```

```text
[-0.3656178163497821,-1.785024421760171]
```


- **Method:** Uses the derivative of residual Helmholtz energy with stable logarithms.

### `residualEnthalpy`


- **In plain words:** Finds the energy correction to an ideal-gas heat calculation. Add it to the ideal-gas enthalpy at the same temperature and pressure.

- **Call:** `m.f64.residualEnthalpy(mix: Mixture, x: Values, t: number, p: number, z: number): number`. The member `m.f32.residualEnthalpy` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mix` | `Mixture` | no unit | a checked Mixture, made with new. |
| `x` | `Values` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `number` | K | finite temperature > 0. |
| `p` | `number` | Pa | finite pressure > 0. |
| `z` | `number` | 1 | finite compressibility factor > 0 and > B at this state. |


- **Result:** `number`. Residual enthalpy in J/mol.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.residualEnthalpy(mix, z, 250, 3e6, 0.8));
```

```text
-3010.8927992070435
```


- **Method:** Combines the cubic residual-property terms with stable logarithms.

### `residualEntropy`


- **In plain words:** Finds the entropy correction to an ideal-gas calculation. Add it to ideal-gas entropy at the same temperature and pressure.

- **Call:** `m.f64.residualEntropy(mix: Mixture, x: Values, t: number, p: number, z: number): number`. The member `m.f32.residualEntropy` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mix` | `Mixture` | no unit | a checked Mixture, made with new. |
| `x` | `Values` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `number` | K | finite temperature > 0. |
| `p` | `number` | Pa | finite pressure > 0. |
| `z` | `number` | 1 | finite compressibility factor > 0 and > B at this state. |


- **Result:** `number`. Residual entropy in J/(mol K).

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.residualEntropy(mix, z, 250, 3e6, 0.8));
```

```text
-5.941708678337869
```


- **Method:** Combines the cubic residual-property terms with stable logarithms.

### `residualGibbs`


- **In plain words:** Finds the energy correction used to compare phase states. Use it with the ideal-gas Gibbs energy at the same temperature and pressure.

- **Call:** `m.f64.residualGibbs(mix: Mixture, x: Values, t: number, p: number, z: number): number`. The member `m.f32.residualGibbs` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mix` | `Mixture` | no unit | a checked Mixture, made with new. |
| `x` | `Values` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `number` | K | finite temperature > 0. |
| `p` | `number` | Pa | finite pressure > 0. |
| `z` | `number` | 1 | finite compressibility factor > 0 and > B at this state. |


- **Result:** `number`. Residual Gibbs energy in J/mol.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.residualGibbs(mix, z, 250, 3e6, 0.8));
```

```text
-1525.4656296225767
```


- **Method:** Combines the cubic residual-property terms with stable logarithms.

### `rachfordRice`


- **In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.

- **Call:** `m.f64.rachfordRice(z: Values, k: Values): number`. The member `m.f32.rachfordRice` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `z` | `Values` | 1 or mol | feed composition with one or more finite entries >= 0 and a finite sum > 0. |
| `k` | `Values` | 1 | exactly one finite K value > 0 per feed entry. |


- **Result:** `number`. A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.rachfordRice(z, [3, 0.1]));
```

```text
0.1444444444444445
```


- **Method:** Solves the Rachford-Rice balance with guarded Newton steps and bisection.

### `phaseCompositions`


- **In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.

- **Call:** `m.f64.phaseCompositions(z: Values, k: Values, v: number): PhaseCompositions`. The member `m.f32.phaseCompositions` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `z` | `Values` | 1 or mol | feed composition with one or more finite entries >= 0 and a finite sum > 0. |
| `k` | `Values` | 1 | exactly one finite K value > 0 per feed entry. |
| `v` | `number` | 1 | finite vapor fraction; for each positive feed entry, 1 + v * (k - 1) must be > 0. |


- **Result:** `PhaseCompositions`. Writes liquid x and vapor y; with a balance root, each phase sums to one.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule or an output value is not finite. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.phaseCompositions(z, [3, 0.1], 0.3));
```

```text
{"x":[0.25,0.821917808219178],"y":[0.75,0.0821917808219178]}
```


- **Method:** Uses the component amount balance and multiplies liquid fractions by K.

### `wilsonK`


- **In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.

- **Call:** `m.f64.wilsonK(comp: Component, t: number, p: number): number`. The member `m.f32.wilsonK` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `comp` | `Component` | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | `number` | K | finite temperature > 0. |
| `p` | `number` | Pa | finite pressure > 0. |


- **Result:** `number`. A dimensionless K estimate.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.wilsonK(methane, 250, 3e6));
```

```text
5.580377852854099
```


- **Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `wilsonLnK`


- **In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.

- **Call:** `m.f64.wilsonLnK(comp: Component, t: number, p: number): number`. The member `m.f32.wilsonLnK` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `comp` | `Component` | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | `number` | K | finite temperature > 0. |
| `p` | `number` | Pa | finite pressure > 0. |


- **Result:** `number`. The dimensionless natural logarithm of the K estimate.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: A component or state input breaks a stated rule or the result is not finite. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.wilsonLnK(methane, 250, 3e6));
```

```text
1.7192564896658749
```


- **Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `wilsonPressure`


- **In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.

- **Call:** `m.f64.wilsonPressure(comp: Component, t: number): number`. The member `m.f32.wilsonPressure` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `comp` | `Component` | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | `number` | K | finite temperature > 0. |


- **Result:** `number`. An estimated vapor pressure in Pa.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.wilsonPressure(methane, 150));
```

```text
1057900.842083184
```


- **Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `wilsonBubblePressure`


- **In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

- **Call:** `m.f64.wilsonBubblePressure(comps: readonly Component[], x: Values, t: number): number`. The member `m.f32.wilsonBubblePressure` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `comps` | `readonly Component[]` | components | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. |
| `x` | `Values` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `number` | K | finite temperature > 0. |


- **Result:** `number`. The estimated bubble pressure in Pa.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, no finite result exists. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.wilsonBubblePressure(mix.comps, z, 250));
```

```text
6721246.636501828
```


- **Method:** Combines pure Wilson pressures with composition weights.

### `wilsonBubbleTemperature`


- **In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

- **Call:** `m.f64.wilsonBubbleTemperature(comps: readonly Component[], x: Values, p: number): number`. The member `m.f32.wilsonBubbleTemperature` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `comps` | `readonly Component[]` | components | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. |
| `x` | `Values` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `p` | `number` | Pa | finite pressure > 0. |


- **Result:** `number`. The estimated bubble temperature in K.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.wilsonBubbleTemperature(mix.comps, z, 3e6));
```

```text
209.36633923779638
```


- **Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### `wilsonDewPressure`


- **In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

- **Call:** `m.f64.wilsonDewPressure(comps: readonly Component[], y: Values, t: number): number`. The member `m.f32.wilsonDewPressure` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `comps` | `readonly Component[]` | components | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. |
| `y` | `Values` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `number` | K | finite temperature > 0. |


- **Result:** `number`. The estimated dew pressure in Pa.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, no finite result exists. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.wilsonDewPressure(mix.comps, z, 250));
```

```text
68756.89488586452
```


- **Method:** Combines pure Wilson pressures with composition weights.

### `wilsonDewTemperature`


- **In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

- **Call:** `m.f64.wilsonDewTemperature(comps: readonly Component[], y: Values, p: number): number`. The member `m.f32.wilsonDewTemperature` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `comps` | `readonly Component[]` | components | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. |
| `y` | `Values` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `p` | `number` | Pa | finite pressure > 0. |


- **Result:** `number`. The estimated dew temperature in K.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.wilsonDewTemperature(mix.comps, z, 3e6));
```

```text
381.9794031066895
```


- **Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### `wilsonVaporFraction`


- **In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.

- **Call:** `m.f64.wilsonVaporFraction(comps: readonly Component[], z: Values, t: number, p: number): number`. The member `m.f32.wilsonVaporFraction` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `comps` | `readonly Component[]` | components | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. |
| `z` | `Values` | 1 or mol | feed composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `number` | K | finite temperature > 0. |
| `p` | `number` | Pa | finite pressure > 0. |


- **Result:** `number`. A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1].

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.wilsonVaporFraction(mix.comps, z, 250, 3e6));
```

```text
0.27459299235348733
```


- **Method:** Computes Wilson K values, then solves the Rachford-Rice balance.

### `wilsonFlash`


- **In plain words:** Estimates the vapor share and the contents of both phases. Use it for a quick separation estimate without an EOS equilibrium solve.

- **Call:** `m.f64.wilsonFlash(comps: readonly Component[], z: Values, t: number, p: number): WilsonFlash`. The member `m.f32.wilsonFlash` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `comps` | `readonly Component[]` | components | a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. |
| `z` | `Values` | 1 or mol | feed composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `number` | K | finite temperature > 0. |
| `p` | `number` | Pa | finite pressure > 0. |


- **Result:** `WilsonFlash`. A dimensionless vapor fraction; writes K and liquid x and vapor y. The fraction can be outside [0, 1].

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.wilsonFlash(mix.comps, z, 250, 3e6));
```

```text
{"v":0.27459299235348733,"x":[0.17716834538468437,0.8228316546153156],"y":[0.9886663108114984,0.011333689188501762]}
```


- **Method:** Computes Wilson K values, then solves the Rachford-Rice balance and phase compositions.

### `ptFlash`


- **In plain words:** Finds how a feed divides into liquid and vapor at a set pressure and temperature. Use it to estimate a separator outlet.

- **Call:** `m.f64.ptFlash(mix: Mixture, z: Values, t: number, p: number): Flash`. The member `m.f32.ptFlash` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mix` | `Mixture` | no unit | a checked Mixture, made with new. |
| `z` | `Values` | 1 or mol | feed composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `number` | K | finite temperature > 0. |
| `p` | `number` | Pa | finite pressure > 0. |


- **Result:** `Flash`. Flash with phase, vapor fraction v, liquid and vapor Z, and iteration count; writes x and y. Liquid and Vapor give both compositions as the normalized feed; Single marks a trivial solution and has a NaN vapor fraction.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, a property is unavailable or nonfinite, or an iteration fails; flash limit is 500 steps. It does not run stability_test and can converge slowly near a critical point. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.ptFlash(mix, z, 250, 3e6));
```

```text
{"phase":2,"v":0.21601594946701871,"z_liquid":0.11362123704068768,"z_vapor":0.8703438593783941,"iterations":14,"x":[0.24115609364148852,0.7588439063585115],"y":[0.9764902518387459,0.023509748161253986]}
```


- **Method:** Starts with Wilson log K values and updates them by successive substitution of phase fugacity coefficients.

### `tangentPlaneDistance`


- **In plain words:** Tests whether a proposed composition has an energy advantage over the feed. Use a negative result as evidence that the feed can separate.

- **Call:** `m.f64.tangentPlaneDistance(mix: Mixture, z: Values, w: Values, t: number, p: number): number`. The member `m.f32.tangentPlaneDistance` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mix` | `Mixture` | no unit | a checked Mixture, made with new. |
| `z` | `Values` | 1 or mol | feed composition with n finite entries >= 0 and a finite sum > 0. |
| `w` | `Values` | 1 or mol | trial composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `number` | K | finite temperature > 0. |
| `p` | `number` | Pa | finite pressure > 0. |


- **Result:** `number`. A dimensionless tangent-plane distance. Zero trial fractions contribute zero.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, a positive trial entry has zero feed amount, a model calculation fails, or the result is nonfinite. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.tangentPlaneDistance(mix, z, [0.5, 0.5], 250, 3e6));
```

```text
0.01400097382461618
```


- **Method:** Compares the feed and trial using stable-root log fugacity coefficients.

### `stabilityTest`


- **In plain words:** Checks two trial splits for evidence that the feed can separate. Use it before accepting a single-phase state.

- **Call:** `m.f64.stabilityTest(mix: Mixture, z: Values, t: number, p: number): Stability`. The member `m.f32.stabilityTest` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mix` | `Mixture` | no unit | a checked Mixture, made with new. |
| `z` | `Values` | 1 or mol | feed composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `number` | K | finite temperature > 0. |
| `p` | `number` | Pa | finite pressure > 0. |


- **Result:** `Stability`. The smaller dimensionless trial energy and its normalized composition in out; a negative value indicates instability. Zero can indicate a trivial trial, so this is a two-trial test, not a global proof.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, a model calculation fails, a trial amount underflows, a result is nonfinite, or a trial exceeds 500 steps. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.stabilityTest(mix, z, 250, 3e6));
```

```text
{"tm":-0.4970836022924313,"w":[0.9872453747322079,0.012754625267792075]}
```


- **Method:** Refines vapor-like and liquid-like Wilson trials by successive substitution.

### `saturationPressure`


- **In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.

- **Call:** `m.f64.saturationPressure(family: number, comp: Component, t: number): number`. The member `m.f32.saturationPressure` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `family` | `number` | no unit | any Family choice. |
| `comp` | `Component` | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | `number` | K | finite temperature > 0 and < tc. |


- **Result:** `number`. Saturation pressure in Pa.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.saturationPressure(2, methane, 150));
```

```text
1046929.9909660994
```


- **Method:** Balances liquid and vapor fugacity with guarded Newton steps in log pressure.

### `saturationZ`


- **In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.

- **Call:** `m.f64.saturationZ(family: number, comp: Component, t: number): Values`. The member `m.f32.saturationZ` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `family` | `number` | no unit | any Family choice. |
| `comp` | `Component` | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `t` | `number` | K | finite temperature > 0 and < tc. |


- **Result:** `Values`. Two dimensionless Z values in liquid, vapor order.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.saturationZ(2, methane, 150));
```

```text
[0.034652611976999335,0.8152987030599984]
```


- **Method:** Solves saturation pressure, then selects the smallest and largest roots.

### `saturationTemperature`


- **In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.

- **Call:** `m.f64.saturationTemperature(family: number, comp: Component, p: number): number`. The member `m.f32.saturationTemperature` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `family` | `number` | no unit | any Family choice. |
| `comp` | `Component` | component | tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. |
| `p` | `number` | Pa | finite pressure > 0 and < pc. |


- **Result:** `number`. Saturation temperature in K.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.saturationTemperature(2, methane, 2e6));
```

```text
165.65811966447703
```


- **Method:** Solves the saturation pressure relation with guarded Newton steps in temperature.

### `bubblePressure`


- **In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.

- **Call:** `m.f64.bubblePressure(mix: Mixture, x: Values, t: number): BubblePressure`. The member `m.f32.bubblePressure` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mix` | `Mixture` | no unit | a checked Mixture, made with new. |
| `x` | `Values` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `number` | K | finite temperature > 0. |


- **Result:** `BubblePressure`. Pressure in Pa and the normalized new-phase composition in y.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.bubblePressure(mix, [0.05, 0.95], 300));
```

```text
{"p":1104434.187362977,"y":[0.734062319399337,0.2659376806006629]}
```


- **Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### `dewPressure`


- **In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.

- **Call:** `m.f64.dewPressure(mix: Mixture, y: Values, t: number): DewPressure`. The member `m.f32.dewPressure` has the same form and rounds each input to f32 first.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `mix` | `Mixture` | no unit | a checked Mixture, made with new. |
| `y` | `Values` | 1 or mol | composition with n finite entries >= 0 and a finite sum > 0. |
| `t` | `number` | K | finite temperature > 0. |


- **Result:** `DewPressure`. Pressure in Pa and the normalized new-phase composition in x.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc. Read `error.input` and `error.reason`, then correct that input or change the state.

- **Example:**

```js
show(m.f64.dewPressure(mix, [0.05, 0.95], 300));
```

```text
{"p":271047.4120344608,"x":[0.0008685026866532841,0.9991314973133467]}
```


- **Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### `ptFlashStable`

- **In plain words:** Finds liquid and vapor compositions at a set temperature and pressure after checking the feed for instability.

- **Call:** `m.f64.ptFlashStable(mix: Mixture, z: Values, t: number, p: number): Flash`. The member `m.f32.ptFlashStable` has the same form and rounds each input to f32 first.

- **Inputs:** A valid mixture; the feed amounts `z` (finite, not negative, with a sum above 0); `t` (K) and `p` (Pa), both finite and above 0.

- **Result:** The vapor fraction, the roots and the iteration count, the phase code, and the liquid and vapor compositions. A feed that the stability check finds stable gives a single phase, a vapor fraction that is not a number, and the feed as both compositions.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input is not valid, a property is not available, or the stability check or the split does not converge within 500 steps.

### `phFlash`

- **In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar enthalpy.

- **Call:** `m.f64.phFlash(mix: Mixture, z: Values, cp: Values, ref: Values, p: number, target: number, tMin: number, tMax: number): EnergyFlash`. The member `m.f32.phFlash` has the same form and rounds each input to f32 first.

- **Inputs:** A valid mixture; the feed amounts `z`; `cp`, the heat-capacity coefficients of all substances in one list (the same count for each substance); `ref`, four values for each substance (reference temperature in K, reference pressure in Pa, reference enthalpy in J/mol and reference entropy in J/(mol K)); `p` (Pa); `target`, the molar enthalpy in J/mol; and `tMin` and `tMax` (K), the search limits, finite and above 0, with `tMin` below `tMax`.

- **Result:** The temperature `t` in K, the phase code, the vapor space `v`, the compressibility factors `z_liquid` and `z_vapor`, the iteration count, and the compositions `x` and `y`.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input is not valid, the target has no solution between the limits, or the iteration does not converge.

### `psFlash`

- **In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar entropy.

- **Call:** `m.f64.psFlash(mix: Mixture, z: Values, cp: Values, ref: Values, p: number, target: number, tMin: number, tMax: number): EnergyFlash`. The member `m.f32.psFlash` has the same form and rounds each input to f32 first.

- **Inputs:** The same as `phFlash`, but `target` is the molar entropy in J/(mol K).

- **Result:** The temperature `t` in K, the phase code, the vapor space `v`, the compressibility factors `z_liquid` and `z_vapor`, the iteration count, and the compositions `x` and `y`.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input is not valid, the target has no solution between the limits, or the iteration does not converge.

### `phaseEnvelope`

- **In plain words:** Follows a chosen number of points where a fixed liquid mixture begins to form vapor.

- **Call:** `m.f64.phaseEnvelope(mix: Mixture, z: Values, t: number, points: number): Envelope`. The member `m.f32.phaseEnvelope` has the same form and rounds each input to f32 first.

- **Inputs:** A valid mixture; the feed amounts `z`; the seed temperature `t` (K), finite and above 0; and `points`, the number of points (1 to 1024, with at most 8192 composition values in all).

- **Result:** The count `written`, the point numbers `max_temperature` and `max_pressure`, the list `points` (temperature, pressure, `z_liquid` and `z_vapor` for each point) and the list `incipient` (the composition of the new phase, n values for each point).

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input is not valid, the target has no solution between the limits, or the iteration does not converge.

### `phaseEnvelopeWithOptions`

- **In plain words:** Follows part of a bubble or dew curve, with a chosen direction, step size and number of points.

- **Call:** `m.f64.phaseEnvelopeWithOptions(mix: Mixture, z: Values, t: number, branch: number, step: number, points: number): Envelope`. The member `m.f32.phaseEnvelopeWithOptions` has the same form and rounds each input to f32 first.

- **Inputs:** The same as `phaseEnvelope`, plus `branch` (0 for bubble, 1 for dew) and `step`, the finite step of the continuation, not zero, with an absolute value of 1 or less.

- **Result:** The same as `phaseEnvelope`.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input is not valid, the target has no solution between the limits, or the iteration does not converge.

### `criticalPoint`

- **In plain words:** Finds the temperature, pressure and molar volume where the two phases of a mixture become identical.

- **Call:** `m.f64.criticalPoint(mix: Mixture, z: Values): CriticalPoint`. The member `m.f32.criticalPoint` has the same form and rounds each input to f32 first.

- **Inputs:** A valid mixture and the feed amounts `z`, finite and positive.

- **Result:** The critical temperature `t` in K, the pressure `p` in Pa and the volume `v` in m³/mol.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input is not valid, the target has no solution between the limits, or the iteration does not converge.

### `criticalPointFrom`

- **In plain words:** Finds the critical point of a mixture from your temperature and volume estimate.

- **Call:** `m.f64.criticalPointFrom(mix: Mixture, z: Values, guessT: number, guessV: number): CriticalPoint`. The member `m.f32.criticalPointFrom` has the same form and rounds each input to f32 first.

- **Inputs:** The same as `criticalPoint`, plus an estimate of the temperature `guessT` (K) and the molar volume `guessV` (m³/mol), finite and above 0.

- **Result:** The critical temperature `t` in K, the pressure `p` in Pa and the volume `v` in m³/mol.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input is not valid, the target has no solution between the limits, or the iteration does not converge.

### `fullPhaseEnvelope`

- **In plain words:** Joins the bubble and dew curves at the critical point and refines their highest temperature and pressure.

- **Call:** `m.f64.fullPhaseEnvelope(mix: Mixture, z: Values, t: number, step: number, points: number): FullEnvelope`. The member `m.f32.fullPhaseEnvelope` has the same form and rounds each input to f32 first.

- **Inputs:** A valid mixture; the feed amounts `z`; a seed temperature `t` (K) below the critical point; `step`, finite, above 0 and 1 or less; and `points` for each branch (the call needs 2 × `points` + 1 points of room, at most 1024).

- **Result:** The count `written`, the number `critical_index`, the lists `critical` (t, p, v), `max_temperature` and `max_pressure` (t, p, `z_liquid`, `z_vapor`), and the lists `points` and `incipient` as for `phaseEnvelope`.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input is not valid, the target has no solution between the limits, or the iteration does not converge.

### `alphaDerivs`

- **In plain words:** Calculates how the attraction multiplier changes with temperature for a chosen alpha form.

- **Call:** `m.f64.alphaDerivs(form: Values, tc: number, t: number): AlphaDerivs`. The member `m.f32.alphaDerivs` has the same form and rounds each input to f32 first.

- **Inputs:** `form` is an array of 4 numbers `[code, f1, f2, f3]`: `code` is 0 for Redlich-Kwong 1949, 1 for Twu or 2 for Mathias-Copeman, and `f1`, `f2` and `f3` are the finite dimensionless parameters of that form; `tc` (K) and `t` (K) are finite and above 0.

- **Result:** Three values: alpha without unit, its first derivative in 1/K and its second derivative in 1/K².

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: The temperature or a parameter is not valid, the Mathias-Copeman root factor is not positive, or a result is not finite.

### `pureADerivs`

- **In plain words:** Calculates attraction and its temperature changes for one substance using a chosen alpha form.

- **Call:** `m.f64.pureADerivs(family: number, form: Values, comp: Component, t: number): AlphaDerivs`. The member `m.f32.pureADerivs` has the same form and rounds each input to f32 first.

- **Inputs:** `family` (no unit) and `form` as for `alphaDerivs`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), and `t` (K), finite and above 0.

- **Result:** Three values: the attraction a in Pa m⁶/mol², its first derivative in Pa m⁶/(mol² K) and its second derivative in Pa m⁶/(mol² K²).

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: The component, the temperature or a form parameter is not valid, the root factor is not positive, or a result is not finite.

### `pressureAlpha`

- **In plain words:** Calculates the pressure of one substance using a chosen alpha form.

- **Call:** `m.f64.pressureAlpha(family: number, form: Values, comp: Component, t: number, v: number): number`. The member `m.f32.pressureAlpha` has the same form and rounds each input to f32 first.

- **Inputs:** `family`, `form`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K, finite and above 0) and the molar volume `v` (m³/mol, finite and larger than the co-volume b).

- **Result:** The pressure in Pa. A finite negative model pressure can be returned.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: The component, the temperature, a form parameter or the volume is not valid, or a result is not finite.

### `zAlpha`

- **In plain words:** Finds the volume ratio of one substance to an ideal gas using a chosen alpha form.

- **Call:** `m.f64.zAlpha(family: number, form: Values, comp: Component, t: number, p: number, phase: number): number`. The member `m.f32.zAlpha` has the same form and rounds each input to f32 first.

- **Inputs:** `family`, `form`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K) and `p` (Pa), both finite and above 0, and `phase` (liquid, vapor or stable).

- **Result:** The compressibility factor Z of the chosen phase, without unit.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input or the root factor is not valid, a result is not finite, or no physical root exists.

### `lnPhiAlpha`

- **In plain words:** Calculates a correction for the tendency of one substance to leave a phase using a chosen alpha form.

- **Call:** `m.f64.lnPhiAlpha(family: number, form: Values, comp: Component, t: number, p: number, phase: number): {readonly ln_phi: number`. The member `m.f32.lnPhiAlpha` has the same form and rounds each input to f32 first.

- **Inputs:** The same `family`, `form`, component, `t` (K), `p` (Pa) and `phase` as `z_alpha`.

- **Result:** The natural logarithm of the fugacity coefficient and the compressibility factor Z, both without unit.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input is not valid, a result is not finite, or no physical root exists.

### `mixturePressureAlpha`

- **In plain words:** Calculates mixture pressure with a chosen alpha form for each substance.

- **Call:** `m.f64.mixturePressureAlpha(mix: Mixture, forms: Values, x: Values, t: number, v: number): number`. The member `m.f32.mixturePressureAlpha` has the same form and rounds each input to f32 first.

- **Inputs:** A valid mixture; `forms`, which holds 4 numbers for each component (form, f1, f2, f3); the amounts `x` (one for each component, finite, not negative, with a sum above 0); `t` (K, finite and above 0); and the molar volume `v` (m³/mol, finite and larger than the b of the mixture).

- **Result:** The pressure of the mixture in Pa. A finite negative model pressure can be returned.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An amount, the temperature, a form parameter or the volume is not valid, a table is too short, or a result is not finite.

### `mixtureZAlpha`

- **In plain words:** Finds the volume ratio of a mixture to an ideal gas with a chosen alpha form for each substance.

- **Call:** `m.f64.mixtureZAlpha(mix: Mixture, forms: Values, x: Values, t: number, p: number, phase: number): number`. The member `m.f32.mixtureZAlpha` has the same form and rounds each input to f32 first.

- **Inputs:** A valid mixture; `forms` and `x` as for `mixturePressureAlpha`; `t` (K) and `p` (Pa), both finite and above 0; and `phase` (liquid, vapor or stable).

- **Result:** The compressibility factor Z of the mixture for the chosen phase, without unit.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input or a table length is not valid, a result is not finite, or no physical root exists.

### `mixtureLnPhiAlpha`

- **In plain words:** Calculates phase corrections for every substance in a mixture using chosen alpha forms.

- **Call:** `m.f64.mixtureLnPhiAlpha(mix: Mixture, forms: Values, x: Values, t: number, p: number, phase: number): {readonly ln_phi: Values`. The member `m.f32.mixtureLnPhiAlpha` has the same form and rounds each input to f32 first.

- **Inputs:** The mixture, `forms`, `x`, `t`, `p` and `phase` of `mixtureZAlpha`.

- **Result:** The natural logarithm of the fugacity coefficient of each component, without unit, and the compressibility factor Z of the mixture.

- **Errors:** The call throws `CubicEosError`, with `code` `invalid_input`, `no_value` or `no_convergence`. Cause: An input or a table length is not valid, a result is not finite, or no physical root exists.

## Numbers with an uncertainty

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use this and what the standard deviation means.

This section is optional. The plain calls above do not change. A plain call gives the same result bits, the same errors and the same types as before.

Use the same function names to give an input a standard deviation. Write the input as a `{ value, stdDev }` record. You can mix records and plain numbers in one call. A plain number is exact (standard deviation 0). A record is checked only when an argument is not a number.

### Plain and measured calls side by side

```js
import { load } from "@ricemath/cubic-eos";

const m = await load();
const methane = { tc: 190.564, pc: 4.5992e6, omega: 0.01142 };

// Plain call: a number
console.log(m.f64.pureA(2, methane, 250));

// Measured call: same name and argument order; tc and t are records, pc and omega stay exact
const r = m.f64.pureA(2, { tc: { value: 190.564, stdDev: 0.5 }, pc: 4.5992e6, omega: 0.01142 },
  { value: 250, stdDev: 2 });
console.log(r.value, r.stdDev);
console.log(r.gradient);
```

```text
0.22192806471008755
0.22192806471008755 0.0016717491796528804
[
  0.0028839825838023266,
  -4.825362339321785e-8,
  -0.10511448611868106,
  -0.0004229085107181258
]
```

The nominal `value` has the same bits as the plain result. The result also has `stdDev` and `gradient`. The gradient has one entry for each measured input, in plain argument order (for a component: `tc`, `pc`, `omega`, then the other inputs). A function with several outputs gives one such record for each output (`value`, `d1`, `d2` for `alphaDerivs`; a `z` list for `zRoots` and `saturationZ`). An output that is not available is `null`, and `unavailable` holds its reason. A result also has `warnings`.

### Independence

The library treats the inputs as independent. The variance is the sum of the squares of the gradient entries times the deviations. An exact input adds zero. A temperature deviation is a difference in the unit of the input. The library does not accept a RiceMath `Uncertain` object, because the conversion would lose the correlations. Use records.

### Correlated inputs

If two inputs are correlated, use the gradient of the result. With correlation `rho` between `tc` and `t`:

```js
const [gTc, , , gT] = r.gradient;
const rho = 0.5;
const variance = (gTc * 0.5) ** 2 + (gT * 2) ** 2 + 2 * rho * gTc * 0.5 * gT * 2;
console.log(Math.sqrt(variance));
```

```text
0.001255023720977904
```

### Limits, corners and jumps

- A negative, infinite or NaN `stdDev` throws `CubicEosError` with the input `std_dev`.
- A nominal value out of range throws `CubicEosError`, as in a plain call.
- If the interval of two standard deviations leaves the range of a valid input, the call gives the full result. `warnings` names the input in a `near_limit` entry, and `console.warn` prints the same text.
- Near a formula switch with a small step, the call compares the nearby side combinations. The result has a `near_limit` warning and a larger `stdDev`.
- Near a formula switch with a large step (a jump), the affected output is `null` and `unavailable` gives the reason. If no output is available, the call throws `CubicEosError` with the code `unavailable`.

## Errors

A failed call throws `CubicEosError`. It has these fields:

- `status`: the numeric status of the module. It is the kind plus 256 times (the argument position plus 1). For example, `pureA` with `t = -1` gives 769.
- `code`: the status name of the module.
- `input`: the name of the input that failed.
- `reason`: the plain reason.

`STATUS` is a frozen object with these kinds:

| Name | Value | Cause and what to correct |
|---|---|---|
| `OK` | 0 | The call worked. |
| `INVALID_INPUT` | 1 | An input is outside its limits. Correct the input named in `error.input`. |
| `NO_VALUE` | 2 | The result does not exist for these inputs. Change the state. |
| `NO_CONVERGENCE` | 3 | The solver did not converge. Try a state away from the critical point. |
| `NULL_POINTER` | 4 | A pointer was null inside the module. This is a fault of the module. |
| `PANIC` | 5 | The module stopped on an internal fault. |
| `UNKNOWN_ERROR` | 6 | An unknown status. |
| `BAD_CALL` | 100 | An unknown function name or a wrong argument shape in `call`. |

## Number types

Plain methods accept JavaScript numbers. The suffix `F32` rounds each real input with
`Math.fround`, calculates with the native single precision kernel, and returns single
precision values as JavaScript numbers. Enum codes and lengths stay whole numbers.
The existing `m.f32` methods remain available.

The suffix `Ratio` accepts a `bigint` or `{ num, den }` with bigint parts for each real
input. You can mix the two forms, including inside component records and lists.
The suffix `I64` accepts bigint inputs only. Each input part must fit in a signed
64-bit integer. A zero denominator throws. A reduced integer that would lose bits
when converted to a number throws, including `2^53 + 1`. Other fractions are rounded
for the calculation. Results are numbers unless the registry marks the formula exact;
then the result is a reduced `{ num, den }` with a positive denominator. Exact results
use bigint arithmetic and can exceed 64 bits. These forms reject zero temperature in
the exact volume-shift formula. Units remain SI.

```js
console.log(m.f64.alphaF32(2, 0.2, 1));
console.log(m.f64.alphaI64(2, 0n, 1n));
console.log(m.f64.alphaRatio(2, { num: 1n, den: 5n }, 1n));
console.log(m.f64.lnPhiShiftRatio({ num: 3n, den: 100000n }, 300n, 100000n));
```

```text
1
1
1
{ num: -250000000000n, den: 207861565453831n }
```

A dash in the number-form registry means that form is unavailable. The following
exceptions apply to the existing binding. Lists and structures use the present
WebAssembly boundary buffers; the core library allocates no new storage for these forms.

<!-- number form exceptions -->
<!-- @generated by tools/gen_wasm_number_forms.py. Do not edit. -->
- `omegaARatio` / `omegaAI64`: ratio: no real parameter; uncertain: family selects a fixed model constant
- `omegaBRatio` / `omegaBI64`: ratio: no real parameter; uncertain: family selects a fixed model constant
- `pureBRatio` / `pureBI64`: ratio: no scalar real parameter; component data keep their native type
- `mixtureParamsRatio` / `mixtureParamsI64`: uncertain: list input, use Monte Carlo of the caller; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `mixtureD2aDt2Ratio` / `mixtureD2aDt2I64`: ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `phaseCompositionsRatio` / `phaseCompositionsI64`: uncertain: list input, use Monte Carlo of the caller; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `residualEnthalpyRatio` / `residualEnthalpyI64`: ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `residualEntropyRatio` / `residualEntropyI64`: ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `residualGibbsRatio` / `residualGibbsI64`: ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `zPhaseRatio` / `zPhaseI64`: ratio: generated signature uses Phase without importing it
- `pressureRatio` / `pressureI64`: ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `wilsonVaporFractionRatio` / `wilsonVaporFractionI64`: uncertain: list input, use Monte Carlo of the caller; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `wilsonFlashRatio` / `wilsonFlashI64`: uncertain: list input, use Monte Carlo of the caller; the result has a phase class; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `lnPhiRatio` / `lnPhiI64`: uncertain: list input, use Monte Carlo of the caller; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `tangentPlaneDistanceRatio` / `tangentPlaneDistanceI64`: uncertain: list input, use Monte Carlo of the caller; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `stabilityTestRatio` / `stabilityTestI64`: uncertain: list input, use Monte Carlo of the caller; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `saturationPressureRatio` / `saturationPressureI64`: ratio: generated module imports Component and Family from unavailable parent names
- `saturationZRatio` / `saturationZI64`: ratio: generated module imports Component and Family from unavailable parent names
- `saturationTemperatureRatio` / `saturationTemperatureI64`: ratio: generated module imports Component and Family from unavailable parent names
- `bubblePressureRatio` / `bubblePressureI64`: ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `dewPressureRatio` / `dewPressureI64`: ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `ptFlashRatio` / `ptFlashI64`: uncertain: list input, use Monte Carlo of the caller; the result has a phase class; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `mixturePressureAlphaRatio` / `mixturePressureAlphaI64`: uncertain: list input, use Monte Carlo of the caller; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `mixtureZAlphaRatio` / `mixtureZAlphaI64`: uncertain: list input, use Monte Carlo of the caller; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `mixtureLnPhiAlphaRatio` / `mixtureLnPhiAlphaI64`: uncertain: list input, use Monte Carlo of the caller; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `geParamsRatio` / `geParamsI64`: uncertain: list input, use Monte Carlo of the caller; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `geLnPhiRatio` / `geLnPhiI64`: uncertain: list input, use Monte Carlo of the caller; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `kijValue`: binding combines registry methods; use its existing f32 namespace.
- `ptFlashStableRatio` / `ptFlashStableI64`: uncertain: list input, use Monte Carlo of the caller; the result has a phase class; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `phFlashRatio` / `phFlashI64`: uncertain: list input, use Monte Carlo of the caller; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `psFlashRatio` / `psFlashI64`: uncertain: list input, use Monte Carlo of the caller; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `phaseEnvelopeRatio` / `phaseEnvelopeI64`: uncertain: list input, use Monte Carlo of the caller; the result is a list of points; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `phaseEnvelopeWithOptionsRatio` / `phaseEnvelopeWithOptionsI64`: uncertain: list input, use Monte Carlo of the caller; the result is a list of points; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `criticalPointRatio` / `criticalPointI64`: uncertain: list input, use Monte Carlo of the caller; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `criticalPointFromRatio` / `criticalPointFromI64`: uncertain: list input, use Monte Carlo of the caller; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `fullPhaseEnvelopeRatio` / `fullPhaseEnvelopeI64`: uncertain: list input, use Monte Carlo of the caller; the result is a list of points; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors
- `family`: binding combines registry methods; use its existing f32 namespace.
- `value`: binding combines registry methods; use its existing f32 namespace.
- `value`: binding combines registry methods; use its existing f32 namespace.
- `m_factor_batch`: the existing JavaScript binding has no separate method.
- `alpha_batch`: the existing JavaScript binding has no separate method.
- `ln_phi_shift_batch`: the existing JavaScript binding has no separate method.
- `vdw_asym_params`: the existing JavaScript binding has no separate method.
- `huron_vidal_params`: the existing JavaScript binding has no separate method.
- `wong_sandler_params`: the existing JavaScript binding has no separate method.
- `ln_phi_ge`: the existing JavaScript binding has no separate method.
<!-- end number form exceptions -->

## Accuracy

The tests of the library compared 23 functions, in f64 and in f32, with reference values from independent routes: 3,153 cases for each type, including 291 error cases. The reference values are 60-digit mpmath numbers that a second route checked at 80 digits. Other routes use numpy and scipy in float64. The error is measured in units of eps times the absolute reference value. Here eps is the smallest relative step of the number type. The largest measured error is for `pressure`: 152,700 units for f64 and 61,890 units for f32. The bound in the tests is 1,049,000 units for f64 and 262,100 units for f32. These are measurements on the test cases. They are not a promise for every input. Near-double roots and ties of Gibbs energy are not in the tests. The `f64` results from the WebAssembly module are bit for bit equal to the native Rust build in the tests of the repository.

## Release notes

### 0.1.1, JavaScript, 2026-12-10

- Install `@ricemath/cubic-eos` from npm.
- Call the library from JavaScript or TypeScript through WebAssembly.
- Use f64 or f32 calculations with caller-owned arrays.
- See the [WebAssembly guide](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/wasm.md) for examples.

Read the full [CHANGELOG.md](https://github.com/ricemath/ricemath-cubic-eos/blob/main/CHANGELOG.d/_frame.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-cubic-eos/issues).

## Technical notes

This section is for maintainers.

- The JavaScript wrapper is `wasm/js/cubic-eos.js`. It writes the inputs into the memory of the module, calls an export, reads the outputs back and turns a nonzero status into `CubicEosError`.
- The module is built from the crate `wasm/` for the target `wasm32-unknown-unknown`. `wasm/build-npm.sh` makes the package.
- The checks of the gate are `wasm/tests/check-types.mjs` (declarations), `replay.mjs` (all test cases), `methods.mjs`, `raw.mjs` and `readme.mjs` (the examples of this page).
- The full binding guide is in [docs/wasm.md](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
