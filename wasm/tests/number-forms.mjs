// Given registry forms, when calls run, then generated aliases exist and preserve their numeric contract.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../js/cubic-eos.js";
import { mapReal, ratio } from "../js/number-runtime.js";

const m = await load(await readFile("target/wasm/ricemath_cubic_eos_wasm.wasm"));
const lines = (await readFile("docs/number-forms.tsv", "utf8")).trimEnd().split("\n");
const keys = lines.shift().split("\t");
const registry = lines.map(l => Object.fromEntries(l.split("\t").map((v, i) => [keys[i], v])));
const source = await readFile("wasm/js/cubic-eos.js", "utf8");
const bindings = [...source.matchAll(/\["(\w+)", "(\w+)", "([\w ]+)"\]/g)];
const page = await readFile("wasm/js/README.md", "utf8");
const comp = {tc: 190.6, pc: 4.6e6, omega: 0.011}, mix = {family: 2, comps: [comp], kij: []};
const form = [0, 0, 0, 0], x = [1];
// Inputs of the registry examples, expressed in the package's existing argument layout.
const examples = {
  omega_a: [2], omega_b: [2], m_factor: [2, 0], alpha: [2, 0.2, 1],
  pure_a: [2, comp, 300], pure_da_dt: [2, comp, 300], pure_b: [2, comp],
  mixture_params: [mix, x, 300], mixture_d2a_dt2: [mix, x, 300],
  rachford_rice: [[0.5, 0.5], [2, 0.5]], phase_compositions: [x, x, 0.025],
  residual_enthalpy: [mix, x, 300, 1e5, 1], residual_entropy: [mix, x, 300, 1e5, 1],
  residual_gibbs: [mix, x, 300, 1e5, 1], z_roots: [2, 0, 0.125], z_phase: [2, 0, 0.125, 2],
  pressure: [mix, x, 300, 0.025], translated_volume: [[0.2, 0.8], [0, 0], 1.5e-4],
  ln_phi_shift: [3e-5, 300, 1e5], wilson_k: [comp, 300, 1e5], wilson_ln_k: [comp, 300, 1e5],
  wilson_pressure: [comp, 300], wilson_bubble_pressure: [[comp], x, 300],
  wilson_dew_pressure: [[comp], x, 300], wilson_bubble_temperature: [[comp], x, 1e5],
  wilson_dew_temperature: [[comp], x, 1e5], wilson_vapor_fraction: [[comp], x, 300, 1e5],
  wilson_flash: [[comp], x, 300, 1e5], ln_phi: [mix, x, 300, 1e5, 1],
  tangent_plane_distance: [mix, x, x, 300, 1e5], stability_test: [mix, x, 300, 1e5],
  saturation_pressure: [2, comp, 150], saturation_z: [2, comp, 150],
  saturation_temperature: [2, comp, 1e5], bubble_pressure: [mix, x, 150], dew_pressure: [mix, x, 150],
  pt_flash: [mix, x, 300, 1e5], alpha_derivs: [form, 190, 190],
  pure_a_derivs: [2, form, comp, 300], pressure_alpha: [2, form, comp, 300, 0.025],
  z_alpha: [2, form, comp, 300, 1e5, 1], ln_phi_alpha: [2, form, comp, 300, 1e5, 1],
  mixture_pressure_alpha: [mix, form, x, 300, 0.025], mixture_z_alpha: [mix, form, x, 300, 1e5, 1],
  mixture_ln_phi_alpha: [mix, form, x, 300, 1e5, 1], pt_flash_stable: [mix, x, 300, 1e5],
  ph_flash: [mix, x, [1, 30], [300, 1e5, 0, 0], 1e5, 0, 250, 450],
  ps_flash: [mix, x, [1, 30], [300, 1e5, 0, 0], 1e5, 0, 250, 450],
  phase_envelope: [mix, x, 300, 2], phase_envelope_with_options: [mix, x, 300, 0, 1, 2],
  critical_point: [mix, x], critical_point_from: [mix, x, 190.6, 0.0001],
  full_phase_envelope: [mix, x, 300, 1, 2],
  ge_params: [0, 2, [comp], [], [], [], x, 300, 0, [0]],
  ge_ln_phi: [0, 2, [comp], [], [], [], x, 300, 1e5, 1, 0, [0]],
};
const outcome = fn => {
  try { return {value: fn()}; }
  catch (e) { return {error: e.code ?? e.message, input: e.input}; }
};
const toRatio = value => {
  const [mantissa, exponent = "0"] = String(value).split("e");
  const digits = mantissa.replace(".", "");
  const scale = (mantissa.split(".")[1]?.length ?? 0) - Number(exponent);
  return scale >= 0 ? ratio(BigInt(digits), 10n ** BigInt(scale))
    : ratio(BigInt(digits) * 10n ** BigInt(-scale));
};
const convert = (names, args, fn) => args.map((arg, i) => {
  if (["family", "phase", "method", "n", "i", "j", "points", "branch"].includes(names[i])) return arg;
  if (names[i] === "form") return [arg[0], ...arg.slice(1).map(fn)];
  return mapReal(arg, fn);
});

