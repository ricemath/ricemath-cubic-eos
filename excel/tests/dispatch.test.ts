import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { CubicEosError, load, STATUS } from "../../wasm/js/cubic-eos.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { alpha, m_factor, omega_a, omega_b } from "../src/functions.ts";

await test("Given no engine, when read, then initialization is required", (): void => {
  assert.throws((): unknown => engine(), /engine.*initialized/i);
});

const wasm = process.env.RICEMATH_CUBIC_EOS_WASM;
assert.ok(wasm, "RICEMATH_CUBIC_EOS_WASM must name the wasm module");
const wrapper = await load(await readFile(wasm));
setEngine(wrapper);

await test("Given the engine, when functions dispatch, then f64 bits match", (): void => {
  assert.equal(engine(), wrapper);
  for (const family of [0, 1, 2, 3]) {
    assert.equal(omega_a(family), wrapper.f64.omegaA(family));
    assert.equal(omega_b(family), wrapper.f64.omegaB(family));
    for (const omega of [-1, 0, 0.491, 0.491001, 0.717, 3]) {
      assert.equal(m_factor(family, omega), wrapper.f64.mFactor(family, omega));
      for (const tr of [0.5, 1]) {
        assert.equal(alpha(family, omega, tr), wrapper.f64.alpha(family, omega, tr));
      }
    }
  }
});

await test("Given invalid inputs, when called, then NUM names the input", (): void => {
  for (const family of [NaN, Infinity, -1, 0.5, 4, 2 ** 32]) {
    assert.throws((): number => omega_a(family), /#NUM!.*family/);
  }
  assert.throws((): number => m_factor(2, NaN), /#NUM!.*omega/);
  assert.throws((): number => alpha(2, 0.3, 0), /#NUM!.*tr/);
});

await test("Given wrapper errors, when mapped, then kinds and messages survive", (): void => {
  for (const status of [STATUS.INVALID_INPUT, STATUS.NO_VALUE, STATUS.NO_CONVERGENCE]) {
    const code = status === STATUS.NO_CONVERGENCE ? "#VALUE!" : "#NUM!";
    assert.throws(
      (): never =>
        call((): never => {
          throw new CubicEosError(status, "failure", "omega", "reason");
        }),
      new RegExp(`${code.replace(/[!]/g, "!")}.*omega.*reason`),
    );
  }
  const original = new Error("unrelated");
  assert.throws(
    (): never =>
      call((): never => {
        throw original;
      }),
    original,
  );
  setErrorFactory((code, message): Error => new TypeError(`${code}: ${message}`));
  assert.throws((): number => m_factor(2, 4), TypeError);
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
});
