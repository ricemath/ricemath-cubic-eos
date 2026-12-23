// Given the reference file tests/data/alpha.tsv (read in place), when each alpha function of the
// WebAssembly module is called with a row, then the result equals the reference at 1e-9 relative
// (the tolerance of the Rust replay in tests/alpha.rs); and each new function gives the protocol
// error of the module for one invalid input.
// Usage: node wasm/tests/alpha_functions.mjs <tests/data/alpha.tsv> <module.wasm>
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { load, CubicEosError } from "../js/cubic-eos.js";

const m = await load(await readFile(process.argv[3] ?? "target/wasm/ricemath_cubic_eos_wasm.wasm"));
const f = m.f64;
const rows = (await readFile(process.argv[2] ?? "tests/data/alpha.tsv", "utf8")).split("\n")
  .filter(l => l && !l.startsWith("#") && !l.startsWith("function")).map(l => l.split("\t"));
const family = { Vdw: 0, Srk: 1, Pr: 2, Pr78: 3 };
const formCode = { rk: 0, twu: 1, mc: 2 };
const phaseCode = { Liquid: 0, Vapor: 1, Stable: 2 };
const comp = s => { const [tc, pc, omega] = s.split(":").map(Number); return { tc, pc, omega }; };
const close = (got, want, where) => assert.ok(Math.abs(got - want) <= 1e-9 * Math.max(Math.abs(want), 1e-3), `${where}: ${got} vs ${want}`);

const seen = new Map();
for (const [fn, fam, form, p1, p2, p3, comps, x, kij, t, arg, phase, idx, expected] of rows) {
  const fm = family[fam], fo = [formCode[form], Number(p1), Number(p2), Number(p3)];
  const cs = comps.split(";").map(comp), want = Number(expected), i = Number(idx);
  const xs = x.split(";").map(Number);
  const where = `${fn} ${fam} ${form} ${idx}`;
  seen.set(fn, (seen.get(fn) ?? 0) + 1);
  if (fn === "alpha_derivs") { const r = f.alphaDerivs(fo, cs[0].tc, Number(t)); close([r.value, r.d1, r.d2][i], want, where); continue; }
  if (fn === "pure_a_derivs") { const r = f.pureADerivs(fm, fo, cs[0], Number(t)); close([r.value, r.d1, r.d2][i], want, where); continue; }
  if (fn === "pressure_alpha") { close(f.pressureAlpha(fm, fo, cs[0], Number(t), Number(arg)), want, where); continue; }
  if (fn === "z_alpha") { close(f.zAlpha(fm, fo, cs[0], Number(t), Number(arg), phaseCode[phase]), want, where); continue; }
  if (fn === "ln_phi_alpha") { close(f.lnPhiAlpha(fm, fo, cs[0], Number(t), Number(arg), phaseCode[phase]).ln_phi, want, where); continue; }
  if (kij !== "0") continue; // the module takes the kij of the mixture as a list
  const mix = { family: fm, comps: cs }, forms = cs.flatMap(() => fo);
  if (fn === "mixture_pressure_alpha") close(f.mixturePressureAlpha(mix, forms, xs, Number(t), Number(arg)), want, where);
  else if (fn === "mixture_z_alpha") close(f.mixtureZAlpha(mix, forms, xs, Number(t), Number(arg), phaseCode[phase]), want, where);
  else if (fn === "mixture_ln_phi_alpha") {
    const r = f.mixtureLnPhiAlpha(mix, forms, xs, Number(t), Number(arg), phaseCode[phase]);
    close(i < cs.length ? r.ln_phi[i] : r.z, want, where);
  }
}
for (const fn of ["alpha_derivs", "pure_a_derivs", "pressure_alpha", "z_alpha", "ln_phi_alpha", "mixture_pressure_alpha", "mixture_z_alpha", "mixture_ln_phi_alpha"])
  assert.ok((seen.get(fn) ?? 0) > 0, `no rows for ${fn}`);

// One invalid input for each new function gives an error of the module.
const c = { tc: 190.6, pc: 4.6e6, omega: 0.011 }, rk = [0, 0, 0, 0], mix = { family: 1, comps: [c] };
const bad = [
  () => f.alphaDerivs(rk, -1, 300), () => f.pureADerivs(1, rk, c, -300), () => f.pressureAlpha(1, rk, c, 300, -1),
  () => f.zAlpha(1, rk, c, 300, 1e5, 9), () => f.lnPhiAlpha(1, rk, c, 300, -1, 1),
  () => f.mixturePressureAlpha(mix, rk, [1], 300, -1), () => f.mixtureZAlpha(mix, rk, [1], 300, 1e5, 9),
  () => f.mixtureLnPhiAlpha(mix, rk, [1], -300, 1e5, 1),
  () => f.geParams(7, 1, [c], [], [], [], [1], 300, 0, [0]), () => f.geLnPhi(0, 1, [c], [], [], [], [1], 300, 1e5, 9, 0, [0]),
  () => f.kijValue(1, [0], [0], [0], 5, 0, 300), () => f.ptFlashStable(mix, [1], -300, 1e5),
];
for (const g of bad) assert.throws(g, CubicEosError);
// Valid calls of the remaining functions.
close(f.kijValue(2, [0, 0.1, 0.1, 0], [0, 0, 0, 0], [0, 0, 0, 0], 0, 1, 300), 0.1, "kij_value");
const w = f.geParams(0, 1, [c], [], [], [], [1], 300, 0, [0]);
assert.ok(w.a > 0 && w.b > 0);
const s = f.ptFlashStable({ family: 1, comps: [c, { tc: 425.1, pc: 3.8e6, omega: 0.2 }] }, [0.5, 0.5], 300, 1e5);
assert.equal(s.x.length, 2);
console.log("alpha_functions: ok", [...seen.values()].reduce((a, b) => a + b, 0), "rows");
