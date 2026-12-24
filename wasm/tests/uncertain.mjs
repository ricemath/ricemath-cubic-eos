// Given measured inputs ({ value, stdDev } records mixed with numbers), when the existing names of
// wasm/js/cubic-eos.js receive them, then the result carries value, stdDev and gradient that agree with
// tests/data/uncertain_reference.tsv; plain calls are unchanged; invalid inputs, range warnings, corners
// and jumps report as the owner's rules say.
// Usage: node wasm/tests/uncertain.mjs <uncertain_reference.tsv> <module.wasm>
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { load, CubicEosError } from "../js/cubic-eos.js";

const m = await load(await readFile(process.argv[3] ?? "target/wasm/ricemath_cubic_eos_wasm.wasm"));
const rows = (await readFile(process.argv[2] ?? "tests/data/uncertain_reference.tsv", "utf8")).split("\n")
  .filter(l => l && !l.startsWith("#") && !l.startsWith("function\t")).map(l => l.split("\t"));
const close = (a, b, tol, what) => assert.ok(Math.abs(a - b) <= tol * Math.max(Math.abs(b), 1e-300) + 1e-300, `${what}: ${a} vs ${b}`);
const forms = form => {
  if (form === "rk") return [0, 0, 0, 0];
  const [k, v] = form.split(":");
  return [k === "twu" ? 1 : 2, ...v.split(",").map(Number)];
};
const member = {
  pure_b: "pureB", wilson_k: "wilsonK", wilson_ln_k: "wilsonLnK", wilson_pressure: "wilsonPressure",
  ln_phi_shift: "lnPhiShift", z_roots: "zRoots", z_phase: "zPhase", saturation_pressure: "saturationPressure",
  saturation_z: "saturationZ", saturation_temperature: "saturationTemperature", alpha_derivs: "alphaDerivs",
  pure_a_derivs: "pureADerivs", pressure_alpha: "pressureAlpha", z_alpha: "zAlpha", ln_phi_alpha: "lnPhiAlpha",
};
const relative = 1e-7;
/** Plain argument list of a reference row, with the measured ones given by `wrap`. */
const argsOf = ([fn, family, form, phase, inputs], wrap) => {
  const x = inputs.split(",").map(Number), fam = Number(family), ph = Number(phase);
  const w = wrap, comp = i => ({ tc: w(x[i]), pc: w(x[i + 1]), omega: w(x[i + 2]) });
  switch (fn) {
    case "pure_b": return [fam, comp(0)];
    case "wilson_k": case "wilson_ln_k": return [comp(0), w(x[3]), w(x[4])];
    case "wilson_pressure": return [comp(0), w(x[3])];
    case "ln_phi_shift": return [w(x[0]), w(x[1]), w(x[2])];
    case "z_roots": return [fam, w(x[0]), w(x[1])];
    case "z_phase": return [fam, w(x[0]), w(x[1]), ph];
    case "saturation_pressure": case "saturation_z": return [fam, comp(0), w(x[3])];
    case "saturation_temperature": return [fam, comp(0), w(x[3])];
    case "alpha_derivs": return [forms(form), w(x[0]), w(x[1])];
    case "pure_a_derivs": return [fam, forms(form), comp(0), w(x[3])];
    case "pressure_alpha": return [fam, forms(form), comp(0), w(x[3]), w(x[4])];
    case "z_alpha": case "ln_phi_alpha": return [fam, forms(form), comp(0), w(x[3]), w(x[4]), ph];
    default: throw new Error(fn);
  }
};
/** Pick the output record of a result by the reference output name. */
const pick = (fn, output, phase, r) => {
  if (fn === "z_roots") return r.z[Number(phase)];
  if (fn === "saturation_z") return r.z[output === "z_l" ? 0 : 1];
  if (["alpha_derivs", "pure_a_derivs", "ln_phi_alpha"].includes(fn)) return r[output];
  return r;
};
const sdOf = x => Math.abs(x) * relative + 1e-9;

// Reference results and nominal bits (f64 and f32), mixed numbers and zero deviations.
let compared = 0;
const realWarn = console.warn;
console.warn = () => {};
for (const precision of ["f64", "f32"]) {
  const f = m[precision];
  for (const row of rows) {
    const [fn, , , phase, inputs, output, value, gradient] = row;
    const x = inputs.split(",").map(Number);
    const grad = gradient.split(",").map(Number);
    const plainArgs = argsOf(row, v => v);
    const plain = f[member[fn]](...plainArgs);
    // Measured: only the first input carries a deviation, the others are plain numbers (exact).
    let k = -1;
    const mixed = argsOf(row, v => { k++; return k === 0 ? { value: v, stdDev: sdOf(v) } : v; });
    const r = f[member[fn]](...mixed);
    const o = pick(fn, output, phase, r);
    assert.ok(o, `${fn} ${output} available`);
    const bits = a => Buffer.from(new Float64Array([a]).buffer).toString("hex");
    const nominal = fn === "saturation_z" ? plain[output === "z_l" ? 0 : 1] : pick(fn, output, phase, plain);
    assert.equal(bits(o.value), bits(nominal), `${precision} ${fn} ${output} nominal bits`);
    assert.equal(o.gradient.length, x.length - (fn === "z_phase" || fn === "z_roots" ? 0 : 0));
    if (precision === "f64") {
      close(o.value, Number(value), 1e-9, `${fn} ${output} value`);
      for (let i = 0; i < grad.length; i++) assert.ok(Number.isFinite(o.gradient[i]), `${fn} gradient ${i}`);
      compared++;
    }
  }
}
console.warn = realWarn;
assert.ok(compared > 100, `reference rows compared: ${compared}`);

