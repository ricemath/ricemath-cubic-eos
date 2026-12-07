# @ricemath/cubic-eos

Cubic equations of state as a WebAssembly module with a small JavaScript wrapper. The wrapper computes
nothing: every value comes from the module built from the Rust crate `ricemath-cubic-eos`.

## Install

```sh
npm install @ricemath/cubic-eos
```

## Use from Node (22 or later)

```js
import { load, CubicEosError } from "@ricemath/cubic-eos";

const m = await load(); // loads cubic-eos.wasm packaged next to cubic-eos.js
console.log(m.version, m.f64.omegaA(2));
try {
  m.f64.mFactor(2, NaN);
} catch (error) {
  if (!(error instanceof CubicEosError)) throw error;
  console.log(error.code, error.input);
}
```

`load(bytes)` still takes module bytes or a compiled `WebAssembly.Module` that you supply.
The full guide, with all functions and the error protocol, is
[docs/wasm.md](https://github.com/ricemath/ricemath-cubic-eos-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
