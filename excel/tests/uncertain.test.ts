import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/cubic-eos.js";
import { setEngine } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as u from "../src/uncertain.ts";
import type { Cells } from "../src/uncertain.ts";

const wasm = process.env.RICEMATH_CUBIC_EOS_WASM ?? "target/wasm/ricemath_cubic_eos_wasm.wasm";
setEngine(await load(await readFile(wasm)));
console.warn = (): void => undefined;

const reference = (await readFile("tests/data/uncertain_reference.tsv", "utf8"))
  .split("\n")
  .filter((l): boolean => l !== "" && !l.startsWith("#") && !l.startsWith("function\t"))
  .map((l): string[] => l.split("\t"));

function forms(form: string): number[][] {
  if (form === "rk") return [[0, 0, 0, 0]];
  const [kind, values] = form.split(":");
  return [[kind === "twu" ? 1 : 2, ...(values ?? "").split(",").map(Number)]];
}
/** The reference deviation: one measured input, the first; the others are exact. */
const sdOf = (v: number): number => Math.abs(v) * 1e-7 + 1e-9;

/** Call the _U function of a reference row; the first input carries the deviation. */
function callRow(row: string[]): Cells {
  const [fn = "", family = "", form = "", phase = "", inputs = ""] = row;
  const x = inputs.split(",").map(Number);
  const s = x.map((v, i): number => (i === 0 ? sdOf(v) : 0));
  const fam = Number(family);
  const ph = Number(phase);
  const comp = [x.slice(0, 3)];
  const csd = [s.slice(0, 3)];
  const f = forms(form);
  const [, , , x3 = 0, x4 = 0] = x;
  const [, , , s3 = 0, s4 = 0] = s;
  const [x0 = 0, x1 = 0, x2 = 0] = x;
  const [s0 = 0, s1 = 0, s2 = 0] = s;
  switch (fn) {
    case "pure_b":
      return u.pure_b_u(fam, comp, csd);
    case "wilson_k":
      return u.wilson_k_u(comp, x3, x4, csd, s3, s4);
    case "wilson_ln_k":
      return u.wilson_ln_k_u(comp, x3, x4, csd, s3, s4);
    case "wilson_pressure":
      return u.wilson_pressure_u(comp, x3, csd, s3);
    case "ln_phi_shift":
      return u.ln_phi_shift_u(x0, x1, x2, s0, s1, s2);
    case "z_roots":
      return u.z_roots_u(fam, x0, x1, s0, s1);
    case "z_phase":
      return u.z_phase_u(fam, x0, x1, ph, s0, s1);
    case "saturation_pressure":
      return u.saturation_pressure_u(fam, comp, x3, csd, s3);
    case "saturation_z":
      return u.saturation_z_u(fam, comp, x3, csd, s3);
    case "saturation_temperature":
      return u.saturation_temperature_u(fam, comp, x3, csd, s3);
    case "alpha_derivs":
      return u.alpha_derivs_u(f, x0, x1, s0, s1);
    case "pure_a_derivs":
      return u.pure_a_derivs_u(fam, f, comp, x3, csd, s3);
    case "pressure_alpha":
      return u.pressure_alpha_u(fam, f, comp, x3, x4, csd, s3, s4);
    case "z_alpha":
      return u.z_alpha_u(fam, f, comp, x3, x4, ph, csd, s3, s4);
    case "ln_phi_alpha":
      return u.ln_phi_alpha_u(fam, f, comp, x3, x4, ph, csd, s3, s4);
    default:
      throw new Error(fn);
  }
}
function rowIndex(fn: string, output: string, phase: string): number {
  if (fn === "z_roots") return Number(phase);
  if (fn === "saturation_z") return output === "z_l" ? 0 : 1;
  if (["alpha_derivs", "pure_a_derivs"].includes(fn)) return ["value", "d1", "d2"].indexOf(output);
  if (fn === "ln_phi_alpha") return output === "ln_phi" ? 0 : 1;
  return 0;
}
function close(a: unknown, b: number, tolerance: number, what: string): void {
  assert.equal(typeof a, "number", what);
  const x = a as number;
  assert.ok(Math.abs(x - b) <= tolerance * Math.max(Math.abs(b), 1e-300) + 1e-300, `${what}: ${String(x)} vs ${String(b)}`);
}

await test("Given the reference table, when the _U functions run, then value and std_dev agree with it", (): void => {
  let compared = 0;
  for (const row of reference) {
    const [fn = "", , , phase = "", , output = "", value = "0", gradient = ""] = row;
    const cells = callRow(row);
    const line = cells[rowIndex(fn, output, phase)];
    assert.ok(line, `${fn} ${output}: output row`);
    close(line[0], Number(value), 1e-9, `${fn} ${output} value`);
    if (line[2] === "") {
      const g = Number(gradient.split(",")[0]);
      const x = Number((row[4] ?? "").split(",")[0]);
      close(line[1], Math.abs(g) * sdOf(x), 1e-6, `${fn} ${output} std_dev`);
    }
    compared++;
  }
  assert.ok(compared > 300, `rows compared: ${String(compared)}`);
});

await test("Given exact inputs, when a _U function runs, then std_dev is 0 and value has the plain bits", (): void => {
  const comp = [[190.564, 4599200, 0.01142]];
  const zero = [[0, 0, 0]];
  const cells = u.pure_a_u(2, comp, 150, zero, 0);
  assert.deepEqual(cells, [[plain.pure_a(2, comp, 150), 0, ""]]);
  // Excel passes an empty cell as "": the type of a numeric range does not show this.
  const emptySd = [["", "", ""]] as unknown as number[][];
  const empty = u.pure_a_u(2, comp, 150, emptySd, 0);
  assert.deepEqual(empty, cells);
  assert.deepEqual(u.m_factor_u(2, 0.3, 0), [[plain.m_factor(2, 0.3), 0, ""]]);
});

await test("Given a bad std_dev, when a _U function runs, then the error is NUM and names std_dev", (): void => {
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws((): Cells => u.m_factor_u(2, 0.3, bad), /#NUM!.*std_dev/);
  }
  assert.throws((): Cells => u.pure_b_u(2, [[190.564, 4599200, 0.01142]], [[0, -1, 0]]), /#NUM!.*std_dev/);
  assert.throws((): Cells => u.pure_b_u(2, [[190.564, 4599200, 0.01142]], [[0, 0]]), /#NUM!.*comp_sd/);
});

await test("Given a value outside its range, when a _U function runs, then the error is as in the plain call", (): void => {
  assert.throws((): Cells => u.m_factor_u(2, 3.5, 0.01), /#NUM!.*omega/);
  assert.throws((): Cells => u.m_factor_u(7, 0.3, 0.01), /#NUM!.*family/);
});

await test("Given two std devs reach a limit, when a _U function runs, then the full result has a near_limit note", (): void => {
  const cells = u.m_factor_u(2, 2.9, 0.1);
  assert.equal(cells.length, 1);
  assert.equal(cells[0]?.[0], plain.m_factor(2, 2.9));
  assert.match(String(cells[0]?.[2]), /near_limit.*omega/);
});
