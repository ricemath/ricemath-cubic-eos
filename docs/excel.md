# CUBICEOS, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)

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

3. Serve `target/excel/dist` as the HTTPS document root on `localhost:3000`, with an owner-managed server and trusted certificate. The page is `https://localhost:3000/excel/src/functions.html`; metadata is `/excel/generated/functions.json`, registration is `/excel/src/register.js`, and wasm is `/excel/src/ricemath_cubic_eos_wasm.wasm`. Build the wasm module before sideloading.
4. In a supporting Excel host use **Insert > Add-ins > Upload My Add-in**, select `target/excel/dist/excel/manifest.xml`, then enter `=CUBICEOS.OMEGA_A(2)` in a cell. Upload depends on the host and organization policy; the gate does not test it.
5. The online `office-addin-manifest validate` check is an owner step with separate tooling and network access. The gate does not run it.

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
Index: [CUBICEOS.OMEGA_A](#cubiceosomega_a), [CUBICEOS.OMEGA_B](#cubiceosomega_b), [CUBICEOS.M_FACTOR](#cubiceosm_factor), [CUBICEOS.ALPHA](#cubiceosalpha), [CUBICEOS.PURE_A](#cubiceospure_a), [CUBICEOS.PURE_DA_DT](#cubiceospure_da_dt), [CUBICEOS.PURE_B](#cubiceospure_b), [CUBICEOS.MIXTURE_PARAMS](#cubiceosmixture_params), [CUBICEOS.MIXTURE_D2A_DT2](#cubiceosmixture_d2a_dt2), [CUBICEOS.RACHFORD_RICE](#cubiceosrachford_rice), [CUBICEOS.PHASE_COMPOSITIONS](#cubiceosphase_compositions), [CUBICEOS.RESIDUAL_ENTHALPY](#cubiceosresidual_enthalpy), [CUBICEOS.RESIDUAL_ENTROPY](#cubiceosresidual_entropy), [CUBICEOS.RESIDUAL_GIBBS](#cubiceosresidual_gibbs), [CUBICEOS.Z_ROOTS](#cubiceosz_roots), [CUBICEOS.Z_PHASE](#cubiceosz_phase), [CUBICEOS.PRESSURE](#cubiceospressure), [CUBICEOS.TRANSLATED_VOLUME](#cubiceostranslated_volume), [CUBICEOS.LN_PHI_SHIFT](#cubiceosln_phi_shift), [CUBICEOS.WILSON_K](#cubiceoswilson_k), [CUBICEOS.WILSON_LN_K](#cubiceoswilson_ln_k), [CUBICEOS.WILSON_PRESSURE](#cubiceoswilson_pressure), [CUBICEOS.WILSON_BUBBLE_PRESSURE](#cubiceoswilson_bubble_pressure), [CUBICEOS.WILSON_DEW_PRESSURE](#cubiceoswilson_dew_pressure), [CUBICEOS.WILSON_BUBBLE_TEMPERATURE](#cubiceoswilson_bubble_temperature), [CUBICEOS.WILSON_DEW_TEMPERATURE](#cubiceoswilson_dew_temperature), [CUBICEOS.WILSON_VAPOR_FRACTION](#cubiceoswilson_vapor_fraction), [CUBICEOS.WILSON_FLASH](#cubiceoswilson_flash), [CUBICEOS.LN_PHI](#cubiceosln_phi), [CUBICEOS.TANGENT_PLANE_DISTANCE](#cubiceostangent_plane_distance), [CUBICEOS.STABILITY_TEST](#cubiceosstability_test), [CUBICEOS.SATURATION_PRESSURE](#cubiceossaturation_pressure), [CUBICEOS.SATURATION_Z](#cubiceossaturation_z), [CUBICEOS.SATURATION_TEMPERATURE](#cubiceossaturation_temperature), [CUBICEOS.BUBBLE_PRESSURE](#cubiceosbubble_pressure), [CUBICEOS.DEW_PRESSURE](#cubiceosdew_pressure), [CUBICEOS.PT_FLASH](#cubiceospt_flash), [CUBICEOS.PH_FLASH](#cubiceosph_flash), [CUBICEOS.PS_FLASH](#cubiceosps_flash), [CUBICEOS.CRITICAL_POINT](#cubiceoscritical_point), [CUBICEOS.CRITICAL_POINT_FROM](#cubiceoscritical_point_from), [CUBICEOS.PHASE_ENVELOPE](#cubiceosphase_envelope), [CUBICEOS.PHASE_ENVELOPE_WITH_OPTIONS](#cubiceosphase_envelope_with_options), [CUBICEOS.FULL_PHASE_ENVELOPE](#cubiceosfull_phase_envelope)
Not in this language: abs, acos, cbrt, components, cos, count, deltas, exp, family, from_f64, is_finite, kij, ln, ln_1p, ln_z_minus_b, log_term, mul_add, new, reduced, sqrt, to_f64, m_factor_batch, alpha_batch, ln_phi_shift_batch, force_scalar_kernel.
The Office add-in does not offer ph_flash, ps_flash, critical_point, critical_point_from, phase_envelope, phase_envelope_with_options and full_phase_envelope: its WebAssembly module has no export for them. The XLL offers all seven; each result is a block of cells that spills.

### `CUBICEOS.OMEGA_A`
- **In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.

- **Call:** type `=CUBICEOS.OMEGA_A(family)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | no unit | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
- **Result:** One cell with a number. Meaning: The dimensionless attraction constant.
- **Errors:** `#NUM!` when it has no error return. Correct the input that breaks a limit in the table.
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
| `family` | cell, whole number | no unit | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
- **Result:** One cell with a number. Meaning: The dimensionless co-volume constant.
- **Errors:** `#NUM!` when it has no error return. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Selects the family constant and rounds it to the chosen precision.
### `CUBICEOS.M_FACTOR`
- **In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.

- **Call:** type `=CUBICEOS.M_FACTOR(family, omega)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | no unit | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `omega` | cell, number | no unit | Dimensionless acentric factor | Dimensionless acentric factor, finite in [-1, 3] |
- **Result:** One cell with a number. Meaning: The dimensionless factor m.
- **Errors:** `#NUM!` when omega is nonfinite or outside [-1, 3]. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Evaluates the family polynomial in f64 and rounds once; PR78 changes its rule above omega = 0.491.
### `CUBICEOS.ALPHA`
- **In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.

- **Call:** type `=CUBICEOS.ALPHA(family, omega, tr)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | no unit | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `omega` | cell, number | no unit | Dimensionless acentric factor | Dimensionless acentric factor, finite in [-1, 3] |
| `tr` | cell, number | no unit | Dimensionless T/Tc | Dimensionless T/Tc, finite > 0; 1 + m (1 - sqrt(tr)) must be > 0 |
- **Result:** One cell with a number. Meaning: The dimensionless attraction multiplier.
- **Errors:** `#NUM!` when omega or tr breaks a stated rule, or the root factor is not positive; overflow can give infinity without an Error. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Squares the temperature root factor.
### `CUBICEOS.PURE_A`
- **In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.

- **Call:** type `=CUBICEOS.PURE_A(family, comp, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | no unit | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `comp` | range of 3 cells | Pa | Row-major tc (K), pc (Pa), omega | Row-major tc (K), pc (Pa), omega; finite tc,pc > 0, omega in [-1,3] |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0; component alpha root factors must stay >0 |
- **Result:** One cell with a number. Meaning: Attraction a in Pa m⁶/mol².
- **Errors:** `#NUM!` when an input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Scales the critical attraction parameter by alpha.
### `CUBICEOS.PURE_DA_DT`
- **In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.

- **Call:** type `=CUBICEOS.PURE_DA_DT(family, comp, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | no unit | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `comp` | range of 3 cells | Pa | Row-major tc (K), pc (Pa), omega | Row-major tc (K), pc (Pa), omega; finite tc,pc > 0, omega in [-1,3] |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0; component alpha root factors must stay >0 |
- **Result:** One cell with a number. Meaning: The derivative da/dT in Pa m⁶/(mol² K).
- **Errors:** `#NUM!` when an input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Differentiates the attraction rule analytically.
### `CUBICEOS.PURE_B`
- **In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.

- **Call:** type `=CUBICEOS.PURE_B(family, comp)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | no unit | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `comp` | range of 3 cells | Pa | Row-major tc (K), pc (Pa), omega | Row-major tc (K), pc (Pa), omega; finite tc,pc > 0, omega in [-1,3] |
- **Result:** One cell with a number. Meaning: Co-volume b in m³/mol.
- **Errors:** `#NUM!` when a component field breaks a stated rule or the result is not finite. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule or an output value is not finite. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Combines the cubic residual-property terms with stable logarithms.
### `CUBICEOS.Z_ROOTS`
- **In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.

- **Call:** type `=CUBICEOS.Z_ROOTS(family, a, b)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | no unit | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `a` | cell, number | no unit | Reduced attraction A, dimensionless | Reduced attraction A, dimensionless finite >=0 |
| `b` | cell, number | no unit | Reduced co-volume B, dimensionless | Reduced co-volume B, dimensionless finite >0 |
- **Result:** Spills over cells: One row: count, z0, z1, z2. Roots are ascending and > B; unused slots are zero. Meaning: Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots.
- **Errors:** `#NUM!` when a or B breaks a stated rule, no root is greater than B, or a required result is not finite. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Solves the cubic, recovers the smaller roots by deflation, and refines the roots with Newton steps.
### `CUBICEOS.Z_PHASE`
- **In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.

- **Call:** type `=CUBICEOS.Z_PHASE(family, a, b, phase)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | no unit | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `a` | cell, number | no unit | Reduced attraction A, dimensionless | Reduced attraction A, dimensionless finite >=0 |
| `b` | cell, number | no unit | Reduced co-volume B, dimensionless | Reduced co-volume B, dimensionless finite >0 |
| `phase` | cell, whole number | no unit | phase | Dimensionless enum: 0 liquid, 1 vapor, 2 stable (least residual Gibbs) |
- **Result:** One cell with a number. Meaning: One dimensionless compressibility factor Z > B.
- **Errors:** `#NUM!` when a or B breaks a stated rule, no root is greater than B, or a required result is not finite. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when the composition is invalid, c has the wrong length or a nonfinite value, v is nonfinite, or the result is nonfinite. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule or the result is not finite. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when a component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when a component or state input breaks a stated rule or the result is not finite. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when a component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, no finite result exists. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, no finite result exists. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps. `#VALUE!` when the solver does not converge: try values away from the critical point. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps. `#VALUE!` when the solver does not converge: try values away from the critical point. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through. `#VALUE!` when the solver does not converge: try values away from the critical point. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through. `#VALUE!` when the solver does not converge: try values away from the critical point. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, the root factor is not positive, or a computed result is not finite. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, a positive trial entry has zero feed amount, a model calculation fails, or the result is nonfinite. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, a model calculation fails, a trial amount underflows, a result is nonfinite, or a trial exceeds 500 steps. `#VALUE!` when the solver does not converge: try values away from the critical point. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Refines vapor-like and liquid-like Wilson trials by successive substitution.
### `CUBICEOS.SATURATION_PRESSURE`
- **In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.

- **Call:** type `=CUBICEOS.SATURATION_PRESSURE(family, comp, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | no unit | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `comp` | range of 3 cells | Pa | Row-major tc (K), pc (Pa), omega | Row-major tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3] |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0 and <tc |
- **Result:** One cell with a number. Meaning: Saturation pressure in Pa.
- **Errors:** `#NUM!` when an input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. `#VALUE!` when the solver does not converge: try values away from the critical point. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Balances liquid and vapor fugacity with guarded Newton steps in log pressure.
### `CUBICEOS.SATURATION_Z`
- **In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.

- **Call:** type `=CUBICEOS.SATURATION_Z(family, comp, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | no unit | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `comp` | range of 3 cells | Pa | Row-major tc (K), pc (Pa), omega | Row-major tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3] |
| `t` | cell, number | K | Temperature in K | Temperature in K, finite >0 and <tc |
- **Result:** Spills over cells: One column: liquid Z, then vapor Z. Meaning: Two dimensionless Z values in liquid, vapor order.
- **Errors:** `#NUM!` when an input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. `#VALUE!` when the solver does not converge: try values away from the critical point. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Solves saturation pressure, then selects the smallest and largest roots.
### `CUBICEOS.SATURATION_TEMPERATURE`
- **In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.

- **Call:** type `=CUBICEOS.SATURATION_TEMPERATURE(family, comp, p)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, whole number | no unit | family | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78 |
| `comp` | range of 3 cells | Pa | Row-major tc (K), pc (Pa), omega | Row-major tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3] |
| `p` | cell, number | Pa | Pressure in Pa | Pressure in Pa, finite >0 and <pc |
- **Result:** One cell with a number. Meaning: Saturation temperature in K.
- **Errors:** `#NUM!` when an input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. `#VALUE!` when the solver does not converge: try values away from the critical point. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc. `#VALUE!` when the solver does not converge: try values away from the critical point. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc. `#VALUE!` when the solver does not converge: try values away from the critical point. Correct the input that breaks a limit in the table.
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
- **Errors:** `#NUM!` when an input breaks a stated rule, a property is unavailable or nonfinite, or an iteration fails; flash limit is 500 steps. It does not run stability_test and can converge slowly near a critical point. `#VALUE!` when the solver does not converge: try values away from the critical point. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above.
- **Method:** Starts with Wilson log K values and updates them by successive substitution of phase fugacity coefficients.

### `CUBICEOS.ALPHA_DERIVS`
- **In plain words:** Return the alpha function and its first two temperature derivatives.

- **Call:** type `=CUBICEOS.ALPHA_DERIVS(form, tc, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `form` | range | see meaning | Row: code (0 RK1949, 1 Twu, 2 Mathias-Copeman), then three parameters; dimensionless. | Row: code (0 RK1949, 1 Twu, 2 Mathias-Copeman), then three parameters; dimensionless. |
| `tc` | cell, number | K | Critical temperature in K, finite >0. | Critical temperature in K, finite >0. |
| `t` | cell, number | K | c Critical temperature in K, finite >0. | c Critical temperature in K, finite >0. |
- **Result:** Spills over cells as one row of numbers. Return the alpha function and its first two temperature derivatives.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against tests/data/alpha.tsv by wasm/tests/alpha_functions.mjs.
- **Method:** Calls the same core function as the C interface through the WebAssembly module.

### `CUBICEOS.PURE_A_DERIVS`
- **In plain words:** Return a pure-component attraction parameter a(T) and its first two derivatives.

- **Call:** type `=CUBICEOS.PURE_A_DERIVS(family, form, comp, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, number | see meaning | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. |
| `form` | range | see meaning | Row: alpha form code, then three parameters. | Row: alpha form code, then three parameters. |
| `comp` | range | see meaning | Row-major tc (K), pc (Pa), omega. | Row-major tc (K), pc (Pa), omega. |
| `t` | cell, number | K | Temperature in K, finite >0. | Temperature in K, finite >0. |
- **Result:** Spills over cells as one row of numbers. Return a pure-component attraction parameter a(T) and its first two derivatives.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against tests/data/alpha.tsv by wasm/tests/alpha_functions.mjs.
- **Method:** Calls the same core function as the C interface through the WebAssembly module.

### `CUBICEOS.PRESSURE_ALPHA`
- **In plain words:** Return the pressure of a pure component with a chosen alpha form.

- **Call:** type `=CUBICEOS.PRESSURE_ALPHA(family, form, comp, t, v)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, number | see meaning | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. |
| `form` | range | see meaning | Row: alpha form code, then three parameters. | Row: alpha form code, then three parameters. |
| `comp` | range | see meaning | Row-major tc (K), pc (Pa), omega. | Row-major tc (K), pc (Pa), omega. |
| `t` | cell, number | K | Temperature in K, finite >0. | Temperature in K, finite >0. |
| `v` | cell, number | m^3/mol | Molar volume in m^3/mol, finite >0. | Molar volume in m^3/mol, finite >0. |
- **Result:** One number in the cell. Return the pressure of a pure component with a chosen alpha form.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against tests/data/alpha.tsv by wasm/tests/alpha_functions.mjs.
- **Method:** Calls the same core function as the C interface through the WebAssembly module.

### `CUBICEOS.Z_ALPHA`
- **In plain words:** Return the compressibility factor of a pure component with a chosen alpha form.

- **Call:** type `=CUBICEOS.Z_ALPHA(family, form, comp, t, p, phase)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, number | see meaning | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. |
| `form` | range | see meaning | Row: alpha form code, then three parameters. | Row: alpha form code, then three parameters. |
| `comp` | range | see meaning | Row-major tc (K), pc (Pa), omega. | Row-major tc (K), pc (Pa), omega. |
| `t` | cell, number | K | Temperature in K, finite >0. | Temperature in K, finite >0. |
| `p` | cell, number | Pa | Pressure in Pa, finite >0. | Pressure in Pa, finite >0. |
| `phase` | cell, number | see meaning | Dimensionless enum: 0 liquid, 1 vapor, 2 stable. | Dimensionless enum: 0 liquid, 1 vapor, 2 stable. |
- **Result:** One number in the cell. Return the compressibility factor of a pure component with a chosen alpha form.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against tests/data/alpha.tsv by wasm/tests/alpha_functions.mjs.
- **Method:** Calls the same core function as the C interface through the WebAssembly module.

### `CUBICEOS.LN_PHI_ALPHA`
- **In plain words:** Return the log fugacity coefficient of a pure component with a chosen alpha form.

- **Call:** type `=CUBICEOS.LN_PHI_ALPHA(family, form, comp, t, p, phase)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `family` | cell, number | see meaning | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. |
| `form` | range | see meaning | Row: alpha form code, then three parameters. | Row: alpha form code, then three parameters. |
| `comp` | range | see meaning | Row-major tc (K), pc (Pa), omega. | Row-major tc (K), pc (Pa), omega. |
| `t` | cell, number | K | Temperature in K, finite >0. | Temperature in K, finite >0. |
| `p` | cell, number | Pa | Pressure in Pa, finite >0. | Pressure in Pa, finite >0. |
| `phase` | cell, number | see meaning | Dimensionless enum: 0 liquid, 1 vapor, 2 stable. | Dimensionless enum: 0 liquid, 1 vapor, 2 stable. |
- **Result:** Spills over cells as one row of numbers. Return the log fugacity coefficient of a pure component with a chosen alpha form.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against tests/data/alpha.tsv by wasm/tests/alpha_functions.mjs.
- **Method:** Calls the same core function as the C interface through the WebAssembly module.

### `CUBICEOS.MIXTURE_PRESSURE_ALPHA`
- **In plain words:** Return the pressure of a mixture with one alpha form for each component.

- **Call:** type `=CUBICEOS.MIXTURE_PRESSURE_ALPHA(mix, forms, x, t, v)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range | see meaning | Rows: family,tc,pc,omega, optional kij row. | Rows: family,tc,pc,omega, optional kij row. |
| `forms` | range | see meaning | One row per component: alpha form code, then three parameters. | One row per component: alpha form code, then three parameters. |
| `x` | range | see meaning | Dimensionless amounts, finite >=0, finite positive sum, one per component. | Dimensionless amounts, finite >=0, finite positive sum, one per component. |
| `t` | cell, number | K | Temperature in K, finite >0. | Temperature in K, finite >0. |
| `v` | cell, number | m^3/mol | Molar volume in m^3/mol, finite >0. | Molar volume in m^3/mol, finite >0. |
- **Result:** One number in the cell. Return the pressure of a mixture with one alpha form for each component.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against tests/data/alpha.tsv by wasm/tests/alpha_functions.mjs.
- **Method:** Calls the same core function as the C interface through the WebAssembly module.

### `CUBICEOS.MIXTURE_Z_ALPHA`
- **In plain words:** Return the compressibility factor of a mixture with one alpha form for each component.

- **Call:** type `=CUBICEOS.MIXTURE_Z_ALPHA(mix, forms, x, t, p, phase)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range | see meaning | Rows: family,tc,pc,omega, optional kij row. | Rows: family,tc,pc,omega, optional kij row. |
| `forms` | range | see meaning | One row per component: alpha form code, then three parameters. | One row per component: alpha form code, then three parameters. |
| `x` | range | see meaning | Dimensionless amounts, finite >=0, finite positive sum, one per component. | Dimensionless amounts, finite >=0, finite positive sum, one per component. |
| `t` | cell, number | K | Temperature in K, finite >0. | Temperature in K, finite >0. |
| `p` | cell, number | Pa | Pressure in Pa, finite >0. | Pressure in Pa, finite >0. |
| `phase` | cell, number | see meaning | Dimensionless enum: 0 liquid, 1 vapor, 2 stable. | Dimensionless enum: 0 liquid, 1 vapor, 2 stable. |
- **Result:** One number in the cell. Return the compressibility factor of a mixture with one alpha form for each component.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against tests/data/alpha.tsv by wasm/tests/alpha_functions.mjs.
- **Method:** Calls the same core function as the C interface through the WebAssembly module.

### `CUBICEOS.MIXTURE_LN_PHI_ALPHA`
- **In plain words:** Return the log fugacity coefficients of a mixture with one alpha form for each component.

- **Call:** type `=CUBICEOS.MIXTURE_LN_PHI_ALPHA(mix, forms, x, t, p, phase)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range | see meaning | Rows: family,tc,pc,omega, optional kij row. | Rows: family,tc,pc,omega, optional kij row. |
| `forms` | range | see meaning | One row per component: alpha form code, then three parameters. | One row per component: alpha form code, then three parameters. |
| `x` | range | see meaning | Dimensionless amounts, finite >=0, finite positive sum, one per component. | Dimensionless amounts, finite >=0, finite positive sum, one per component. |
| `t` | cell, number | K | Temperature in K, finite >0. | Temperature in K, finite >0. |
| `p` | cell, number | Pa | Pressure in Pa, finite >0. | Pressure in Pa, finite >0. |
| `phase` | cell, number | see meaning | Dimensionless enum: 0 liquid, 1 vapor, 2 stable. | Dimensionless enum: 0 liquid, 1 vapor, 2 stable. |
- **Result:** Spills over cells as one row of numbers. Return the log fugacity coefficients of a mixture with one alpha form for each component.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against tests/data/alpha.tsv by wasm/tests/alpha_functions.mjs.
- **Method:** Calls the same core function as the C interface through the WebAssembly module.

### `CUBICEOS.GE_PARAMS`
- **In plain words:** Return a and b of an excess-Gibbs mixing rule.

- **Call:** type `=CUBICEOS.GE_PARAMS(method, family, comps, ka, kb, kc, x, t, ge, lg)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | cell, number | see meaning | Dimensionless enum: 0 van der Waals asymmetric, 1 Huron-Vidal, 2 Wong-Sandler. | Dimensionless enum: 0 van der Waals asymmetric, 1 Huron-Vidal, 2 Wong-Sandler. |
| `family` | cell, number | see meaning | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. |
| `comps` | range | see meaning | Rows: tc (K), pc (Pa), omega. | Rows: tc (K), pc (Pa), omega. |
| `ka` | range | see meaning | kij constant term A, empty or n*n values. | kij constant term A, empty or n*n values. |
| `kb` | range | see meaning | kij term B per K, empty or n*n values. | kij term B per K, empty or n*n values. |
| `kc` | range | K | kij term C in K, empty or n*n values. | kij term C in K, empty or n*n values. |
| `x` | range | see meaning | Dimensionless amounts, one per component. | Dimensionless amounts, one per component. |
| `t` | cell, number | K | Temperature in K, finite >0. | Temperature in K, finite >0. |
| `ge` | cell, number | J/mol | Excess Gibbs energy in J/mol. | Excess Gibbs energy in J/mol. |
| `lg` | range | see meaning | Log activity coefficients, one per component (dimensionless). | Log activity coefficients, one per component (dimensionless). |
- **Result:** Spills over cells as one row of numbers. Return a and b of an excess-Gibbs mixing rule.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against tests/data/alpha.tsv by wasm/tests/alpha_functions.mjs.
- **Method:** Calls the same core function as the C interface through the WebAssembly module.

### `CUBICEOS.GE_LN_PHI`
- **In plain words:** Return the log fugacity coefficients of an excess-Gibbs mixing rule.

- **Call:** type `=CUBICEOS.GE_LN_PHI(method, family, comps, ka, kb, kc, x, t, p, phase, ge, lg)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | cell, number | see meaning | Dimensionless enum: 0 van der Waals asymmetric, 1 Huron-Vidal, 2 Wong-Sandler. | Dimensionless enum: 0 van der Waals asymmetric, 1 Huron-Vidal, 2 Wong-Sandler. |
| `family` | cell, number | see meaning | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. |
| `comps` | range | see meaning | Rows: tc (K), pc (Pa), omega. | Rows: tc (K), pc (Pa), omega. |
| `ka` | range | see meaning | kij constant term A, empty or n*n values. | kij constant term A, empty or n*n values. |
| `kb` | range | see meaning | kij term B per K, empty or n*n values. | kij term B per K, empty or n*n values. |
| `kc` | range | K | kij term C in K, empty or n*n values. | kij term C in K, empty or n*n values. |
| `x` | range | see meaning | Dimensionless amounts, one per component. | Dimensionless amounts, one per component. |
| `t` | cell, number | K | Temperature in K, finite >0. | Temperature in K, finite >0. |
| `p` | cell, number | Pa | Pressure in Pa, finite >0. | Pressure in Pa, finite >0. |
| `phase` | cell, number | see meaning | Dimensionless enum: 0 liquid, 1 vapor, 2 stable. | Dimensionless enum: 0 liquid, 1 vapor, 2 stable. |
| `ge` | cell, number | J/mol | Excess Gibbs energy in J/mol. | Excess Gibbs energy in J/mol. |
| `lg` | range | see meaning | Log activity coefficients, one per component (dimensionless). | Log activity coefficients, one per component (dimensionless). |
- **Result:** Spills over cells as one row of numbers. Return the log fugacity coefficients of an excess-Gibbs mixing rule.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against tests/data/alpha.tsv by wasm/tests/alpha_functions.mjs.
- **Method:** Calls the same core function as the C interface through the WebAssembly module.

### `CUBICEOS.KIJ_VALUE`
- **In plain words:** Return kij = A + B t + C / t for one pair of components.

- **Call:** type `=CUBICEOS.KIJ_VALUE(n, ka, kb, kc, i, j, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | cell, number | see meaning | Component count, whole number >0. | Component count, whole number >0. |
| `ka` | range | see meaning | kij constant term A, empty or n*n values. | kij constant term A, empty or n*n values. |
| `kb` | range | see meaning | kij term B per K, empty or n*n values. | kij term B per K, empty or n*n values. |
| `kc` | range | K | kij term C in K, empty or n*n values. | kij term C in K, empty or n*n values. |
| `i` | cell, number | see meaning | Row index from 0, below n. | Row index from 0, below n. |
| `j` | cell, number | see meaning | Column index from 0, below n. | Column index from 0, below n. |
| `t` | cell, number | K | Temperature in K, finite >0. | Temperature in K, finite >0. |
- **Result:** One number in the cell. Return kij = A + B t + C / t for one pair of components.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against tests/data/alpha.tsv by wasm/tests/alpha_functions.mjs.
- **Method:** Calls the same core function as the C interface through the WebAssembly module.

### `CUBICEOS.PT_FLASH_STABLE`
- **In plain words:** Solve phase equilibrium at fixed temperature and pressure with the stability screen.

- **Call:** type `=CUBICEOS.PT_FLASH_STABLE(mix, z, t, p)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range | see meaning | Rows: family,tc,pc,omega, optional kij row. | Rows: family,tc,pc,omega, optional kij row. |
| `z` | range | see meaning | Dimensionless amounts, finite >=0, finite positive sum, one per component. | Dimensionless amounts, finite >=0, finite positive sum, one per component. |
| `t` | cell, number | K | Temperature in K, finite >0. | Temperature in K, finite >0. |
| `p` | cell, number | Pa | Pressure in Pa, finite >0. | Pressure in Pa, finite >0. |
- **Result:** Spills over cells as one row of numbers. Solve phase equilibrium at fixed temperature and pressure with the stability screen.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against tests/data/alpha.tsv by wasm/tests/alpha_functions.mjs.
- **Method:** Calls the same core function as the C interface through the WebAssembly module.

### `CUBICEOS.PH_FLASH`
- **In plain words:** Find the temperature and phases at fixed pressure and molar enthalpy.

- **Call:** type `=CUBICEOS.PH_FLASH(mix, z, cp, ref, p, h, t_min, t_max)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range | see meaning | Rows: family,tc,pc,omega, optional kij row. | Rows: family,tc,pc,omega, optional kij row. |
| `z` | range | see meaning | Dimensionless amounts, finite >=0, finite positive sum, one per component. | Dimensionless amounts, finite >=0, finite positive sum, one per component. |
| `cp` | range | see meaning | Ideal-gas Cp coefficients in J/mol/K, one row of three for each component. | Ideal-gas Cp coefficients in J/mol/K, one row of three for each component. |
| `ref` | range | see meaning | Reference values, one row of four for each component: T in K, P in Pa, enthalpy in J/mol, entropy in J/mol/K. | Reference values, one row of four for each component: T in K, P in Pa, enthalpy in J/mol, entropy in J/mol/K. |
| `p` | cell, number | see meaning | Pressure in Pa, finite >0. | Pressure in Pa, finite >0. |
| `h` | cell, number | see meaning | Target molar enthalpy in J/mol. | Target molar enthalpy in J/mol. |
| `t_min` | cell, number | see meaning | Lowest temperature to search in K, finite >0. | Lowest temperature to search in K, finite >0. |
| `t_max` | cell, number | see meaning | Highest temperature to search in K, finite, above t_min. | Highest temperature to search in K, finite, above t_min. |
- **Result:** Spills over cells. One row: T in K, phase, v, z_liquid, z_vapor, iterations, all x, all y.

### `CUBICEOS.PS_FLASH`
- **In plain words:** Find the temperature and phases at fixed pressure and molar entropy.

- **Call:** type `=CUBICEOS.PS_FLASH(mix, z, cp, ref, p, s, t_min, t_max)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range | see meaning | Rows: family,tc,pc,omega, optional kij row. | Rows: family,tc,pc,omega, optional kij row. |
| `z` | range | see meaning | Dimensionless amounts, finite >=0, finite positive sum, one per component. | Dimensionless amounts, finite >=0, finite positive sum, one per component. |
| `cp` | range | see meaning | Ideal-gas Cp coefficients in J/mol/K, one row of three for each component. | Ideal-gas Cp coefficients in J/mol/K, one row of three for each component. |
| `ref` | range | see meaning | Reference values, one row of four for each component: T in K, P in Pa, enthalpy in J/mol, entropy in J/mol/K. | Reference values, one row of four for each component: T in K, P in Pa, enthalpy in J/mol, entropy in J/mol/K. |
| `p` | cell, number | see meaning | Pressure in Pa, finite >0. | Pressure in Pa, finite >0. |
| `s` | cell, number | see meaning | Target molar entropy in J/mol/K. | Target molar entropy in J/mol/K. |
| `t_min` | cell, number | see meaning | Lowest temperature to search in K, finite >0. | Lowest temperature to search in K, finite >0. |
| `t_max` | cell, number | see meaning | Highest temperature to search in K, finite, above t_min. | Highest temperature to search in K, finite, above t_min. |
- **Result:** Spills over cells. One row: T in K, phase, v, z_liquid, z_vapor, iterations, all x, all y.

### `CUBICEOS.CRITICAL_POINT`
- **In plain words:** Find the critical point of a mixture.

- **Call:** type `=CUBICEOS.CRITICAL_POINT(mix, z)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range | see meaning | Rows: family,tc,pc,omega, optional kij row. | Rows: family,tc,pc,omega, optional kij row. |
| `z` | range | see meaning | Dimensionless amounts, finite >0, one per component. | Dimensionless amounts, finite >0, one per component. |
- **Result:** Spills over cells. One row: T in K, P in Pa, V in m^3/mol.

### `CUBICEOS.CRITICAL_POINT_FROM`
- **In plain words:** Find the critical point of a mixture from a start temperature and volume.

- **Call:** type `=CUBICEOS.CRITICAL_POINT_FROM(mix, z, t_guess, v_guess)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range | see meaning | Rows: family,tc,pc,omega, optional kij row. | Rows: family,tc,pc,omega, optional kij row. |
| `z` | range | see meaning | Dimensionless amounts, finite >0, one per component. | Dimensionless amounts, finite >0, one per component. |
| `t_guess` | cell, number | see meaning | Start temperature in K, finite >0. | Start temperature in K, finite >0. |
| `v_guess` | cell, number | see meaning | Start volume in m^3/mol, finite >0. | Start volume in m^3/mol, finite >0. |
- **Result:** Spills over cells. One row: T in K, P in Pa, V in m^3/mol.

### `CUBICEOS.PHASE_ENVELOPE`
- **In plain words:** Trace the bubble curve of a mixture with 8 points.

- **Call:** type `=CUBICEOS.PHASE_ENVELOPE(mix, z, t)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range | see meaning | Rows: family,tc,pc,omega, optional kij row. | Rows: family,tc,pc,omega, optional kij row. |
| `z` | range | see meaning | Dimensionless amounts, finite >=0, finite positive sum, one per component. | Dimensionless amounts, finite >=0, finite positive sum, one per component. |
| `t` | cell, number | see meaning | Start temperature in K, finite >0. | Start temperature in K, finite >0. |
- **Result:** Spills over cells. 8 rows: T in K, P in Pa, Z liquid, Z vapor, then one incipient fraction for each component.

### `CUBICEOS.PHASE_ENVELOPE_WITH_OPTIONS`
- **In plain words:** Trace one branch of the phase envelope with chosen step and number of points.

- **Call:** type `=CUBICEOS.PHASE_ENVELOPE_WITH_OPTIONS(mix, z, t, branch, step, points)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range | see meaning | Rows: family,tc,pc,omega, optional kij row. | Rows: family,tc,pc,omega, optional kij row. |
| `z` | range | see meaning | Dimensionless amounts, finite >=0, finite positive sum, one per component. | Dimensionless amounts, finite >=0, finite positive sum, one per component. |
| `t` | cell, number | see meaning | Start temperature in K, finite >0. | Start temperature in K, finite >0. |
| `branch` | cell, number | see meaning | 0 for the bubble curve, 1 for the dew curve. | 0 for the bubble curve, 1 for the dew curve. |
| `step` | cell, number | see meaning | Largest step in the log coordinates, greater than 0 and at most 1. | Largest step in the log coordinates, greater than 0 and at most 1. |
| `points` | cell, number | see meaning | Number of points, 1 to 1024. | Number of points, 1 to 1024. |
- **Result:** Spills over cells. One row for each point: T in K, P in Pa, Z liquid, Z vapor, then one incipient fraction for each component.

### `CUBICEOS.FULL_PHASE_ENVELOPE`
- **In plain words:** Trace the full phase envelope with the critical point and the two extreme points.

- **Call:** type `=CUBICEOS.FULL_PHASE_ENVELOPE(mix, z, t, step, points)` in a cell.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range | see meaning | Rows: family,tc,pc,omega, optional kij row. | Rows: family,tc,pc,omega, optional kij row. |
| `z` | range | see meaning | Dimensionless amounts, finite >=0, finite positive sum, one per component. | Dimensionless amounts, finite >=0, finite positive sum, one per component. |
| `t` | cell, number | see meaning | Start temperature in K, finite >0. | Start temperature in K, finite >0. |
| `step` | cell, number | see meaning | Largest step in the log coordinates, greater than 0 and at most 1. | Largest step in the log coordinates, greater than 0 and at most 1. |
| `points` | cell, number | see meaning | Largest number of points of each branch, 1 to 511. | Largest number of points of each branch, 1 to 511. |
- **Result:** Spills over cells. One row for each point, then one last row with eleven values: the critical T, P and V, then T, P, Z liquid and Z vapor at the highest temperature and at the highest pressure.

### `CUBICEOS.PH_FLASH`
- **In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar enthalpy.

- **Call:** type `=CUBICEOS.PH_FLASH(mix, z, cp, ref, p, h, t_min, t_max)` in a cell. XLL only.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range | see meaning | Components and kij in the same layout as PT_FLASH. | Components and kij in the same layout as PT_FLASH. |
| `z` | range | no unit | Amounts of the feed, one per component. | Amounts of the feed, one per component. |
| `cp` | range | J/mol/K | Three ideal-gas Cp coefficients for each component. | Three ideal-gas Cp coefficients for each component. |
| `ref` | range | see meaning | Four reference values for each component: T in K, P in Pa, enthalpy in J/mol, entropy in J/mol/K. | Four reference values for each component: T in K, P in Pa, enthalpy in J/mol, entropy in J/mol/K. |
| `p` | cell, number | Pa | Pressure, finite and greater than 0. | Pressure, finite and greater than 0. |
| `h` | cell, number | J/mol | Target molar enthalpy. | Target molar enthalpy. |
| `t_min` | cell, number | K | Lowest temperature to search. | Lowest temperature to search. |
| `t_max` | cell, number | K | Highest temperature to search. | Highest temperature to search. |
- **Result:** Spills over cells as one row: T in K, phase, V, Z liquid, Z vapor, iterations, then x and y.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against the reference data by excel-xll/tests/energy_checks.h.
- **Method:** Calls the same core function as the C interface.

### `CUBICEOS.PS_FLASH`
- **In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar entropy.

- **Call:** type `=CUBICEOS.PS_FLASH(mix, z, cp, ref, p, s, t_min, t_max)` in a cell. XLL only.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range | see meaning | Components and kij in the same layout as PT_FLASH. | Components and kij in the same layout as PT_FLASH. |
| `z` | range | no unit | Amounts of the feed, one per component. | Amounts of the feed, one per component. |
| `cp` | range | J/mol/K | Three ideal-gas Cp coefficients for each component. | Three ideal-gas Cp coefficients for each component. |
| `ref` | range | see meaning | Four reference values for each component: T in K, P in Pa, enthalpy in J/mol, entropy in J/mol/K. | Four reference values for each component: T in K, P in Pa, enthalpy in J/mol, entropy in J/mol/K. |
| `p` | cell, number | Pa | Pressure, finite and greater than 0. | Pressure, finite and greater than 0. |
| `s` | cell, number | J/mol/K | Target molar entropy. | Target molar entropy. |
| `t_min` | cell, number | K | Lowest temperature to search. | Lowest temperature to search. |
| `t_max` | cell, number | K | Highest temperature to search. | Highest temperature to search. |
- **Result:** Spills over cells as one row: T in K, phase, V, Z liquid, Z vapor, iterations, then x and y.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against the reference data by excel-xll/tests/energy_checks.h.
- **Method:** Calls the same core function as the C interface.

### `CUBICEOS.CRITICAL_POINT`
- **In plain words:** Finds the temperature, pressure and molar volume where the two phases of a mixture become identical.

- **Call:** type `=CUBICEOS.CRITICAL_POINT(mix, z)` in a cell. XLL only.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range | see meaning | Components and kij in the same layout as PT_FLASH. | Components and kij in the same layout as PT_FLASH. |
| `z` | range | no unit | Amounts of the feed, one per component. | Amounts of the feed, one per component. |
- **Result:** Spills over cells as one row: T in K, P in Pa, V in m^3/mol.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against the reference data by excel-xll/tests/energy_checks.h.
- **Method:** Calls the same core function as the C interface.

### `CUBICEOS.CRITICAL_POINT_FROM`
- **In plain words:** Finds the critical point of a mixture from your temperature and volume estimate.

- **Call:** type `=CUBICEOS.CRITICAL_POINT_FROM(mix, z, t_guess, v_guess)` in a cell. XLL only.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range | see meaning | Components and kij in the same layout as PT_FLASH. | Components and kij in the same layout as PT_FLASH. |
| `z` | range | no unit | Amounts of the feed, one per component. | Amounts of the feed, one per component. |
| `t_guess` | cell, number | K | Start temperature, finite and greater than 0. | Start temperature, finite and greater than 0. |
| `v_guess` | cell, number | m^3/mol | Start volume, finite and greater than 0. | Start volume, finite and greater than 0. |
- **Result:** Spills over cells as one row: T in K, P in Pa, V in m^3/mol.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against the reference data by excel-xll/tests/energy_checks.h.
- **Method:** Calls the same core function as the C interface.

### `CUBICEOS.PHASE_ENVELOPE`
- **In plain words:** Follows a chosen number of points where a fixed liquid mixture begins to form vapor.

- **Call:** type `=CUBICEOS.PHASE_ENVELOPE(mix, z, t)` in a cell. XLL only.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range | see meaning | Components and kij in the same layout as PT_FLASH. | Components and kij in the same layout as PT_FLASH. |
| `z` | range | no unit | Amounts of the feed, one per component. | Amounts of the feed, one per component. |
| `t` | cell, number | K | Start temperature, finite and greater than 0. | Start temperature, finite and greater than 0. |
- **Result:** Spills over cells as 8 rows: T in K, P in Pa, Z liquid, Z vapor, then one incipient fraction for each component.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against the reference data by excel-xll/tests/energy_checks.h.
- **Method:** Calls the same core function as the C interface.

### `CUBICEOS.PHASE_ENVELOPE_WITH_OPTIONS`
- **In plain words:** Follows part of a bubble or dew curve, with a chosen direction, step size and number of points.

- **Call:** type `=CUBICEOS.PHASE_ENVELOPE_WITH_OPTIONS(mix, z, t, branch, step, points)` in a cell. XLL only.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range | see meaning | Components and kij in the same layout as PT_FLASH. | Components and kij in the same layout as PT_FLASH. |
| `z` | range | no unit | Amounts of the feed, one per component. | Amounts of the feed, one per component. |
| `t` | cell, number | K | Start temperature, finite and greater than 0. | Start temperature, finite and greater than 0. |
| `branch` | cell, number | no unit | 0 for the bubble curve, 1 for the dew curve. | 0 for the bubble curve, 1 for the dew curve. |
| `step` | cell, number | no unit | Largest step in the log coordinates, greater than 0 and at most 1. | Largest step in the log coordinates, greater than 0 and at most 1. |
| `points` | cell, number | count | Number of points, 1 to 1024. | Number of points, 1 to 1024. |
- **Result:** Spills over cells as one row for each point, in the layout of PHASE_ENVELOPE.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against the reference data by excel-xll/tests/energy_checks.h.
- **Method:** Calls the same core function as the C interface.

### `CUBICEOS.FULL_PHASE_ENVELOPE`
- **In plain words:** Joins the bubble and dew curves at the critical point and refines their highest temperature and pressure.

- **Call:** type `=CUBICEOS.FULL_PHASE_ENVELOPE(mix, z, t, step, points)` in a cell. XLL only.
- **Inputs:** each argument is a cell or a range. Text, blank and error cells are not numbers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mix` | range | see meaning | Components and kij in the same layout as PT_FLASH. | Components and kij in the same layout as PT_FLASH. |
| `z` | range | no unit | Amounts of the feed, one per component. | Amounts of the feed, one per component. |
| `t` | cell, number | K | Start temperature, finite and greater than 0. | Start temperature, finite and greater than 0. |
| `step` | cell, number | no unit | Largest step in the log coordinates, greater than 0 and at most 1. | Largest step in the log coordinates, greater than 0 and at most 1. |
| `points` | cell, number | count | Largest number of points of each branch, 1 to 511. | Largest number of points of each branch, 1 to 511. |
- **Result:** Spills over cells as one row for each point, in the layout of PHASE_ENVELOPE, then one last row with eleven values: the critical T, P and V, then T, P, Z liquid and Z vapor at the highest temperature and at the highest pressure. The other cells of the last row are #N/A.
- **Errors:** `#NUM!` when an input breaks a stated rule or no result exists. `#VALUE!` when the solver does not converge. Correct the input that breaks a limit in the table.
- **Example:** No printed result is recorded for this function yet. Use the formula form above. The values are checked against the reference data by excel-xll/tests/energy_checks.h.
- **Method:** Calls the same core function as the C interface.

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

## Uncertainty

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use this and what the standard deviation means.

Existing formulas do not change. A function with a name that ends in `_U` is a separate function
for a measured input. The same name cannot do both, because a cell holds one number.

Plain formula and `_U` formula, side by side. Here `comp` is the row `{190.564,4599200,0.01142}`
and `comp_sd` is a row of three standard deviations (tc in K, pc in Pa, omega):

```text
=CUBICEOS.SATURATION_PRESSURE(2, comp, 150)
=CUBICEOS.SATURATION_PRESSURE_U(2, comp, 150, comp_sd, 0.5)
```

The `_U` arguments are the inputs in the plain order, then one standard deviation for each real
input in the same order. A component has three standard deviations in one range. Choices
(`family`, `form`, `phase`) are exact and have no standard deviation. An empty standard deviation
cell counts as 0. The result has one row for each output, and each row has three cells: value,
std_dev and note. The note cell is empty, or it has the near_limit warning as text. An output that
is unavailable has `#N/A` in the first two cells and the reason in the note cell. A refused call
(bad input, a standard deviation that is negative, infinite or NaN) gives `#NUM!` with the reason
in the error text. The value cell has the same bits as the plain call. The tests compare the
functions with `tests/data/uncertain_reference.tsv`.

| Excel name | Arguments | Result rows |
|---|---|---|
| `CUBICEOS.M_FACTOR_U` | family, omega, omega_sd | value, std_dev, note |
| `CUBICEOS.ALPHA_U` | family, omega, tr, omega_sd, tr_sd | value, std_dev, note |
| `CUBICEOS.PURE_A_U` | family, comp, t, comp_sd, t_sd | value, std_dev, note |
| `CUBICEOS.PURE_DA_DT_U` | family, comp, t, comp_sd, t_sd | value, std_dev, note |
| `CUBICEOS.PURE_B_U` | family, comp, comp_sd | value, std_dev, note |
| `CUBICEOS.WILSON_K_U` | comp, t, p, comp_sd, t_sd, p_sd | value, std_dev, note |
| `CUBICEOS.WILSON_LN_K_U` | comp, t, p, comp_sd, t_sd, p_sd | value, std_dev, note |
| `CUBICEOS.WILSON_PRESSURE_U` | comp, t, comp_sd, t_sd | value, std_dev, note |
| `CUBICEOS.LN_PHI_SHIFT_U` | c, t, p, c_sd, t_sd, p_sd | value, std_dev, note |
| `CUBICEOS.Z_ROOTS_U` | family, A, B, A_sd, B_sd | one row for each root |
| `CUBICEOS.Z_PHASE_U` | family, A, B, phase, A_sd, B_sd | value, std_dev, note |
| `CUBICEOS.ALPHA_DERIVS_U` | form, tc, t, tc_sd, t_sd | three rows: alpha, d/dT, d2/dT2 |
| `CUBICEOS.PURE_A_DERIVS_U` | family, form, comp, t, comp_sd, t_sd | three rows: a, da/dT, d2a/dT2 |
| `CUBICEOS.PRESSURE_ALPHA_U` | family, form, comp, t, v, comp_sd, t_sd, v_sd | value, std_dev, note |
| `CUBICEOS.Z_ALPHA_U` | family, form, comp, t, p, phase, comp_sd, t_sd, p_sd | value, std_dev, note |
| `CUBICEOS.LN_PHI_ALPHA_U` | family, form, comp, t, p, phase, comp_sd, t_sd, p_sd | two rows: ln phi, Z |
| `CUBICEOS.SATURATION_PRESSURE_U` | family, comp, t, comp_sd, t_sd | value, std_dev, note |
| `CUBICEOS.SATURATION_Z_U` | family, comp, t, comp_sd, t_sd | two rows: liquid, vapor |
| `CUBICEOS.SATURATION_TEMPERATURE_U` | family, comp, p, comp_sd, p_sd | value, std_dev (K), note |

A function that Excel does not have today has no `_U` function. The functions that take mixtures,
arrays or callbacks are not in scope; they are listed in `docs/uncertainty-scope.md`.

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

Run `nice -n 10 tools/gate.sh` from the repository root. Its Excel steps check the generated metadata, `tsc --strict`, eslint and prettier, the manifest, every `excel/tests/*.test.ts` over the wasm module (fixture replay, spill shapes, registration, build checks and the documentation example), and the local add-in build.

Unavailable tools or the wasm target print SKIPPED; a complete successful gate ends in `GATE GREEN`.
Lint exceptions use only `// eslint-disable-next-line <rule> -- <reason>`, naming the rule and a
concrete reason. No exception is needed for the example or its documentation tests.

After building wasm, run the documentation checks alone:

```sh
RICEMATH_CUBIC_EOS_WASM="$PWD/target/wasm/ricemath_cubic_eos_wasm.wasm" \
  node --experimental-strip-types --test excel/tests/docs.test.ts
```

The checks execute the example, compare every output line with the block below, and require a table entry for every generated id. A mutation check changes each
output line in memory and verifies that the assertion names the differing line.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
