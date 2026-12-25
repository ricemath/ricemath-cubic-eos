# WebAssembly module and JavaScript wrapper

## Status

| Part | Content | State |
|---|---|---|
| 1 | The module `wasm/` (crate `ricemath-cubic-eos-wasm`, not published): plain C ABI, 37 calls | done |
| 2 | The JavaScript wrapper | done |
| 3 | The gate step: types check and fixture replay | done |
| 4 | The document and the example | done |

## Module ABI

The module has no import and no `wasm-bindgen`. All numbers are f64. The f32 call rounds each
argument to f32 first and gives the f32 result as f64. An address is a `u32` offset in the linear
memory of the module. A function number is the index in the table below.

Call order: `rm_cubiceos_wasm_args(count)` gives the address of `count` f64 values (the argument
list, set to zero); write the arguments there; call `rm_cubiceos_wasm_call(function)` or
`rm_cubiceos_wasm_call_f32(function)`; on status 0 read `rm_cubiceos_wasm_result_len()` f64 values
at `rm_cubiceos_wasm_result_ptr()`. Any call of `args` or `call` can move the memory: read the
addresses again after each call.

| Export | Meaning |
|---|---|
| `rm_cubiceos_wasm_args(count) -> u32` | sets the argument list; 0 above 16777216 values |
| `rm_cubiceos_wasm_call(function) -> i32` | f64 call, status |
| `rm_cubiceos_wasm_call_f32(function) -> i32` | f32 call, status |
| `rm_cubiceos_wasm_result_ptr() -> u32`, `rm_cubiceos_wasm_result_len() -> u32` | the result list (empty after a fault) |
| `rm_cubiceos_wasm_error_ptr() -> u32` | the `RmCubiceosErrorDetail` struct of the C library (`docs/c-api.md`) of the last call |
| `rm_cubiceos_wasm_function_count() -> u32` | 37 |
| `rm_cubiceos_wasm_function_name(function) -> u32` | null-terminated name, or 0 |
| `rm_cubiceos_wasm_status_name(status) -> u32` | null-terminated status name |
| `rm_cubiceos_wasm_version() -> u32` | null-terminated version |

Status: 0 is no error. A core error gives the C code of `capi/` (`kind + 256 * (position + 1)`,
kind 1 `invalid_input`, 2 `no_value`, 3 `no_convergence`; the position is that of the argument in
the table of parameter names of the function, with `mixture` for the mixture block). 100 is
`bad_call` (`RM_CUBICEOS_WASM_BAD_CALL`): a wrong count of values, an unknown function number, a
code that is no whole number or no valid code, or a list above 16777216 values. After a status
other than 0 the result list is empty. The error detail struct is the one of the C library (field
`code`, null-terminated `field` and `reason`).

Record layout of the argument list (a value is one f64):

- `family`: the code 0 to 3 (`capi/`). `phase`: 0 liquid, 1 vapor, 2 stable.
- `comp`: `tc, pc, omega`. `comps`: `n`, then `n` comps.
- `mix`: `family`, `n`, `n` comps, `m`, `m` kij values (`m` is 0 or `n * n`). Then `x`, `y`, `z`, `w`
  have `n` values, taken from the mixture. The `work` and output slices are inside the module.
- Where two slices meet (functions 9, 10, 17) a length `n` comes first and both have `n` values.

Function numbers, arguments and results:

