// Given the reference files tests/data/flash_energy.tsv, flash_energy_f32.tsv, critical_replay.tsv and
// envelope.tsv (read in place) and the cases of tests/fixtures/cases.tsv, when each energy flash,
// critical point and phase envelope function of the WebAssembly module is called with a row, then the
// result is inside the tolerance of the Rust test of the same file; and each function gives the
// protocol error of the module for one invalid input.
// Usage: node wasm/tests/energy_envelope.mjs <module.wasm>
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { load, CubicEosError } from "../js/cubic-eos.js";

const m = await load(await readFile(process.argv[2] ?? "target/wasm/ricemath_cubic_eos_wasm.wasm"));
const lines = async name => (await readFile(name, "utf8")).split("\n").filter(l => l && !l.startsWith("#")).map(l => l.split("\t"));
const cases = new Map();
for (const [id, field, values] of (await lines("tests/fixtures/cases.tsv")).slice(1)) {
  if (!cases.has(id)) cases.set(id, {});
  cases.get(id)[field] = values === "-" ? [] : values.split(",").map(Number);
}
const mixOf = (family, c) => ({ family, comps: c.tc.map((tc, i) => ({ tc, pc: c.pc[i], omega: c.omega[i] })), kij: c.kij });
const num = s => Number(s);
const near = (got, want, rel, abs, where) => assert.ok(Math.abs(got - want) <= abs + rel * Math.abs(want), `${where}: ${got} vs ${want}`);

// PH and PS flash: the bounds of tests/flash_energy.rs.
let flashRows = 0;
for (const [file, type, rel, abs] of [["flash_energy.tsv", "f64", 2e-8, 1e-8], ["flash_energy_f32.tsv", "f32", 3e-3, 3e-4]]) {
  for (const f of (await lines(`tests/data/${file}`)).slice(1)) {
    const c = cases.get(String(num(f[2])));
    const mix = mixOf(num(f[1]), c), n = c.tc.length;
    const cp = Array.from({ length: n }, (_, i) => [30 + 5 * i, 0.01, 0.00001]).flat();
    const ref = Array.from({ length: n }, (_, i) => [300, 1e5, 100 * i, i]).flat();
    const t = num(f[4]);
    const name = f[0] === "ph_flash" ? "phFlash" : "psFlash";
    const r = m[type][name](mix, c.x, cp, ref, num(f[5]), num(f[6]), t * 0.95, t * 1.05);
    const where = `${type} ${f[0]} ${f[1]}/${f[2]}/${f[3]}`;
    near(r.t, t, rel, abs, where); near(r.v, num(f[8]), rel, abs, where);
    near(r.z_liquid, num(f[9]), rel, abs, where); near(r.z_vapor, num(f[10]), rel, abs, where);
    f[11].split("~").forEach((s, i) => near(r.x[i], num(s), rel, abs, where));
    f[12].split("~").forEach((s, i) => near(r.y[i], num(s), rel, abs, where));
    flashRows++;
  }
}
assert.equal(flashRows, 128);

// Critical point: 1e-5 relative, as in tests/critical_scratch.rs.
let criticalRows = 0;
for (const f of (await lines("tests/data/critical_replay.tsv")).filter(r => r[0].startsWith("critical_point"))) {
  const c = cases.get(String(num(f[2]))), mix = mixOf(num(f[1]), c);
  const r = f[0] === "critical_point" ? m.f64.criticalPoint(mix, c.x) : m.f64.criticalPointFrom(mix, c.x, num(f[3]) * 1.01, num(f[5]) * 1.01);
  [[r.t, 3], [r.p, 4], [r.v, 5]].forEach(([got, i]) => near(got, num(f[i]), 1e-5, 0, `${f[0]} ${f[1]}/${f[2]}`));
  criticalRows++;
}
assert.equal(criticalRows, 12);

// Phase envelope: 32768 eps relative per sample, as in tests/envelope.rs.
let envelopeRows = 0;
{
  const rows = (await lines("tests/data/envelope.tsv")).slice(1);
  for (const [type, precision, eps] of [["f64", "64", 2 ** -52], ["f32", "32", 2 ** -23]]) {
    const own = rows.filter(f => f[4] === precision);
    for (const name of ["phase_envelope", "phase_envelope_with_options"]) for (const branch of ["0", "1"]) {
      const group = own.filter(f => f[0] === name && (name === "phase_envelope" ? true : f[3] === branch));
      if (name === "phase_envelope" && branch === "1") continue;
      assert.ok(group.length >= 8, `${type} ${name} ${branch}`);
      group.sort((a, b) => num(a[5]) - num(b[5]));
      const first = group[0], c = cases.get(String(num(first[2]))), mix = mixOf(num(first[1]), c);
      const r = name === "phase_envelope" ? m[type].phaseEnvelope(mix, c.x, 180, 8)
        : m[type].phaseEnvelopeWithOptions(mix, c.x, 180, num(branch), 1 / 32, 8);
      const n = c.tc.length;
      for (const f of group.slice(0, 8)) {
        const i = num(f[5]);
        const actual = [r.points[4 * i], r.points[4 * i + 1], ...r.incipient.slice(i * n, (i + 1) * n)];
        for (const col of [7, 8]) f[col].split(",").forEach((s, j) => near(actual[j], num(s), 32768 * eps, 0, `${type} ${name} ${i}`));
        envelopeRows++;
      }
    }
  }
}
assert.ok(envelopeRows > 0);

// Full phase envelope: the critical point lies between the branches.
{
  const mix = { family: 2, comps: [{ tc: 190.56, pc: 4.5992e6, omega: 0.0114 }, { tc: 425.125, pc: 3.796e6, omega: 0.201 }] };
  const r = m.f64.fullPhaseEnvelope(mix, [0.4, 0.6], 250, 1 / 32, 400);
  assert.ok(r.critical_index > 0 && r.critical_index + 1 < r.written);
  assert.equal(r.points[4 * r.critical_index], r.critical[0]);
  assert.equal(r.points.length, 4 * r.written);
}

// One invalid input for each function gives an error of the module.
const c = cases.get("2"), mix = mixOf(2, c), pure = { family: 2, comps: [{ tc: 190.6, pc: 4.6e6, omega: 0.011 }] };
const f = m.f64, n = c.tc.length;
const cp = Array.from({ length: n }, () => [30, 0.01, 0.00001]).flat(), ref = Array.from({ length: n }, () => [300, 1e5, 0, 0]).flat();
const bad = [
  () => f.phFlash(mix, c.x, cp, ref, -1, 0, 250, 400), () => f.psFlash(mix, c.x, cp, ref, 1e5, 0, 400, 250),
  () => f.phaseEnvelope(mix, c.x, -180, 8), () => f.phaseEnvelopeWithOptions(mix, c.x, 180, 5, 1 / 32, 8),
  () => f.phaseEnvelopeWithOptions(mix, c.x, 180, 0, 1 / 32, 0), () => f.criticalPoint(mix, [0, 0]),
  () => f.criticalPointFrom(pure, [1], -1, 1e-4), () => f.fullPhaseEnvelope(mix, c.x, 180, 2, 8),
];
for (const g of bad) assert.throws(g, CubicEosError);
console.log(`wasm energy and envelope: ${flashRows} flash rows, ${criticalRows} critical rows, ${envelopeRows} envelope samples`);
