# @ricemath/cubic-eos

This package calculates cubic equations of state: Peng-Robinson and related models, mixing rules, volume roots, Wilson K values, stability, saturation and flash. The JavaScript wrapper computes nothing. Every number comes from the packaged `.wasm` file, which is built from the Rust crate `ricemath-cubic-eos`.

## Install

```sh
npm install @ricemath/cubic-eos
```

Use Node 22 or later. The package is an ES module only. It has no `require` entry.

## Example (Node)

```js
import { load } from "@ricemath/cubic-eos";

const m = await load(); // loads cubic-eos.wasm packaged next to cubic-eos.js
const comp = { tc: 190.564, pc: 4.5992e6, omega: 0.01142 };
console.log(m.f64.omegaA(2)); // -> 0.4572355289213822
console.log(m.f64.pureA(2, comp, 300)); // -> 0.20220463615294132
console.log(m.f64.zPhase(2, 0.1, 0.02, 1)); // -> 0.9178253554651576
try {
  m.f64.mFactor(2, NaN);
} catch (error) {
  console.log(error.status, error.code, error.input, error.reason); // -> 513 invalid_input omega must be finite and in [-1, 3]
}
```

The component constants are example inputs. The package holds no component data.

## Example (browser)

Call `load()` with no argument. The loader then reads `cubic-eos.wasm` from the folder of `cubic-eos.js`. It makes no network request of its own.

A bundler can move the `.wasm` file. In that case, give the loader the bytes or a compiled module:

```js
import { load } from "@ricemath/cubic-eos";

const bytes = await (await fetch(wasmUrl)).arrayBuffer(); // wasmUrl is the URL that your bundler gives
const m = await load(bytes);
// or: const m = await load(await WebAssembly.compileStreaming(fetch(wasmUrl)));
```

`load` accepts an `ArrayBuffer`, an ArrayBuffer view (such as a Node Buffer) or a `WebAssembly.Module`.

## Functions

`load` gives an object with `version`, `exports`, `functionNames`, `f64` and `f32`. Both `f64` and `f32` have the same members. The `f32` members round each input to f32 first.

| Function or group | What it does |
|---|---|
| `omegaA`, `omegaB`, `mFactor`, `alpha` | Constants and alpha function of a model family |
| `pureA`, `pureDaDt`, `pureB` | Energy and covolume parameters of a pure component |
| `mixtureParams`, `mixtureD2aDt2` | Mixture parameters and their temperature derivatives |
| `zRoots`, `zPhase` | Compressibility roots of the cubic |
| `pressure`, `translatedVolume`, `lnPhiShift` | Pressure and volume translation |
| `residualEnthalpy`, `residualEntropy`, `residualGibbs`, `lnPhi` | Residual properties and log fugacity coefficients |
| `rachfordRice`, `phaseCompositions` | Rachford-Rice solution and phase compositions |
| `wilsonK`, `wilsonLnK`, `wilsonPressure` | Wilson K values and pressure |
| `wilsonBubblePressure`, `wilsonDewPressure`, `wilsonBubbleTemperature`, `wilsonDewTemperature` | Wilson bubble and dew points |
| `wilsonVaporFraction`, `wilsonFlash` | Wilson vapor fraction and flash |
| `tangentPlaneDistance`, `stabilityTest` | Phase stability |
| `saturationPressure`, `saturationZ`, `saturationTemperature` | Pure component saturation |
| `bubblePressure`, `dewPressure` | Bubble and dew pressure of a mixture |
| `ptFlash` | Pressure-temperature flash |
| `call(name, args)` | Call a function by name with the flat argument list of the module |

A `comp` is `{ tc, pc, omega }`. A `mix` is `{ family, comps, kij? }`. Fraction arrays have one entry per component.

## Errors

A failed call throws `CubicEosError`. It has these fields:

- `status`: the numeric status of the module, including the argument position.
- `code`: the status name of the module.
- `input`: the detail field of the error.
- `reason`: the detail reason of the error.

`STATUS` is a frozen object with the kinds: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NO_CONVERGENCE` 3, `NULL_POINTER` 4, `PANIC` 5, `UNKNOWN_ERROR` 6 and `BAD_CALL` 100. An unknown function name or a wrong argument shape gives `BAD_CALL`, status 100.

## Numbers and accuracy

All numbers are JavaScript numbers (f64). The `f32` members round each input to f32, calculate in f32, and give the f32 result as a JavaScript number. Lengths and enum codes are integers. Units are not converted: use one consistent unit system, for example SI.

The module uses the `libm` math library only, so the bits are the same on every platform. The `f64` results are bit for bit equal to the native Rust build in the tests of the repository. The validation figures are fixture measurements. They are not global accuracy guarantees.

## Documentation

The full guide is at https://github.com/ricemath/ricemath-cubic-eos/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE in the package.