| No | Function | Arguments | Result |
|---|---|---|---|
| 0 | `omega_a` | family | value |
| 1 | `omega_b` | family | value |
| 2 | `m_factor` | family, omega | value |
| 3 | `alpha` | family, omega, tr | value |
| 4 | `pure_a` | family, comp, t | value |
| 5 | `pure_da_dt` | family, comp, t | value |
| 6 | `pure_b` | family, comp | value |
| 7 | `mixture_params` | mix, x, t | a, b, da_dt |
| 8 | `mixture_d2a_dt2` | mix, x, t | value |
| 9 | `rachford_rice` | n, z, k | value |
| 10 | `phase_compositions` | n, z, k, v | x, y |
| 11 | `residual_enthalpy` | mix, x, t, p, z | value |
| 12 | `residual_entropy` | mix, x, t, p, z | value |
| 13 | `residual_gibbs` | mix, x, t, p, z | value |
| 14 | `z_roots` | family, a, b | count, z0, z1, z2 |
| 15 | `z_phase` | family, a, b, phase | value |
| 16 | `pressure` | mix, x, t, v | value |
| 17 | `translated_volume` | n, x, c, v | value |
| 18 | `ln_phi_shift` | c, t, p | value |
| 19 | `wilson_k` | comp, t, p | value |
| 20 | `wilson_ln_k` | comp, t, p | value |
| 21 | `wilson_pressure` | comp, t | value |
| 22 | `wilson_bubble_pressure` | comps, x, t | value |
| 23 | `wilson_dew_pressure` | comps, y, t | value |
| 24 | `wilson_bubble_temperature` | comps, x, p | value |
| 25 | `wilson_dew_temperature` | comps, y, p | value |
| 26 | `wilson_vapor_fraction` | comps, z, t, p | value |
| 27 | `wilson_flash` | comps, z, t, p | v, x, y |
| 28 | `ln_phi` | mix, x, t, p, z | ln phi (n values) |
| 29 | `tangent_plane_distance` | mix, z, w, t, p | value |
| 30 | `stability_test` | mix, z, t, p | tm, then n values |
| 31 | `saturation_pressure` | family, comp, t | value |
| 32 | `saturation_z` | family, comp, t | z liquid, z vapor |
| 33 | `saturation_temperature` | family, comp, p | value |
| 34 | `bubble_pressure` | mix, x, t | p, y |
| 35 | `dew_pressure` | mix, y, t | p, x |
| 36 | `pt_flash` | mix, z, t, p | phase code, v, z_liquid, z_vapor, iterations, x, y |

The order of the table is the order of the rows of the chain. The C library has exports for 27 of
these functions; the numbers follow the table, not the order of its export lines.

## JavaScript wrapper

`wasm/js/cubic-eos.js` is an ES module for Node 22 and browsers, with declarations in
`cubic-eos.d.ts`. It exports frozen `STATUS` (the C kinds and `BAD_CALL: 100`),
`CubicEosError`, and async `load(source)`. The loader accepts an `ArrayBuffer`, an
ArrayBuffer view (including a Node Buffer), or a compiled `WebAssembly.Module`.
It makes no network request. Its result has exactly `version`, `exports` (raw module exports),
`functionNames` (module order), `f64`, and `f32`. Each precision has the members below and
`call(name, args)`, which accepts the flat ABI argument list and returns a copied number array.
Function numbers are found by name in the module. Memory views are refreshed after export calls.

Named members take positional arguments. `comp` is `{tc, pc, omega}`; `comps` is an array of
components; `mix` is `{family, comps, kij?}` (omitted `kij` means an empty array). Fraction and
shift arrays have one entry per component. The wrapper packs lengths and allocates no module
scratch space itself. Family and phase codes follow the C ABI. All physics comes from the module.

| Member | Arguments |
|---|---|
| `omegaA` | family |
| `omegaB` | family |
| `mFactor` | family, omega |
| `alpha` | family, omega, tr |
| `pureA` | family, comp, t |
| `pureDaDt` | family, comp, t |
| `pureB` | family, comp |
| `mixtureParams` | mix, x, t |
| `mixtureD2aDt2` | mix, x, t |
| `rachfordRice` | z, k |
| `phaseCompositions` | z, k, v |
| `residualEnthalpy` | mix, x, t, p, z |
| `residualEntropy` | mix, x, t, p, z |
| `residualGibbs` | mix, x, t, p, z |
| `zRoots` | family, a, b |
| `zPhase` | family, a, b, phase |
| `pressure` | mix, x, t, v |
| `translatedVolume` | x, c, v |
| `lnPhiShift` | c, t, p |
| `wilsonK` | comp, t, p |
| `wilsonLnK` | comp, t, p |
| `wilsonPressure` | comp, t |
| `wilsonBubblePressure` | comps, x, t |
| `wilsonDewPressure` | comps, y, t |
| `wilsonBubbleTemperature` | comps, x, p |
| `wilsonDewTemperature` | comps, y, p |
| `wilsonVaporFraction` | comps, z, t, p |
| `wilsonFlash` | comps, z, t, p |
| `lnPhi` | mix, x, t, p, z |
| `tangentPlaneDistance` | mix, z, w, t, p |
| `stabilityTest` | mix, z, t, p |
| `saturationPressure` | family, comp, t |
| `saturationZ` | family, comp, t |
| `saturationTemperature` | family, comp, p |
| `bubblePressure` | mix, x, t |
| `dewPressure` | mix, y, t |
| `ptFlash` | mix, z, t, p |

