import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/cubic-eos.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

// Given the reference files of tests/data (read in place), when each energy flash, critical point and
// envelope custom function runs a row, then the cells agree at the tolerance of the Rust test.
const wasm = process.env.RICEMATH_CUBIC_EOS_WASM;
assert.ok(wasm, "RICEMATH_CUBIC_EOS_WASM must name the wasm module");
setEngine(await load(await readFile(wasm)));

async function rows(path: string): Promise<string[][]> {
  const text = await readFile(new URL(`../../${path}`, import.meta.url), "utf8");
  return text
    .split("\n")
    .filter((line): boolean => line !== "" && !line.startsWith("#"))
    .map((line): string[] => line.split("\t"));
}
const cases = new Map<string, Record<string, number[]>>();
for (const [id, field, values] of (await rows("tests/fixtures/cases.tsv")).slice(1)) {
  assert.ok(id && field && values !== undefined);
  const entry = cases.get(id) ?? {};
  entry[field] = values === "-" ? [] : values.split(",").map(Number);
  cases.set(id, entry);
}
function caseOf(code: string | undefined): Record<string, number[]> {
  const found = cases.get(String(Number(code)));
  assert.ok(found, `no case ${String(code)}`);
  return found;
}
function mixRange(family: number, c: Record<string, number[]>): number[][] {
  const { tc, pc, omega, kij } = c;
  assert.ok(tc && pc && omega && kij);
  const n = tc.length;
  return tc.map((value, i): number[] => [
    family,
    value,
    pc[i] ?? 0,
    omega[i] ?? 0,
    ...(kij.length ? kij.slice(i * n, i * n + n) : []),
  ]);
}
function near(
  got: number | undefined,
  want: number,
  rel: number,
  abs: number,
  where: string,
): void {
  assert.ok(
    got !== undefined && Math.abs(got - want) <= abs + rel * Math.abs(want),
    `${where}: ${String(got)} vs ${String(want)}`,
  );
}

await test("Given flash_energy.tsv, when PH_FLASH and PS_FLASH run, then T, V, Z, x and y agree at 2e-8", async (): Promise<void> => {
  let count = 0;
  for (const f of (await rows("tests/data/flash_energy.tsv")).slice(1)) {
    const c = caseOf(f[2]);
    const n = c.tc?.length ?? 0;
    const cp = Array.from({ length: n }, (_, i): number[] => [30 + 5 * i, 0.01, 0.00001]);
    const ref = Array.from({ length: n }, (_, i): number[] => [300, 1e5, 100 * i, i]);
    const t = Number(f[4]);
    const solve = f[0] === "ph_flash" ? functions.ph_flash : functions.ps_flash;
    const r = solve(
      mixRange(Number(f[1]), c),
      [c.x ?? []],
      cp,
      ref,
      Number(f[5]),
      Number(f[6]),
      t * 0.95,
      t * 1.05,
    )[0];
    assert.ok(r);
    const where = `${String(f[0])} ${String(f[1])}/${String(f[2])}`;
    near(r[0], t, 2e-8, 1e-8, where);
    near(r[2], Number(f[8]), 2e-8, 1e-8, where);
    near(r[3], Number(f[9]), 2e-8, 1e-8, where);
    near(r[4], Number(f[10]), 2e-8, 1e-8, where);
    (f[11] ?? "").split("~").forEach((s, i): void => {
      near(r[6 + i], Number(s), 2e-8, 1e-8, where);
    });
    count++;
  }
  assert.equal(count, 64);
});

await test("Given critical_replay.tsv, when CRITICAL_POINT and CRITICAL_POINT_FROM run, then T, P and V agree at 1e-5", async (): Promise<void> => {
  let count = 0;
  for (const f of (await rows("tests/data/critical_replay.tsv")).filter(
    (r): boolean => r[0]?.startsWith("critical_point") === true,
  )) {
    const c = caseOf(f[2]);
    const mix = mixRange(Number(f[1]), c);
    const r =
      f[0] === "critical_point"
        ? functions.critical_point(mix, [c.x ?? []])[0]
        : functions.critical_point_from(
            mix,
            [c.x ?? []],
            Number(f[3]) * 1.01,
            Number(f[5]) * 1.01,
          )[0];
    assert.ok(r);
    [3, 4, 5].forEach((col, i): void => {
      near(r[i], Number(f[col]), 1e-5, 0, `${String(f[0])} ${String(f[2])}`);
    });
    count++;
  }
  assert.equal(count, 12);
});

await test("Given the envelope rows, when PHASE_ENVELOPE and the options form run, then the cells agree at 32768 eps", async (): Promise<void> => {
  const c = caseOf("2");
  const bubble = functions.phase_envelope(mixRange(1, c), [c.x ?? []], 180);
  assert.equal(bubble.length, 8);
  let count = 0;
  for (const f of (await rows("tests/data/envelope.tsv")).slice(1)) {
    if (f[0] !== "phase_envelope" || f[4] !== "64" || f[1] !== "1") continue;
    const row = bubble[Number(f[5])];
    assert.ok(row);
    const want = (f[7] ?? "").split(",").map(Number);
    want.forEach((value, i): void => {
      near(
        row[i === 0 ? 0 : i === 1 ? 1 : i + 2],
        value,
        32768 * 2 ** -52,
        0,
        `envelope ${String(f[5])}`,
      );
    });
    count++;
  }
  assert.equal(count, 8);
  const dew = functions.phase_envelope_with_options(mixRange(1, c), [c.x ?? []], 180, 1, 1 / 32, 8);
  assert.equal(dew.length, 8);
  const full = functions.full_phase_envelope(
    [
      [2, 190.56, 4.5992e6, 0.0114],
      [2, 425.125, 3.796e6, 0.201],
    ],
    [[0.4, 0.6]],
    250,
    1 / 32,
    400,
  );
  const last = full[full.length - 1];
  assert.ok(full[0]?.slice(0, 6).every(Number.isFinite) && Number.isNaN(full[0]?.[6]));
  assert.ok(full[0]?.slice(0, 6).every(Number.isFinite) && Number.isNaN(full[0][6]));
});

await test("Given invalid input, when each function runs, then the usual Excel error comes back", (): void => {
  const c = caseOf("2");
  const mix = mixRange(2, c);
  const z = [c.x ?? []];
  const n = c.tc?.length ?? 0;
  const cp = Array.from({ length: n }, (): number[] => [30, 0.01, 0.00001]);
  const ref = Array.from({ length: n }, (): number[] => [300, 1e5, 0, 0]);
  for (const run of [
    (): unknown => functions.ph_flash(mix, z, cp, ref, -1, 0, 250, 400),
    (): unknown => functions.ps_flash(mix, z, cp, ref, 1e5, 0, 400, 250),
    (): unknown => functions.critical_point(mix, [[0, 0]]),
    (): unknown => functions.critical_point_from(mix, z, -1, 1e-4),
    (): unknown => functions.phase_envelope(mix, z, -180),
    (): unknown => functions.phase_envelope_with_options(mix, z, 180, 5, 1 / 32, 8),
    (): unknown => functions.full_phase_envelope(mix, z, 180, 2, 8),
  ])
    assert.throws(run, /#NUM!|#VALUE!/);
});
