# CUBICEOS, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#vb)

This library helps you calculate how gases and liquids behave.
It helps you find the pressure in a tank or the space that a gas or liquid needs.
It can also estimate how much of a mixture becomes gas when you cool it.
Engineers and scientists can use it in their own programs.
For example, an engineer can estimate how much liquid forms when a gas mixture cools in a tank.
You must supply the properties of each substance in the mixture.
The library has no table of substance properties.

Use this page from Excel. The functions are in the namespace `CUBICEOS`. You type a formula such as `=CUBICEOS.OMEGA_A(2)` in a cell.

## Install

There are two ways to add the functions to Excel. Pick one. Do not load both, because they use the same names.

- **Office add-in (Office.js):** works in Excel for the web, Mac and Windows. It runs the library as WebAssembly. Choose this if you do not use Windows desktop Excel, or if you cannot load a native file.
- **XLL (native add-in):** works only in 64-bit Excel for Windows. It is faster on large sheets. It is not signed. Choose this on Windows desktop Excel. Read the [XLL page](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel-xll.md) for the install steps (copy, unblock, load).
- **Package registries:** none. Both are in this repository. You build them from a checkout.
- **Supported versions:** Excel with custom functions and the shared runtime (add-in); 64-bit Excel for Windows (XLL).

### Build and sideload the Office add-in

These are **owner steps**, separate from the gate's local build and tests. Sideloading requires an
Excel host that supports custom functions and shared runtime, and a trusted local HTTPS certificate.
The checked manifest URLs are placeholders for local sideloading, not a deployed service.

1. Install the Rust target once: `rustup target add wasm32-unknown-unknown`.
2. Build the module and put it where the add-in builder expects it, from the repository root:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-cubic-eos-wasm --target wasm32-unknown-unknown
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_cubic_eos_wasm.wasm target/wasm/
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` as the HTTPS document root on `localhost:3000`, using an owner-managed
   server and trusted certificate. The page is `https://localhost:3000/excel/src/functions.html`;
   metadata is `/excel/generated/functions.json`, registration is `/excel/src/register.js`, and
   wasm is `/excel/src/ricemath_cubic_eos_wasm.wasm`. The builder prints SKIPPED for the wasm copy
   if the module is absent; build it before sideloading.
4. In a supporting Excel host use **Insert > Add-ins > Upload My Add-in**, select
   `target/excel/dist/excel/manifest.xml`, then enter `=CUBICEOS.OMEGA_A(2)` in a cell.
   Upload availability depends on the host and organization policy; local gate checks do not test it.