Scalar functions return a number. `mixtureParams` returns frozen `{a, b, da_dt}`;
`zRoots` returns `{count, z}` with all three root slots. `ptFlash` returns
`{phase, v, z_liquid, z_vapor, iterations, x, y}`. These preserve the Rust struct field names.
`phaseCompositions` returns `{x, y}`, `wilsonFlash` returns `{v, x, y}`,
`stabilityTest` returns `{tm, w}`, and bubble/dew pressure return `{p, y}` / `{p, x}`.
`lnPhi` and `saturationZ` return arrays (the latter liquid then vapor). Named result objects
and their arrays are frozen copies, independent of subsequent calls and memory growth.

A failed call throws `CubicEosError`: `status` is the complete numeric C status (including the
argument position), `code` is its module status name, `input` is the original detail field,
and `reason` is the detail reason. Unknown names throw `bad_call`, status 100, before any
module call. ABI shape errors also use status 100; their module detail strings may be empty.

## Install from npm

The package is on npm. Install it with:

```sh
npm install @ricemath/cubic-eos
```

Use Node 22 or later. The package is an ES module. The npm page is https://www.npmjs.com/package/@ricemath/cubic-eos

## Build

To build from source, follow the steps below.

From the repository root, the owner installs the target once:

```sh
rustup target add wasm32-unknown-unknown
```