await test("registry coverage and example calls for every available form", () => {
  for (const [, member, name, params] of bindings) {
    const registryName = {ge_params: "vdw_asym_params", ge_ln_phi: "ln_phi_ge"}[name] ?? name;
    const row = registry.find(r => r.function === registryName);
    if (!row) { assert.ok(page.includes(`\`${member}\``), `${name} has a page reason`); continue; }
    assert.ok(examples[name], `example for ${name}`);
    const names = params.split(" "), args = examples[name];
    for (const [column, suffix] of [["f32", "F32"], ["ratio", "Ratio"], ["integer", "I64"]]) {
      const alias = member + suffix;
      if (row[column] === "-") {
        assert.equal(m.f64[alias], undefined, alias);
        if (column === "ratio") assert.ok(page.includes(`\`${alias}\``), `page reason for ${alias}`);
        continue;
      }
      assert.equal(typeof m.f64[alias], "function", alias);
      assert.equal(typeof m.f32[alias], "function", alias);
      if (suffix === "F32") {
        assert.deepEqual(outcome(() => m.f64[alias](...args)), outcome(() => m.f32[member](...args)), alias);
      } else if (suffix === "Ratio" && row.ratio === "exact") {
        const result = m.f64[alias](...convert(names, args, toRatio));
        assert.deepEqual(result, {num: -250000000000n, den: 207861565453831n});
      } else {
        const inputs = convert(names, args, suffix === "I64" ? v => BigInt(Math.round(v)) : toRatio);
        const plain = convert(names, inputs, v => typeof v === "bigint" ? Number(v) : Number(v.num) / Number(v.den));
        if (row.ratio === "exact") {
          const r = m.f64[alias](...inputs);
          assert.deepEqual(r, {num: 0n, den: 1n});
        } else assert.deepEqual(outcome(() => m.f64[alias](...inputs)), outcome(() => m.f64[member](...plain)), alias);
      }
    }
  }
  for (const row of registry.filter(r => r.f64 === "yes" && !bindings.some(b => b[2] === r.function)))
    assert.ok(page.includes(`\`${row.function}\``), `unbound registry function ${row.function}`);
});

await test("rounded ratios reject inexact integers, bad denominators and out-of-range parts", () => {
  for (const bad of [9007199254740993n, {num: 9007199254740993n, den: 1n},
    {num: 18014398509481986n, den: 2n}, {num: 1n, den: 0n}, 1n << 63n, -(1n << 63n) - 1n])
    assert.throws(() => m.f64.alphaRatio(2, 0n, bad), RangeError);
  assert.equal(m.f64.alphaRatio(2, 0n, 1n), m.f64.alpha(2, 0, 1));
  assert.equal(m.f64.alphaRatio(2, 0n, {num: 2n, den: 2n}), m.f64.alpha(2, 0, 1));
  assert.equal(m.f64.alphaRatio(2, 0n, {num: -1n, den: -1n}), m.f64.alpha(2, 0, 1));
  assert.throws(() => m.f64.alphaI64(2, 0n, {num: 1n, den: 1n}), TypeError);
  assert.throws(() => m.f64.alphaRatio(2, 0, 1n), TypeError);
  assert.equal(m.f64.translatedVolumeRatio(new BigInt64Array([1n]), [0n], 1n), 1);
  assert.equal(m.f64.translatedVolumeF32(new Float64Array([1]), [0], 1), 1);
});

await test("exact forms retain bigint precision and f32 reports overflowing inputs", () => {
  const exact = m.f64.lnPhiShiftRatio(9007199254740993n, 300n, 1n);
  assert.equal(typeof exact.num, "bigint");
  assert.equal(exact.num * 831446261815324n * 300n,
    -9007199254740993n * 100000000000000n * exact.den);
  for (const args of [[0n, 0n, 1n], [0n, -1n, 1n], [0n, 1n, 0n], [0n, 1n, -1n]])
    assert.throws(() => m.f64.lnPhiShiftRatio(...args), {code: "invalid_input"});
  assert.throws(() => m.f64.alphaF32(2, 0, 1e40));
  assert.equal(m.f64.alphaF32(2, 0.2, 1), Math.fround(m.f64.alphaF32(2, 0.2, 1)));
});