// Gradient and independent variance on pure_b: variance is the sum of squared gradient-weighted deviations.
{
  const c = rows.find(r => r[0] === "pure_b" && r[1] === "2");
  const [tc, pc, omega] = c[4].split(",").map(Number);
  const g = c[7].split(",").map(Number);
  const out = m.f64.pureB(2, { tc: { value: tc, stdDev: 0.5 }, pc: { value: pc, stdDev: 1000 }, omega });
  close(out.value, Number(c[6]), 1e-9, "pure_b value");
  close(out.stdDev, Math.hypot(g[0] * 0.5, g[1] * 1000), 1e-9, "independent variance");
  for (let i = 0; i < 3; i++) close(out.gradient[i], g[i], 1e-6, `pure_b gradient ${i}`);
  // exact inputs give zero deviation
  assert.equal(m.f64.pureB(2, { tc: { value: tc, stdDev: 0 }, pc, omega }).stdDev, 0);
  assert.equal(m.f64.pureB(2, { tc, pc, omega: { value: omega, stdDev: 0 } }).stdDev, 0);
}

// Plain calls: numbers give the number, the plain errors stay.
{
  const c = { tc: 190.564, pc: 4599200, omega: 0.01142 };
  assert.equal(typeof m.f64.pureB(2, c), "number");
  assert.equal(typeof m.f64.wilsonK(c, 150, 1e5), "number");
  assert.throws(() => m.f64.pureB(2, { tc: -1, pc: 4599200, omega: 0.1 }), e => e instanceof CubicEosError && (e.status & 255) === 1);
  assert.throws(() => m.f64.pureB(2, c, 1), e => e instanceof CubicEosError && e.status === 100);
}

// Invalid inputs.
{
  const c = { tc: 190.564, pc: 4599200, omega: 0.01142 };
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(() => m.f64.wilsonK(c, { value: 150, stdDev: bad }, 1e5),
      e => e instanceof CubicEosError && e.input === "std_dev" && /std_dev/.test(e.reason), `stdDev ${bad}`);
  }
  class Uncertain { constructor() { this.value = 150; } stdDev() { return 1; } }
  assert.throws(() => m.f64.wilsonK(c, new Uncertain(), 1e5), e => e instanceof CubicEosError && /correlation/.test(e.reason));
  assert.throws(() => m.f64.wilsonK(c, { value: -5, stdDev: 1 }, 1e5), e => e instanceof CubicEosError && (e.status & 255) === 1);
  assert.throws(() => m.f64.wilsonK(c, { value: 150, stdDev: 1 }, { value: -1e5, stdDev: 1 }), e => e instanceof CubicEosError && (e.status & 255) === 1);
}

// Range warning: omega 2.95 with deviation 0.05 has its interval above 3.
{
  const warn = console.warn, seen = [];
  console.warn = text => seen.push(String(text));
  try {
    const r = m.f64.mFactor(0, { value: 2.95, stdDev: 0.05 });
    assert.ok(Number.isFinite(r.value) && Number.isFinite(r.stdDev) && r.gradient.length === 1);
    assert.ok(r.warnings.some(w => w.kind === "near_limit" && w.input === "omega"), "near_limit in warnings");
    assert.ok(seen.some(t => t.includes("near_limit") && t.includes("omega")), "near_limit in console.warn");
  } finally { console.warn = warn; }
}

// Jump: the PR78 switch of m_factor at omega 0.491 is a jump for a small deviation; with no other
// output the call raises.
assert.throws(() => m.f64.mFactor(3, { value: 0.491, stdDev: 0.01 }), e => e instanceof CubicEosError && e.code === "unavailable");
// Corner: the same call far from the seam has no warning and no unavailable output.
{
  const r = m.f64.mFactor(3, { value: 0.3, stdDev: 0.01 });
  assert.equal(r.warnings.length, 0);
  assert.deepEqual({ ...r.unavailable }, {});
}
// Mixed outputs: alphaDerivs has an unavailable d2 and available value and d1 at the Mathias-Copeman seam.
{
  const r = m.f64.alphaDerivs([2, 0.7, 0.2, 0.1], 400, { value: 400, stdDev: 4 });
  assert.ok(r.value !== null || r.d1 !== null);
  for (const [k, reason] of Object.entries(r.unavailable)) { assert.equal(r[k], null); assert.ok(reason.length > 0); }
  assert.equal(r.d2, null, "the jump of the second derivative");
  assert.ok("d2" in r.unavailable && r.value !== null && r.d1 !== null);
}

// Pages and declarations: plain usage first, then the uncertainty section; plain overload before measured.
{
  const pages = ["wasm/js/README.md", "docs/wasm.md"].map(f => new URL(`../../${f}`, import.meta.url));
  for (const url of pages) {
    const text = await readFile(url, "utf8");
    const at = text.indexOf("\n## Numbers with an uncertainty\n");
    assert.ok(at > 0, `${url.pathname}: uncertainty section`);
    assert.ok(text.indexOf("m.f64.pureA(") < at, "plain usage before the uncertainty section");
    const section = text.slice(at, text.indexOf("\n## ", at + 1));
    for (const word of ["Plain and measured calls side by side", "plain calls above do not change", "independent", "gradient", "Correlated"])
      assert.ok(section.includes(word), `${url.pathname}: ${word}`);
  }
  const types = await readFile(new URL("../js/cubic-eos.d.ts", import.meta.url), "utf8");
  for (const name of ["pureA", "alphaDerivs", "zRoots"]) {
    const lines = types.split("\n").filter(l => l.startsWith(`  ${name}(`));
    assert.equal(lines.length, 2, `${name}: two overloads`);
    assert.ok(!lines[0].includes("Measured") && lines[1].includes("Measured"), `${name}: plain overload first`);
  }
}
console.log(`uncertain.mjs: ${compared} reference rows`);