Build the module with the installed target and cached dependencies:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-cubic-eos-wasm --target wasm32-unknown-unknown
```

The output is `target/wasm32-unknown-unknown/release/ricemath_cubic_eos_wasm.wasm`.

## Use from Node

Use Node 22 or later. Read the module bytes and pass them to `load`; no package install is needed.
From a script in the repository root:

```js
import { readFile } from "node:fs/promises";
import { load, CubicEosError } from "./wasm/js/cubic-eos.js";
const m = await load(await readFile("target/wasm32-unknown-unknown/release/ricemath_cubic_eos_wasm.wasm"));
console.log(m.f64.omegaA(2), m.f32.alpha(2, 0.1, 1));
try { m.f64.mFactor(2, NaN); }
catch (error) {
  if (!(error instanceof CubicEosError)) throw error;
  console.log(error.status, error.code, error.input, error.reason);
}
```

## Rules

- Use one module instance per thread or worker. An instance owns its argument, result and error
  buffers; calls on that instance must not overlap.
- The import list is empty: `WebAssembly.Module.imports(compiled)` returns `[]`. The module needs
  no host math functions, WASI or `wasm-bindgen`.
- JavaScript numbers cross the ABI as f64. The `f32` members round inputs to f32 before computation
  and return f32 results widened to JavaScript numbers; lengths and enum codes remain integers.
- The argument list and encoded lengths have a limit of 16777216 values. Excess argument counts
  give `bad_call` (100) in the wrapper; `rm_cubiceos_wasm_args` returns 0. Allocation can also fail
  before that limit.
- A panic traps as a `WebAssembly.RuntimeError`; it is separate from a returned status reported as
  `CubicEosError`. Do not reuse an instance after a panic.
- The package `@ricemath/cubic-eos` is private (`"private": true`) and is not published.

Run this focused check from the repository root after building (Node standard library only):

```sh
node --input-type=module <<'JS'
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { load, STATUS, CubicEosError } from "./wasm/js/cubic-eos.js";
const bytes = readFileSync("target/wasm32-unknown-unknown/release/ricemath_cubic_eos_wasm.wasm");
const m = await load(bytes);
assert.deepEqual(Object.keys(m), ["version", "exports", "functionNames", "f64", "f32"]);
assert.ok(Object.isFrozen(STATUS));
for (const f of [m.f64, m.f32]) {
  assert.equal(f.omegaA(2), f.call("omega_a", [2])[0]);
  assert.equal(f.alpha(2, 0.1, 1), f.call("alpha", [2, 0.1, 1])[0]);
  assert.throws(() => f.mFactor(2, NaN), e => e instanceof CubicEosError &&
    e.status === 513 && e.code === "invalid_input" && e.input === "omega" && e.reason.length > 0);
  const ptr = m.exports.rm_cubiceos_wasm_args(1);
  new Float64Array(m.exports.memory.buffer, ptr, 1)[0] = 2;
  assert.throws(() => f.call("unknown", []), e => e instanceof CubicEosError && e.status === 100);
  assert.equal(m.exports.rm_cubiceos_wasm_call(m.functionNames.indexOf("omega_a")), 0);
  assert.throws(() => f.call("alpha", []), e => e instanceof CubicEosError && e.status === 100);
}
const text = readFileSync("wasm/js/cubic-eos.d.ts", "utf8");
const body = text.split("export interface Functions {\n")[1].split("\n}")[0];
assert.deepEqual([...body.matchAll(/^  (\w+)\(/gm)].map(m => m[1]).sort(), Object.keys(m.f64).sort());
assert.deepEqual(Object.keys(m.f32), Object.keys(m.f64));
const roots = m.f64.zRoots(2, 0.1, 0.02), saved = JSON.stringify(roots);
assert.ok(Object.isFrozen(roots) && Object.isFrozen(roots.z));
m.exports.memory.grow(1);
assert.equal(m.f64.omegaA(2), m.f64.call("omega_a", [2])[0]);
assert.equal(JSON.stringify(roots), saved);
const compiled = await WebAssembly.compile(bytes);
assert.equal((await load(compiled)).version, m.version);
console.log(m.f64.omegaA(2), m.f32.alpha(2, 0.1, 1));
console.log("PASS: named calls, errors, declaration parity, frozen copies, memory growth");
JS
```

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

## Tests and proof of equal bits

`tools/gate.sh` builds the release module, checks its empty import list and runs
`wasm/tests/check-types.mjs` and `wasm/tests/replay.mjs` under Node. Both scripts
use only the Node standard library. The step prints `SKIPPED:` if Node or the
`wasm32-unknown-unknown` target is absent.

The native `fixture_results` example reads the generated case definitions and all
14 value fixture files with `include_str!`. It writes tab-separated `R` records
and a final `END` count to `target/wasm/fixture_results.tsv`. The replay compares
status, every result bit (including NaN bits), and the error detail field, and
requires every numbered function in both precisions. Three named wrapper members
are also compared with `call`. Type checks compare JavaScript value exports and
all `Functions` members with the declarations and loaded module.

Buffer-length-only rows cannot be expressed by this ABI, which allocates its own
buffers. The example lists their exact file and row and the existing Rust test
covering each skipped error. A `BadCall` always fails. Wilson flash fixtures with
K values entirely on one side of unity expect the core's `InvalidInput:k`, as
the native Wilson tests exclude these rows from their two-phase value checks.

## Example

From the repository root, run [wasm/js/example.mjs](../wasm/js/example.mjs) after building:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_cubic_eos_wasm.wasm
```

The example calls members from the EOS, mixing, roots, Wilson and volume modules. The Wilson
call uses f32; the other calls use f64. All result values and the error's status, code, input
and reason come from the module. The gate compares the output with this block.

<!-- expected output of wasm/js/example.mjs -->
```text
pureA 0.20220463615294132
mixtureParams 0.2022046361529413 0.00002680096489317975 -0.000368506577077221
zPhase 0.9178253554651576
wilsonK 6.678053379058838
translatedVolume 0.000999
pureA(t=-1) 769 invalid_input t must be finite and greater than 0
```