5. The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml` is an owner
   check with separately installed tooling and network access. It is not run by the gate.

The gate does not start an HTTPS server, upload a manifest or publish an add-in.


## Quick start

Type these formulas in cells. Separators can differ by locale. Component constants are example inputs, not a property table. The last two rows show errors.

<!-- expected output of excel/examples/example.ts -->

```text
Formula / demonstration | Cell value (12 significant digits)
=CUBICEOS.OMEGA_A(2) | 0.457235528921
=CUBICEOS.Z_PHASE(2,0.1,0.02,1) | 0.917825355465
=CUBICEOS.RACHFORD_RICE({0.5,0.5},{2,0.5}) | 0.500000000000
=CUBICEOS.LN_PHI_SHIFT(0.00001,300,100000) | -0.000400907850142
=CUBICEOS.WILSON_K({190.564,4599200,0.01142},300,100000) | 333.902626872
=CUBICEOS.OMEGA_A(-1) | #NUM!: invalid_input (family): integer in [0, 3]
Adapter bad_call demonstration | #VALUE!: bad_call: unknown function: unknown
```

The program that makes these lines is in the Technical notes.

## Functions

All calculations use double precision. There is no single-precision selector in Excel. Click a name to read its section.

Arguments below are positional. `family` is an integer: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
`phase` is an integer: 0 liquid, 1 vapor, 2 stable (least residual Gibbs energy).
Scalar numbers must be finite. Temperatures are K, pressures Pa, molar volumes m³/mol;
compositions, K ratios, reduced A/B and compressibilities are dimensionless.

A `comp` range flattens row-major to exactly three numbers: tc, pc, omega. A `comps` range has
one three-column row per component. A `mix` has one row per component, each starting with the
same family code, then tc, pc, omega. It has four columns for zero binary interactions, or
4 + n columns with the n entries of that component's kij row. The n × n interaction matrix
must be exactly symmetric, with zero diagonal and finite entries less than one.
Fraction ranges flatten row-major, have one nonnegative finite entry per component and a finite
positive sum, and are normalized by the core. Shift and K ranges must have matching lengths.

| Excel name | Arguments in order |
|---|---|
| `CUBICEOS.OMEGA_A` | family |
| `CUBICEOS.OMEGA_B` | family |
| `CUBICEOS.M_FACTOR` | family, omega |
| `CUBICEOS.ALPHA` | family, omega, tr |
| `CUBICEOS.PURE_A` | family, comp, t |
| `CUBICEOS.PURE_DA_DT` | family, comp, t |
| `CUBICEOS.PURE_B` | family, comp |
| `CUBICEOS.MIXTURE_PARAMS` | mix, x, t |
| `CUBICEOS.MIXTURE_D2A_DT2` | mix, x, t |
| `CUBICEOS.RACHFORD_RICE` | z, k |
| `CUBICEOS.PHASE_COMPOSITIONS` | z, k, v |
| `CUBICEOS.RESIDUAL_ENTHALPY` | mix, x, t, p, z |
| `CUBICEOS.RESIDUAL_ENTROPY` | mix, x, t, p, z |
| `CUBICEOS.RESIDUAL_GIBBS` | mix, x, t, p, z |
| `CUBICEOS.Z_ROOTS` | family, a, b |
| `CUBICEOS.Z_PHASE` | family, a, b, phase |
| `CUBICEOS.PRESSURE` | mix, x, t, v |
| `CUBICEOS.TRANSLATED_VOLUME` | x, c, v |
| `CUBICEOS.LN_PHI_SHIFT` | c, t, p |
| `CUBICEOS.WILSON_K` | comp, t, p |
| `CUBICEOS.WILSON_LN_K` | comp, t, p |
| `CUBICEOS.WILSON_PRESSURE` | comp, t |
| `CUBICEOS.WILSON_BUBBLE_PRESSURE` | comps, x, t |
| `CUBICEOS.WILSON_DEW_PRESSURE` | comps, y, t |
| `CUBICEOS.WILSON_BUBBLE_TEMPERATURE` | comps, x, p |
| `CUBICEOS.WILSON_DEW_TEMPERATURE` | comps, y, p |
| `CUBICEOS.WILSON_VAPOR_FRACTION` | comps, z, t, p |
| `CUBICEOS.WILSON_FLASH` | comps, z, t, p |
| `CUBICEOS.LN_PHI` | mix, x, t, p, z |
| `CUBICEOS.TANGENT_PLANE_DISTANCE` | mix, z, w, t, p |
| `CUBICEOS.STABILITY_TEST` | mix, z, t, p |
| `CUBICEOS.SATURATION_PRESSURE` | family, comp, t |
| `CUBICEOS.SATURATION_Z` | family, comp, t |
| `CUBICEOS.SATURATION_TEMPERATURE` | family, comp, p |
| `CUBICEOS.BUBBLE_PRESSURE` | mix, x, t |
| `CUBICEOS.DEW_PRESSURE` | mix, y, t |
| `CUBICEOS.PT_FLASH` | mix, z, t, p |

Not in this language: abs, acos, cbrt, components, cos, count, deltas, exp, family, from_f64, is_finite, kij, ln, ln_1p, ln_z_minus_b, log_term, mul_add, new, reduced, sqrt, to_f64

### `CUBICEOS.OMEGA_A`

- **In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.

- **Call:** type `=CUBICEOS.OMEGA_A(family)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | K | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |

- **Result:** One cell with a number. Meaning: The dimensionless attraction constant.
- **Errors:** `#NUM!` when i Correct the input that breaks a limit in the table.t has no error return.
- **Example:**

  ```text
  =CUBICEOS.OMEGA_A(2) | 0.457235528921
  ```
- **Method:** Selects the family constant and rounds it to the chosen precision.

### `CUBICEOS.OMEGA_B`

- **In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.

- **Call:** type `=CUBICEOS.OMEGA_B(family)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | K | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |

- **Result:** One cell with a number. Meaning: The dimensionless co-volume constant.
- **Errors:** `#NUM!` when i Correct the input that breaks a limit in the table.t has no error return.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Selects the family constant and rounds it to the chosen precision.

### `CUBICEOS.M_FACTOR`

- **In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.

- **Call:** type `=CUBICEOS.M_FACTOR(family, omega)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | K | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `omega` | cell, number | no unit | Dimensionless acentric factor | Dimensionless acentric factor, finite in [-1, 3] |

- **Result:** One cell with a number. Meaning: The dimensionless factor m.
- **Errors:** `#NUM!` when o Correct the input that breaks a limit in the table.mega is nonfinite or outside [-1, 3].
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Evaluates the family polynomial in f64 and rounds once; PR78 changes its rule above omega = 0.491.

### `CUBICEOS.ALPHA`

- **In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.

- **Call:** type `=CUBICEOS.ALPHA(family, omega, tr)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | K | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `omega` | cell, number | no unit | Dimensionless acentric factor | Dimensionless acentric factor, finite in [-1, 3] |
| `tr` | cell, number | no unit | Dimensionless T/Tc | Dimensionless T/Tc, finite > 0; 1 + m (1 - sqrt(tr)) must be > 0 |

- **Result:** One cell with a number. Meaning: The dimensionless attraction multiplier.
- **Errors:** `#NUM!` when o Correct the input that breaks a limit in the table.mega or tr breaks a stated rule, or the root factor is not positive; overflow can give infinity without an Error.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Squares the temperature root factor.

### `CUBICEOS.PURE_A`

- **In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.

