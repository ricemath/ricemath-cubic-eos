# Excel add-in

## Status

The Office.js custom functions, generated metadata, shared runtime and local build are present.
Nothing is published: no AppSource listing or npm package. The native XLL chain follows this
Office.js chain. The add-in package is private.

## Functions

Use the namespace `CUBICEOS`, for example `=CUBICEOS.OMEGA_A(2)`. All calculations use double
precision (`f64`) only; there is no Excel `f32` selector. The crate supplies no component data.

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

| Excel name (id after the dot) | Arguments in order: units and ranges | Rust function |
|---|---|---|
| `CUBICEOS.OMEGA_A` | `family`: Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | `eos::omega_a` |
| `CUBICEOS.OMEGA_B` | `family`: Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78. | `eos::omega_b` |
| `CUBICEOS.M_FACTOR` | `family`: Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.<br>`omega`: Dimensionless acentric factor, finite in [-1, 3]. | `eos::m_factor` |
| `CUBICEOS.ALPHA` | `family`: Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.<br>`omega`: Dimensionless acentric factor, finite in [-1, 3].<br>`tr`: Dimensionless T/Tc, finite > 0; 1 + m (1 - sqrt(tr)) must be > 0. | `eos::alpha` |
| `CUBICEOS.PURE_A` | `family`: Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.<br>`comp`: Row-major tc (K), pc (Pa), omega; finite tc,pc > 0, omega in [-1,3].<br>`t`: Temperature in K, finite >0; component alpha root factors must stay >0. | `eos::pure_a` |
| `CUBICEOS.PURE_DA_DT` | `family`: Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.<br>`comp`: Row-major tc (K), pc (Pa), omega; finite tc,pc > 0, omega in [-1,3].<br>`t`: Temperature in K, finite >0; component alpha root factors must stay >0. | `eos::pure_da_dt` |
| `CUBICEOS.PURE_B` | `family`: Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.<br>`comp`: Row-major tc (K), pc (Pa), omega; finite tc,pc > 0, omega in [-1,3]. | `eos::pure_b` |
| `CUBICEOS.MIXTURE_PARAMS` | `mix`: Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.<br>`x`: Dimensionless amounts, finite >=0, finite positive sum, one per component.<br>`t`: Temperature in K, finite >0; component alpha root factors must stay >0. | `mixing::mixture_params` |
| `CUBICEOS.MIXTURE_D2A_DT2` | `mix`: Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.<br>`x`: Dimensionless amounts, finite >=0, finite positive sum, one per component.<br>`t`: Temperature in K, finite >0; component alpha root factors must stay >0. | `mixing::mixture_d2a_dt2` |
| `CUBICEOS.RACHFORD_RICE` | `z`: Dimensionless amounts, finite >=0, finite positive sum, one per component.<br>`k`: Dimensionless K range, one finite >0 per feed entry; for fraction solving, straddle 1 over positive feed. | `rachford_rice::rachford_rice` |
| `CUBICEOS.PHASE_COMPOSITIONS` | `z`: Dimensionless amounts, finite >=0, finite positive sum, one per component.<br>`k`: Dimensionless K range, one finite >0 per feed entry; for fraction solving, straddle 1 over positive feed.<br>`v`: Dimensionless finite vapor fraction; 1+v(K-1)>0 over positive feed. | `rachford_rice::phase_compositions` |
| `CUBICEOS.RESIDUAL_ENTHALPY` | `mix`: Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.<br>`x`: Dimensionless amounts, finite >=0, finite positive sum, one per component.<br>`t`: Temperature in K, finite >0; component alpha root factors must stay >0.<br>`p`: Pressure in Pa, finite >0.<br>`z`: Compressibility, dimensionless finite > B and >0. | `residual::residual_enthalpy` |
| `CUBICEOS.RESIDUAL_ENTROPY` | `mix`: Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.<br>`x`: Dimensionless amounts, finite >=0, finite positive sum, one per component.<br>`t`: Temperature in K, finite >0; component alpha root factors must stay >0.<br>`p`: Pressure in Pa, finite >0.<br>`z`: Compressibility, dimensionless finite > B and >0. | `residual::residual_entropy` |
| `CUBICEOS.RESIDUAL_GIBBS` | `mix`: Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.<br>`x`: Dimensionless amounts, finite >=0, finite positive sum, one per component.<br>`t`: Temperature in K, finite >0; component alpha root factors must stay >0.<br>`p`: Pressure in Pa, finite >0.<br>`z`: Compressibility, dimensionless finite > B and >0. | `residual::residual_gibbs` |
| `CUBICEOS.Z_ROOTS` | `family`: Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.<br>`a`: Reduced attraction A, dimensionless finite >=0.<br>`b`: Reduced co-volume B, dimensionless finite >0. | `roots::z_roots` |
| `CUBICEOS.Z_PHASE` | `family`: Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.<br>`a`: Reduced attraction A, dimensionless finite >=0.<br>`b`: Reduced co-volume B, dimensionless finite >0.<br>`phase`: Dimensionless enum: 0 liquid, 1 vapor, 2 stable (least residual Gibbs). | `roots::z_phase` |
| `CUBICEOS.PRESSURE` | `mix`: Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.<br>`x`: Dimensionless amounts, finite >=0, finite positive sum, one per component.<br>`t`: Temperature in K, finite >0; component alpha root factors must stay >0.<br>`v`: Untranslated molar volume in m^3/mol, finite >0 and > mixture b. | `volume::pressure` |
| `CUBICEOS.TRANSLATED_VOLUME` | `x`: Dimensionless amounts, finite >=0, finite positive sum, one per component.<br>`c`: Shift range in m^3/mol, finite, one per x entry; either sign.<br>`v`: Molar volume in m^3/mol, finite; either sign. | `volume::translated_volume` |
| `CUBICEOS.LN_PHI_SHIFT` | `c`: Component shift in m^3/mol, finite; either sign.<br>`t`: Temperature in K, finite >0.<br>`p`: Pressure in Pa, finite >0. | `volume::ln_phi_shift` |
| `CUBICEOS.WILSON_K` | `comp`: Row-major tc (K), pc (Pa), omega; finite tc,pc > 0, omega in [-1,3].<br>`t`: Temperature in K, finite >0.<br>`p`: Pressure in Pa, finite >0. | `wilson::wilson_k` |
| `CUBICEOS.WILSON_LN_K` | `comp`: Row-major tc (K), pc (Pa), omega; finite tc,pc > 0, omega in [-1,3].<br>`t`: Temperature in K, finite >0.<br>`p`: Pressure in Pa, finite >0. | `wilson::wilson_ln_k` |
| `CUBICEOS.WILSON_PRESSURE` | `comp`: Row-major tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].<br>`t`: Temperature in K, finite >0. | `wilson::wilson_pressure` |
| `CUBICEOS.WILSON_BUBBLE_PRESSURE` | `comps`: One row per component: tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].<br>`x`: Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.<br>`t`: Temperature in K, finite >0. | `wilson::wilson_bubble_pressure` |
| `CUBICEOS.WILSON_DEW_PRESSURE` | `comps`: One row per component: tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].<br>`y`: Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.<br>`t`: Temperature in K, finite >0. | `wilson::wilson_dew_pressure` |
| `CUBICEOS.WILSON_BUBBLE_TEMPERATURE` | `comps`: One row per component: tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].<br>`x`: Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.<br>`p`: Pressure in Pa, finite >0. | `wilson::wilson_bubble_temperature` |
| `CUBICEOS.WILSON_DEW_TEMPERATURE` | `comps`: One row per component: tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].<br>`y`: Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.<br>`p`: Pressure in Pa, finite >0. | `wilson::wilson_dew_temperature` |
| `CUBICEOS.WILSON_VAPOR_FRACTION` | `comps`: One row per component: tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].<br>`z`: Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.<br>`t`: Temperature in K, finite >0.<br>`p`: Pressure in Pa, finite >0. | `wilson::wilson_vapor_fraction` |
| `CUBICEOS.WILSON_FLASH` | `comps`: One row per component: tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].<br>`z`: Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.<br>`t`: Temperature in K, finite >0.<br>`p`: Pressure in Pa, finite >0. | `wilson::wilson_flash` |
| `CUBICEOS.LN_PHI` | `mix`: Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.<br>`x`: Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.<br>`t`: Temperature in K, finite >0; EOS alpha root factors must stay >0.<br>`p`: Pressure in Pa, finite >0.<br>`z`: Dimensionless compressibility, finite >0 and > reduced co-volume B. | `fugacity::ln_phi` |
| `CUBICEOS.TANGENT_PLANE_DISTANCE` | `mix`: Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.<br>`z`: Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.<br>`w`: Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.<br>`t`: Temperature in K, finite >0; EOS alpha root factors must stay >0.<br>`p`: Pressure in Pa, finite >0. | `fugacity::tangent_plane_distance` |
| `CUBICEOS.STABILITY_TEST` | `mix`: Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.<br>`z`: Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.<br>`t`: Temperature in K, finite >0; EOS alpha root factors must stay >0.<br>`p`: Pressure in Pa, finite >0. | `fugacity::stability_test` |
| `CUBICEOS.SATURATION_PRESSURE` | `family`: Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.<br>`comp`: Row-major tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].<br>`t`: Temperature in K, finite >0 and <tc. | `fugacity::saturation_pressure` |
| `CUBICEOS.SATURATION_Z` | `family`: Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.<br>`comp`: Row-major tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].<br>`t`: Temperature in K, finite >0 and <tc. | `fugacity::saturation_z` |
| `CUBICEOS.SATURATION_TEMPERATURE` | `family`: Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.<br>`comp`: Row-major tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].<br>`p`: Pressure in Pa, finite >0 and <pc. | `fugacity::saturation_temperature` |
| `CUBICEOS.BUBBLE_PRESSURE` | `mix`: Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.<br>`x`: Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.<br>`t`: Temperature in K, finite >0; EOS alpha root factors must stay >0. | `fugacity::bubble_pressure` |
| `CUBICEOS.DEW_PRESSURE` | `mix`: Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.<br>`y`: Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.<br>`t`: Temperature in K, finite >0; EOS alpha root factors must stay >0. | `fugacity::dew_pressure` |
| `CUBICEOS.PT_FLASH` | `mix`: Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.<br>`z`: Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.<br>`t`: Temperature in K, finite >0; EOS alpha root factors must stay >0.<br>`p`: Pressure in Pa, finite >0. | `flash::pt_flash` |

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

## How it works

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

## Build and sideload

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

## Lint and tests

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

## Example

Run from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_cubic_eos_wasm.wasm
```

These five formulas use comma argument separators and dot decimals; Excel locale settings may
require different separators. Array constants use one row. Component constants are example inputs,
not a property database. Numeric results print with 12 significant digits; Excel cell formatting
can display fewer. The last two rows show error cells and their hover messages. The `#VALUE!` row
is an explicit adapter `bad_call` demonstration from Node, not a worksheet formula: it calls an
unknown wasm wrapper function to exercise the mapping without relying on convergence failure.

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
