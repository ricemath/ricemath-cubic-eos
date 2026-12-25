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
const at = (a: number[], i: number): number => a[i] ?? 0;

interface Row {
  fam: number;
  ph: number;
  f: number[][];
  comp: number[][];
  csd: number[][];
  x: number[];
  s: number[];
}
type Caller = (r: Row) => Cells;

const callers: Record<string, Caller> = {
  pure_b: (r): Cells => u.pure_b_u(r.fam, r.comp, r.csd),
  wilson_k: (r): Cells =>
    u.wilson_k_u(r.comp, at(r.x, 3), at(r.x, 4), r.csd, at(r.s, 3), at(r.s, 4)),
  wilson_ln_k: (r): Cells =>
    u.wilson_ln_k_u(r.comp, at(r.x, 3), at(r.x, 4), r.csd, at(r.s, 3), at(r.s, 4)),
  wilson_pressure: (r): Cells => u.wilson_pressure_u(r.comp, at(r.x, 3), r.csd, at(r.s, 3)),
  ln_phi_shift: (r): Cells =>
    u.ln_phi_shift_u(at(r.x, 0), at(r.x, 1), at(r.x, 2), at(r.s, 0), at(r.s, 1), at(r.s, 2)),
  z_roots: (r): Cells => u.z_roots_u(r.fam, at(r.x, 0), at(r.x, 1), at(r.s, 0), at(r.s, 1)),
  z_phase: (r): Cells => u.z_phase_u(r.fam, at(r.x, 0), at(r.x, 1), r.ph, at(r.s, 0), at(r.s, 1)),
  saturation_pressure: (r): Cells =>
    u.saturation_pressure_u(r.fam, r.comp, at(r.x, 3), r.csd, at(r.s, 3)),
  saturation_z: (r): Cells => u.saturation_z_u(r.fam, r.comp, at(r.x, 3), r.csd, at(r.s, 3)),
  saturation_temperature: (r): Cells =>
    u.saturation_temperature_u(r.fam, r.comp, at(r.x, 3), r.csd, at(r.s, 3)),
  alpha_derivs: (r): Cells => u.alpha_derivs_u(r.f, at(r.x, 0), at(r.x, 1), at(r.s, 0), at(r.s, 1)),
  pure_a_derivs: (r): Cells => u.pure_a_derivs_u(r.fam, r.f, r.comp, at(r.x, 3), r.csd, at(r.s, 3)),
  pressure_alpha: (r): Cells =>
    u.pressure_alpha_u(r.fam, r.f, r.comp, at(r.x, 3), at(r.x, 4), r.csd, at(r.s, 3), at(r.s, 4)),
  z_alpha: (r): Cells =>
    u.z_alpha_u(r.fam, r.f, r.comp, at(r.x, 3), at(r.x, 4), r.ph, r.csd, at(r.s, 3), at(r.s, 4)),
  ln_phi_alpha: (r): Cells =>
    u.ln_phi_alpha_u(
      r.fam,
      r.f,
      r.comp,
      at(r.x, 3),
      at(r.x, 4),
      r.ph,
      r.csd,
      at(r.s, 3),
      at(r.s, 4),
    ),
};

/** Call the _U function of a reference row; the first input carries the deviation. */
function callRow(row: string[]): Cells {
  const [fn = "", family = "", form = "", phase = "", inputs = ""] = row;
  const x = inputs.split(",").map(Number);
  const s = x.map((v, i): number => (i === 0 ? sdOf(v) : 0));
  const caller = callers[fn];
  if (caller === undefined) throw new Error(fn);
  return caller({
    fam: Number(family),
    ph: Number(phase),
    f: forms(form),
    comp: [x.slice(0, 3)],
    csd: [s.slice(0, 3)],
    x,
    s,
  });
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
  assert.ok(
    Math.abs(x - b) <= tolerance * Math.max(Math.abs(b), 1e-300) + 1e-300,
    `${what}: ${String(x)} vs ${String(b)}`,
  );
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
  assert.throws(
    (): Cells => u.pure_b_u(2, [[190.564, 4599200, 0.01142]], [[0, -1, 0]]),
    /#NUM!.*std_dev/,
  );
  assert.throws(
    (): Cells => u.pure_b_u(2, [[190.564, 4599200, 0.01142]], [[0, 0]]),
    /#NUM!.*comp_sd/,
  );
});

await test("Given a value outside its range, when a _U function runs, then the error is as in the plain call", (): void => {
  assert.throws((): Cells => u.m_factor_u(2, 3.5, 0.01), /#NUM!.*omega/);
  assert.throws((): Cells => u.m_factor_u(7, 0.3, 0.01), /#NUM!.*family/);
});

await test("Given two std devs reach a limit, when a _U function runs, then the full result has a near_limit note", (): void => {
  const cells = u.m_factor_u(2, 2.9, 0.1);
  assert.equal(cells.length, 1);
  const row = cells[0] ?? [];
  assert.equal(row[0], plain.m_factor(2, 2.9));
  assert.match(String(row[2]), /near_limit.*omega/);
});