- **Call:** type `=CUBICEOS.PURE_A(family, comp, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | K | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `comp` | range of 3 cells | Pa | Row-major tc (K), pc (Pa), omega | Row-major tc (K), pc (Pa), omega; finite tc,pc > 0, omega in [-1,3] |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0; component alpha root factors must stay >0 |

- **Result:** One cell with a number. Meaning: Attraction a in Pa m⁶/mol².
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, the root factor is not positive, or a computed result is not finite.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Scales the critical attraction parameter by alpha.

### `CUBICEOS.PURE_DA_DT`

- **In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.

- **Call:** type `=CUBICEOS.PURE_DA_DT(family, comp, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | K | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `comp` | range of 3 cells | Pa | Row-major tc (K), pc (Pa), omega | Row-major tc (K), pc (Pa), omega; finite tc,pc > 0, omega in [-1,3] |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0; component alpha root factors must stay >0 |

- **Result:** One cell with a number. Meaning: The derivative da/dT in Pa m⁶/(mol² K).
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, the root factor is not positive, or a computed result is not finite.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Differentiates the attraction rule analytically.

### `CUBICEOS.PURE_B`

- **In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.

- **Call:** type `=CUBICEOS.PURE_B(family, comp)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | K | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `comp` | range of 3 cells | Pa | Row-major tc (K), pc (Pa), omega | Row-major tc (K), pc (Pa), omega; finite tc,pc > 0, omega in [-1,3] |

- **Result:** One cell with a number. Meaning: Co-volume b in m³/mol.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table. component field breaks a stated rule or the result is not finite.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Scales the critical molar volume by the family constant.

### `CUBICEOS.MIXTURE_PARAMS`

- **In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.

- **Call:** type `=CUBICEOS.MIXTURE_PARAMS(mix, x, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range, one row per component | Pa | Rows: family,tc,pc,omega, optional kij row | Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0 |
| `x` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0; component alpha root factors must stay >0 |

- **Result:** Spills over cells: One row: a (Pa m⁶/mol²), b (m³/mol), da_dt (Pa m⁶/(mol² K)). Meaning: MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K).
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, the root factor is not positive, or a computed result is not finite.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Uses the van der Waals one-fluid mixing rule with geometric-mean attraction and supplied interactions.

### `CUBICEOS.MIXTURE_D2A_DT2`

- **In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.

- **Call:** type `=CUBICEOS.MIXTURE_D2A_DT2(mix, x, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range, one row per component | Pa | Rows: family,tc,pc,omega, optional kij row | Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0 |
| `x` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0; component alpha root factors must stay >0 |

- **Result:** Spills over cells: Scalar second derivative (Pa m⁶/(mol² K²)). Meaning: The second derivative of a in Pa m⁶/(mol² K²).
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, the root factor is not positive, or a computed result is not finite.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Differentiates the one-fluid attraction sum twice at fixed composition.

### `CUBICEOS.RACHFORD_RICE`

- **In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.

- **Call:** type `=CUBICEOS.RACHFORD_RICE(z, k)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component |
| `k` | range, one value per component | K | Dimensionless K range, one | Dimensionless K range, one finite >0 per feed entry; for fraction solving, straddle 1 over positive feed |

- **Result:** One cell with a number. Meaning: A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps.
- **Example:**

  ```text
  =CUBICEOS.RACHFORD_RICE({0.5,0.5},{2,0.5}) | 0.500000000000
  ```
- **Method:** Solves the Rachford-Rice balance with guarded Newton steps and bisection.

### `CUBICEOS.PHASE_COMPOSITIONS`

- **In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.

- **Call:** type `=CUBICEOS.PHASE_COMPOSITIONS(z, k, v)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component |
| `k` | range, one value per component | K | Dimensionless K range, one | Dimensionless K range, one finite >0 per feed entry; for fraction solving, straddle 1 over positive feed |
| `v` | cell, number | K | Dimensionless | Dimensionless finite vapor fraction; 1+v(K-1)>0 over positive feed |

- **Result:** Spills over cells: One row: all liquid x, then all vapor y. Meaning: Writes liquid x and vapor y; with a balance root, each phase sums to one.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule or an output value is not finite.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Uses the component amount balance and multiplies liquid fractions by K.

### `CUBICEOS.RESIDUAL_ENTHALPY`

- **In plain words:** Finds the energy correction to an ideal-gas heat calculation. Add it to the ideal-gas enthalpy at the same temperature and pressure.

- **Call:** type `=CUBICEOS.RESIDUAL_ENTHALPY(mix, x, t, p, z)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range, one row per component | Pa | Rows: family,tc,pc,omega, optional kij row | Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0 |
| `x` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0; component alpha root factors must stay >0 |
| `p` | cell, number | Pa | Pressure in Pa | Pressure in Pa, finite >0 |
| `z` | range, one value per component | no unit | Compressibility, dimensionless | Compressibility, dimensionless finite > B and >0 |

- **Result:** One cell with a number. Meaning: Residual enthalpy in J/mol.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, the root factor is not positive, or a computed result is not finite.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Combines the cubic residual-property terms with stable logarithms.

### `CUBICEOS.RESIDUAL_ENTROPY`

- **In plain words:** Finds the entropy correction to an ideal-gas calculation. Add it to ideal-gas entropy at the same temperature and pressure.

- **Call:** type `=CUBICEOS.RESIDUAL_ENTROPY(mix, x, t, p, z)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range, one row per component | Pa | Rows: family,tc,pc,omega, optional kij row | Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0 |
| `x` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0; component alpha root factors must stay >0 |
| `p` | cell, number | Pa | Pressure in Pa | Pressure in Pa, finite >0 |
| `z` | range, one value per component | no unit | Compressibility, dimensionless | Compressibility, dimensionless finite > B and >0 |

- **Result:** One cell with a number. Meaning: Residual entropy in J/(mol K).
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, the root factor is not positive, or a computed result is not finite.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Combines the cubic residual-property terms with stable logarithms.

### `CUBICEOS.RESIDUAL_GIBBS`

- **In plain words:** Finds the energy correction used to compare phase states. Use it with the ideal-gas Gibbs energy at the same temperature and pressure.

- **Call:** type `=CUBICEOS.RESIDUAL_GIBBS(mix, x, t, p, z)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range, one row per component | Pa | Rows: family,tc,pc,omega, optional kij row | Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0 |
| `x` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0; component alpha root factors must stay >0 |
| `p` | cell, number | Pa | Pressure in Pa | Pressure in Pa, finite >0 |
| `z` | range, one value per component | no unit | Compressibility, dimensionless | Compressibility, dimensionless finite > B and >0 |

- **Result:** One cell with a number. Meaning: Residual Gibbs energy in J/mol.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, the root factor is not positive, or a computed result is not finite.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Combines the cubic residual-property terms with stable logarithms.

### `CUBICEOS.Z_ROOTS`

- **In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.

- **Call:** type `=CUBICEOS.Z_ROOTS(family, a, b)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | K | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `a` | cell, number | no unit | Reduced attraction A, dimensionless | Reduced attraction A, dimensionless finite >=0 |
| `b` | cell, number | no unit | Reduced co-volume B, dimensionless | Reduced co-volume B, dimensionless finite >0 |

- **Result:** Spills over cells: One row: count, z0, z1, z2. Roots are ascending and > B; unused slots are zero. Meaning: Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table. or B breaks a stated rule, no root is greater than B, or a required result is not finite.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Solves the cubic, recovers the smaller roots by deflation, and refines the roots with Newton steps.

### `CUBICEOS.Z_PHASE`

- **In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.

- **Call:** type `=CUBICEOS.Z_PHASE(family, a, b, phase)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | K | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `a` | cell, number | no unit | Reduced attraction A, dimensionless | Reduced attraction A, dimensionless finite >=0 |
| `b` | cell, number | no unit | Reduced co-volume B, dimensionless | Reduced co-volume B, dimensionless finite >0 |
| `phase` | cell, whole number | no unit | phase | Dimensionless enum: 0 liquid, 1 vapor, 2 stable (least residual Gibbs) |

- **Result:** One cell with a number. Meaning: One dimensionless compressibility factor Z > B.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table. or B breaks a stated rule, no root is greater than B, or a required result is not finite.
- **Example:**

  ```text
  =CUBICEOS.Z_PHASE(2,0.1,0.02,1) | 0.917825355465
  ```
- **Method:** Selects from z_roots by size or residual Gibbs energy.

### `CUBICEOS.PRESSURE`

- **In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.

- **Call:** type `=CUBICEOS.PRESSURE(mix, x, t, v)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range, one row per component | Pa | Rows: family,tc,pc,omega, optional kij row | Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0 |
| `x` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0; component alpha root factors must stay >0 |
| `v` | cell, number | m³/mol | Untranslated molar volume in m^3/mol | Untranslated molar volume in m^3/mol, finite >0 and > mixture b |

- **Result:** One cell with a number. Meaning: Pressure in Pa; the returned finite value can be negative.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, the root factor is not positive, or a computed result is not finite.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Evaluates the chosen cubic pressure model without volume translation.

### `CUBICEOS.TRANSLATED_VOLUME`

- **In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.

- **Call:** type `=CUBICEOS.TRANSLATED_VOLUME(x, c, v)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component |
| `c` | range, one value per component | m³/mol | Shift range in m^3/mol | Shift range in m^3/mol, finite, one per x entry; either sign |
| `v` | cell, number | m³/mol | Molar volume in m^3/mol | Molar volume in m^3/mol, finite; either sign |

- **Result:** One cell with a number. Meaning: The shifted molar volume in m³/mol; it can be zero or negative.
- **Errors:** `#NUM!` when t Correct the input that breaks a limit in the table.he composition is invalid, c has the wrong length or a nonfinite value, v is nonfinite, or the result is nonfinite.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Subtracts the composition-weighted shift from v.

### `CUBICEOS.LN_PHI_SHIFT`

- **In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.

- **Call:** type `=CUBICEOS.LN_PHI_SHIFT(c, t, p)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | range, one value per component | m³/mol | Component shift in m^3/mol | Component shift in m^3/mol, finite; either sign |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0 |
| `p` | cell, number | Pa | Pressure in Pa | Pressure in Pa, finite >0 |

- **Result:** One cell with a number. Meaning: An additive dimensionless correction to ln phi.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule or the result is not finite.
- **Example:**

  ```text
  =CUBICEOS.LN_PHI_SHIFT(0.00001,300,100000) | -0.000400907850142
  ```
- **Method:** Scales the negative component shift by pressure divided by the gas constant and temperature.

### `CUBICEOS.WILSON_K`

- **In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.

- **Call:** type `=CUBICEOS.WILSON_K(comp, t, p)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `comp` | range of 3 cells | Pa | Row-major tc (K), pc (Pa), omega | Row-major tc (K), pc (Pa), omega; finite tc,pc > 0, omega in [-1,3] |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0 |
| `p` | cell, number | Pa | Pressure in Pa | Pressure in Pa, finite >0 |

- **Result:** One cell with a number. Meaning: A dimensionless K estimate.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table. component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.
- **Example:**

  ```text
  =CUBICEOS.WILSON_K({190.564,4599200,0.01142},300,100000) | 333.902626872
  ```
- **Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `CUBICEOS.WILSON_LN_K`

- **In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.

- **Call:** type `=CUBICEOS.WILSON_LN_K(comp, t, p)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `comp` | range of 3 cells | Pa | Row-major tc (K), pc (Pa), omega | Row-major tc (K), pc (Pa), omega; finite tc,pc > 0, omega in [-1,3] |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0 |
| `p` | cell, number | Pa | Pressure in Pa | Pressure in Pa, finite >0 |

- **Result:** One cell with a number. Meaning: The dimensionless natural logarithm of the K estimate.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table. component or state input breaks a stated rule or the result is not finite.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `CUBICEOS.WILSON_PRESSURE`

- **In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.

- **Call:** type `=CUBICEOS.WILSON_PRESSURE(comp, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `comp` | range of 3 cells | Pa | Row-major tc (K), pc (Pa), omega | Row-major tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3] |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0 |

- **Result:** One cell with a number. Meaning: An estimated vapor pressure in Pa.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table. component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Uses the Wilson correlation from supplied critical properties and omega.

### `CUBICEOS.WILSON_BUBBLE_PRESSURE`

- **In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

- **Call:** type `=CUBICEOS.WILSON_BUBBLE_PRESSURE(comps, x, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `comps` | range, one row per component | Pa | One row per component: tc (K), pc (Pa), omega | One row per component: tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3] |
| `x` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0 |

- **Result:** One cell with a number. Meaning: The estimated bubble pressure in Pa.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, no finite result exists.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Combines pure Wilson pressures with composition weights.

### `CUBICEOS.WILSON_DEW_PRESSURE`

- **In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

- **Call:** type `=CUBICEOS.WILSON_DEW_PRESSURE(comps, y, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `comps` | range, one row per component | Pa | One row per component: tc (K), pc (Pa), omega | One row per component: tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3] |
| `y` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0 |

- **Result:** One cell with a number. Meaning: The estimated dew pressure in Pa.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, no finite result exists.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Combines pure Wilson pressures with composition weights.

### `CUBICEOS.WILSON_BUBBLE_TEMPERATURE`

- **In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

- **Call:** type `=CUBICEOS.WILSON_BUBBLE_TEMPERATURE(comps, x, p)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `comps` | range, one row per component | Pa | One row per component: tc (K), pc (Pa), omega | One row per component: tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3] |
| `x` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized |
| `p` | cell, number | Pa | Pressure in Pa | Pressure in Pa, finite >0 |

- **Result:** One cell with a number. Meaning: The estimated bubble temperature in K.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps. `#VALUE!` when the solver does not converge: try values away from the critical point.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### `CUBICEOS.WILSON_DEW_TEMPERATURE`

- **In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

- **Call:** type `=CUBICEOS.WILSON_DEW_TEMPERATURE(comps, y, p)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `comps` | range, one row per component | Pa | One row per component: tc (K), pc (Pa), omega | One row per component: tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3] |
| `y` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized |
| `p` | cell, number | Pa | Pressure in Pa | Pressure in Pa, finite >0 |

- **Result:** One cell with a number. Meaning: The estimated dew temperature in K.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps. `#VALUE!` when the solver does not converge: try values away from the critical point.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

### `CUBICEOS.WILSON_VAPOR_FRACTION`

- **In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.

- **Call:** type `=CUBICEOS.WILSON_VAPOR_FRACTION(comps, z, t, p)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `comps` | range, one row per component | Pa | One row per component: tc (K), pc (Pa), omega | One row per component: tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3] |
| `z` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0 |
| `p` | cell, number | Pa | Pressure in Pa | Pressure in Pa, finite >0 |

- **Result:** One cell with a number. Meaning: A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1].
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through. `#VALUE!` when the solver does not converge: try values away from the critical point.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Computes Wilson K values, then solves the Rachford-Rice balance.

### `CUBICEOS.WILSON_FLASH`

- **In plain words:** Estimates the vapor share and the contents of both phases. Use it for a quick separation estimate without an EOS equilibrium solve.

- **Call:** type `=CUBICEOS.WILSON_FLASH(comps, z, t, p)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `comps` | range, one row per component | Pa | One row per component: tc (K), pc (Pa), omega | One row per component: tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3] |
| `z` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0 |
| `p` | cell, number | Pa | Pressure in Pa | Pressure in Pa, finite >0 |

- **Result:** Spills over cells: One row: vapor fraction v, all x, all y. Meaning: A dimensionless vapor fraction; writes K and liquid x and vapor y. The fraction can be outside [0, 1].
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through. `#VALUE!` when the solver does not converge: try values away from the critical point.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Computes Wilson K values, then solves the Rachford-Rice balance and phase compositions.

### `CUBICEOS.LN_PHI`

- **In plain words:** Finds how each substance departs from ideal-gas behavior in one phase. Use it to compare the tendency of substances to move between liquid and vapor.

- **Call:** type `=CUBICEOS.LN_PHI(mix, x, t, p, z)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range, one row per component | Pa | Rows: family,tc,pc,omega, optional kij row | Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0 |
| `x` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0; EOS alpha root factors must stay >0 |
| `p` | cell, number | Pa | Pressure in Pa | Pressure in Pa, finite >0 |
| `z` | range, one value per component | no unit | Dimensionless compressibility | Dimensionless compressibility, finite >0 and > reduced co-volume B |

- **Result:** Spills over cells: One column of natural log fugacity coefficients. Meaning: Writes n dimensionless natural logarithms of fugacity coefficients.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, the root factor is not positive, or a computed result is not finite.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Uses the derivative of residual Helmholtz energy with stable logarithms.

### `CUBICEOS.TANGENT_PLANE_DISTANCE`

- **In plain words:** Tests whether a proposed composition has an energy advantage over the feed. Use a negative result as evidence that the feed can separate.

- **Call:** type `=CUBICEOS.TANGENT_PLANE_DISTANCE(mix, z, w, t, p)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range, one row per component | Pa | Rows: family,tc,pc,omega, optional kij row | Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0 |
| `z` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized |
| `w` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0; EOS alpha root factors must stay >0 |
| `p` | cell, number | Pa | Pressure in Pa | Pressure in Pa, finite >0 |

- **Result:** One cell with a number. Meaning: A dimensionless tangent-plane distance. Zero trial fractions contribute zero.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, a positive trial entry has zero feed amount, a model calculation fails, or the result is nonfinite.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Compares the feed and trial using stable-root log fugacity coefficients.

### `CUBICEOS.STABILITY_TEST`

- **In plain words:** Checks two trial splits for evidence that the feed can separate. Use it before accepting a single-phase state.

- **Call:** type `=CUBICEOS.STABILITY_TEST(mix, z, t, p)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range, one row per component | Pa | Rows: family,tc,pc,omega, optional kij row | Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0 |
| `z` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0; EOS alpha root factors must stay >0 |
| `p` | cell, number | Pa | Pressure in Pa | Pressure in Pa, finite >0 |

- **Result:** Spills over cells: One row: tm, then trial w; negative tm indicates instability. Meaning: The smaller dimensionless trial energy and its normalized composition in out; a negative value indicates instability. Zero can indicate a trivial trial, so this is a two-trial test, not a global proof.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, a model calculation fails, a trial amount underflows, a result is nonfinite, or a trial exceeds 500 steps. `#VALUE!` when the solver does not converge: try values away from the critical point.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Refines vapor-like and liquid-like Wilson trials by successive substitution.

### `CUBICEOS.SATURATION_PRESSURE`

- **In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.

- **Call:** type `=CUBICEOS.SATURATION_PRESSURE(family, comp, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | K | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `comp` | range of 3 cells | Pa | Row-major tc (K), pc (Pa), omega | Row-major tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3] |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0 and <tc |

- **Result:** One cell with a number. Meaning: Saturation pressure in Pa.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. `#VALUE!` when the solver does not converge: try values away from the critical point.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Balances liquid and vapor fugacity with guarded Newton steps in log pressure.

### `CUBICEOS.SATURATION_Z`

- **In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.

- **Call:** type `=CUBICEOS.SATURATION_Z(family, comp, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | K | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `comp` | range of 3 cells | Pa | Row-major tc (K), pc (Pa), omega | Row-major tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3] |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0 and <tc |

- **Result:** Spills over cells: One column: liquid Z, then vapor Z. Meaning: Two dimensionless Z values in liquid, vapor order.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. `#VALUE!` when the solver does not converge: try values away from the critical point.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Solves saturation pressure, then selects the smallest and largest roots.

### `CUBICEOS.SATURATION_TEMPERATURE`

- **In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.

- **Call:** type `=CUBICEOS.SATURATION_TEMPERATURE(family, comp, p)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | K | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `comp` | range of 3 cells | Pa | Row-major tc (K), pc (Pa), omega | Row-major tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3] |
| `p` | cell, number | Pa | Pressure in Pa | Pressure in Pa, finite >0 and <pc |

- **Result:** One cell with a number. Meaning: Saturation temperature in K.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. `#VALUE!` when the solver does not converge: try values away from the critical point.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Solves the saturation pressure relation with guarded Newton steps in temperature.

### `CUBICEOS.BUBBLE_PRESSURE`

- **In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.

- **Call:** type `=CUBICEOS.BUBBLE_PRESSURE(mix, x, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range, one row per component | Pa | Rows: family,tc,pc,omega, optional kij row | Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0 |
| `x` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0; EOS alpha root factors must stay >0 |

- **Result:** Spills over cells: One row: pressure (Pa), then vapor y or liquid x. Meaning: Pressure in Pa and the normalized new-phase composition in y.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc. `#VALUE!` when the solver does not converge: try values away from the critical point.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### `CUBICEOS.DEW_PRESSURE`

- **In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.

- **Call:** type `=CUBICEOS.DEW_PRESSURE(mix, y, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range, one row per component | Pa | Rows: family,tc,pc,omega, optional kij row | Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0 |
| `y` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0; EOS alpha root factors must stay >0 |

- **Result:** Spills over cells: One row: pressure (Pa), then vapor y or liquid x. Meaning: Pressure in Pa and the normalized new-phase composition in x.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc. `#VALUE!` when the solver does not converge: try values away from the critical point.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

### `CUBICEOS.PT_FLASH`

- **In plain words:** Finds how a feed divides into liquid and vapor at a set pressure and temperature. Use it to estimate a separator outlet.

- **Call:** type `=CUBICEOS.PT_FLASH(mix, z, t, p)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range, one row per component | Pa | Rows: family,tc,pc,omega, optional kij row | Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0 |
| `z` | range, one value per component | no unit | Dimensionless amounts | Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0; EOS alpha root factors must stay >0 |
| `p` | cell, number | Pa | Pressure in Pa | Pressure in Pa, finite >0 |

- **Result:** Spills over cells: One row: phase (0 liquid, 1 vapor, 2 two-phase, 3 single), v, liquid Z, vapor Z, iterations, all x, all y. Meaning: Flash with phase, vapor fraction v, liquid and vapor Z, and iteration count; writes x and y. Liquid and Vapor give both compositions as the normalized feed; Single marks a trivial solution and has a NaN vapor fraction.
- **Errors:** `#NUM!` when a Correct the input that breaks a limit in the table.n input breaks a stated rule, a property is unavailable or nonfinite, or an iteration fails; flash limit is 500 steps. It does not run stability_test and can converge slowly near a critical point. `#VALUE!` when the solver does not converge: try values away from the critical point.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Starts with Wilson log K values and updates them by successive substitution of phase fugacity coefficients.

## Errors

The adapter maps the low-byte wasm error kind (the full status can also encode argument position):

| Returned error | Excel cell | Meaning |
|---|---|---|
| `invalid_input` (1) | `#NUM!` | A value, range shape or enum is invalid. |
| `no_value` (2) | `#NUM!` | There is no admissible result. |
| `no_convergence` (3) | `#VALUE!` | The iteration did not converge. |
| Other `CubicEosError`, including `bad_call` (100) | `#VALUE!` | A wrapper/ABI call failed. |

The message passed to `CustomFunctions.Error` preserves the wrapper message, including the
original input field and reason when present. Inspect the cell's error hover message for these
details; for example `invalid_input (family): integer in [0, 3]`. `#N/A` is available in the
runtime error factory but no current core error maps to it. Other JavaScript exceptions pass
through unchanged; a wasm trap is separate from a returned `CubicEosError`.

## Number types

Excel passes numbers as double precision. Whole-number choices (`family`, `phase`) are cells that hold a whole number. A range must hold numbers only. Matrix results spill over the cells below and to the right of the formula. Keep these cells empty.

Scalar functions return one cell. Matrix results spill as follows:

| Functions | Result cells, in order |
|---|---|
| `MIXTURE_PARAMS` | One row: a (Pa m⁶/mol²), b (m³/mol), da_dt (Pa m⁶/(mol² K)). |
| `MIXTURE_D2A_DT2` | Scalar second derivative (Pa m⁶/(mol² K²)). |
| `Z_ROOTS` | One row: count, z0, z1, z2. Roots are ascending and > B; unused slots are zero. |
| `PHASE_COMPOSITIONS` | One row: all liquid x, then all vapor y. |
| `WILSON_FLASH` | One row: vapor fraction v, all x, all y. |
| `LN_PHI` | One column of natural log fugacity coefficients. |
| `STABILITY_TEST` | One row: tm, then trial w; negative tm indicates instability. |
| `SATURATION_Z` | One column: liquid Z, then vapor Z. |
| `BUBBLE_PRESSURE`, `DEW_PRESSURE` | One row: pressure (Pa), then vapor y or liquid x. |
| `PT_FLASH` | One row: phase (0 liquid, 1 vapor, 2 two-phase, 3 single), v, liquid Z, vapor Z, iterations, all x, all y. |

Keep the destination spill cells empty. Residual enthalpy and Gibbs energy are J/mol; residual
entropy is J/(mol K). Pure a is Pa m⁶/mol², its temperature derivative is Pa m⁶/(mol² K), and
pure b is m³/mol. Wilson pressures and EOS pressure are Pa; saturation and Wilson temperatures
are K. Other scalar results are dimensionless, except translated volume (m³/mol).

Rachford-Rice and Wilson fractions are unconstrained and can lie outside [0, 1]. The PT flash
uses successive substitution without a stability test. A trivial single-phase solution can have
NaN vapor fraction; near critical points it can fail to converge. Volume translation can return
either sign. Input checks do not establish a model's physical validity range.

## Accuracy

The add-in calls the same Rust core as the other languages, through WebAssembly. The tests replay the shared cases through the add-in code and compare the numbers bit for bit. The largest difference is zero bits. The examples show 12 significant digits. Excel cell formats can show fewer.

## Release notes

No Excel release exists. Both add-ins are in this repository only. Changes of the shared library are in the full [CHANGELOG.md](https://github.com/ricemath/ricemath-cubic-eos/blob/main/CHANGELOG.md).

- Unreleased: this page has a section for every function.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-cubic-eos/issues).

## Technical notes

### How it works

The manifest declares namespace `CUBICEOS`, the custom-functions metadata and a long-lived shared
runtime page, `excel/src/functions.html`. The page loads Office.js and the emitted `register.js`.
On `Office.onReady`, registration fetches the wasm bytes beside the page, calls `load` and
`setEngine`, installs the Office error factory and associates every id with its TypeScript function.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json` from the exported
functions' JSDoc; `functions-json --check` compares it without writing. The metadata carries names,
parameter descriptions and scalar/matrix shapes. Do not hand-edit generated metadata.

The adapters flatten Excel ranges and call the JavaScript wrapper's `f64` methods. The Rust
`wasm/` crate exposes the flat ABI over the Rust EOS modules; the wrapper packs arguments and copies
results. Physics stays in Rust. See [WebAssembly](wasm.md) for its ABI, module ownership and build.


### Lint and tests

Install host tools outside the repository as an owner step:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

Use `RICEMATH_JS_TOOLS` to select a different host prefix. The gate adds the prefix's
`node_modules/.bin` to PATH. TypeScript must support erasable syntax and rewriting relative import
extensions. Node 22 with `--experimental-strip-types` runs the TypeScript tests without Excel.
There is no runtime npm dependency, and the gate never runs `npm install`.

Run the project check from the repository root:

```sh
nice -n 10 tools/gate.sh
```

Its Excel steps are:

- `Excel: functions.json matches the JSDoc`: generated metadata is current.
- `Excel: tsc --strict --noEmit`: adapters and Node tests type-check (including the imported example).
- `Excel: eslint (typescript-eslint strict) and prettier --check`: typed lint for adapters/tests,
  formatting for the whole Excel tree, and lint exception syntax checks.
- `Excel: manifest check`: offline XML, namespace, version and resource checks.
- `Excel: custom functions under Node over the wasm module`: every `excel/tests/*.test.ts`, including
  bit/error fixture replay, spill shapes, registration, build checks and the documentation example.
- `Excel: add-in build`: emits the local add-in directory without serving or publishing it.

Unavailable tools or the wasm target print SKIPPED; a complete successful gate ends in `GATE GREEN`.
Lint exceptions use only `// eslint-disable-next-line <rule> -- <reason>`, naming the rule and a
concrete reason. No exception is needed for the example or its documentation tests.

After building wasm, run the documentation checks alone:

```sh
RICEMATH_CUBIC_EOS_WASM="$PWD/target/wasm/ricemath_cubic_eos_wasm.wasm" \
  node --experimental-strip-types --test excel/tests/docs.test.ts
```

The checks execute the example, compare every output line with the block below, compare its source
with the `ts` block, and require a table entry for every generated id. A mutation check changes each
output line in memory and verifies that the assertion names the differing line.


### Example program

The complete source of `excel/examples/example.ts`:

```ts
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { load } from "../../wasm/js/cubic-eos.js";
import { call, engine, setEngine } from "../src/engine.ts";
import { ln_phi_shift, omega_a, rachford_rice, wilson_k, z_phase } from "../src/functions.ts";

function errorCell(fn: () => unknown): string {
  try {
    fn();
  } catch (error: unknown) {
    if (error instanceof Error && /^#(?:NUM|VALUE)!:/.test(error.message)) return error.message;
    throw error;
  }
  throw new Error("Expected an Excel error cell");
}

export async function example(modulePath: string): Promise<string> {
  setEngine(await load(await readFile(modulePath)));
  const rows: [string, number][] = [
    ["=CUBICEOS.OMEGA_A(2)", omega_a(2)],
    ["=CUBICEOS.Z_PHASE(2,0.1,0.02,1)", z_phase(2, 0.1, 0.02, 1)],
    ["=CUBICEOS.RACHFORD_RICE({0.5,0.5},{2,0.5})", rachford_rice([[0.5, 0.5]], [[2, 0.5]])],
    ["=CUBICEOS.LN_PHI_SHIFT(0.00001,300,100000)", ln_phi_shift(0.00001, 300, 100000)],
    [
      "=CUBICEOS.WILSON_K({190.564,4599200,0.01142},300,100000)",
      wilson_k([[190.564, 4599200, 0.01142]], 300, 100000),
    ],
  ];
  const lines = ["Formula / demonstration | Cell value (12 significant digits)"];
  for (const [formula, value] of rows) lines.push(`${formula} | ${value.toPrecision(12)}`);
  lines.push(`=CUBICEOS.OMEGA_A(-1) | ${errorCell((): number => omega_a(-1))}`);
  // Exercise the adapter's bad-call mapping without inventing a worksheet function.
  lines.push(
    `Adapter bad_call demonstration | ${errorCell((): number[] =>
      call((): number[] => engine().f64.call("unknown", [])),
    )}`,
  );
  return lines.join("\n") + "\n";
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const modulePath = process.argv[2];
  if (!modulePath) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
  process.stdout.write(await example(modulePath));
}
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
