import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/cubic-eos.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { fixture, pack, results, unpack } from "./lib/fixtures.ts";

type Argument = number | number[][];
type Binding = (...args: Argument[]) => number | number[][];
const bindings = functions as unknown as Record<string, Binding>;
const added =
  "pure_a pure_da_dt pure_b mixture_params mixture_d2a_dt2 rachford_rice phase_compositions residual_enthalpy residual_entropy residual_gibbs z_roots z_phase pressure translated_volume ln_phi_shift wilson_k wilson_ln_k".split(
    " ",
  );

function argumentsFor(name: string, values: number[]): Argument[] {
  const a = [...values];
  const take = (): number => {
    const v = a.shift();
    assert.notEqual(v, undefined);
    return v!;
  };
  const range = (n: number): number[][] => [a.splice(0, n)];
  if (/^(pure_|wilson_)/.test(name)) {
    return [...(name.startsWith("pure_") ? [take()] : []), range(3), ...a];
  }
  if (/^(mixture_|residual_|pressure$)/.test(name)) {
    const family = take(),
      n = take();
    const comps = Array.from({ length: n }, (): number[] => a.splice(0, 3));
    const kij = a.splice(0, take());
    const mix = comps.map((c, i): number[] => [family, ...c, ...kij.slice(i * n, (i + 1) * n)]);
    return [mix, range(n), ...a];
  }
  if (["rachford_rice", "phase_compositions", "translated_volume"].includes(name)) {
    const n = take();
    return [range(n), range(n), ...a];
  }
  return a;
}

await test("Given part 2, when exports are inspected, then all 17 bindings exist", (): void => {
  for (const name of added) assert.equal(typeof bindings[name], "function", name);
});

await test("Given native results, when bound functions replay, then bits and mapped errors match", async (t): Promise<void> => {
  const rows = await results();
  const wasm = process.env.RICEMATH_CUBIC_EOS_WASM;
  assert.ok(wasm, "RICEMATH_CUBIC_EOS_WASM must name the wasm module");
  const wrapper = await load(await readFile(wasm));
  setEngine(wrapper);
  const sources = new Map<string, string[][]>();
  assert.equal(
    (await fixture("cases")).filter((r): boolean => !r[0]?.startsWith("#")).length - 1,
    89,
  );
  let replayed = 0,
    unbound = 0;
  const seen = new Set<string>();
  for (const row of rows) {
    const [, , id, label, args, want, status] = row;
    assert.ok(id && label && args && want && status);
    const [source, line] = label.split(":");
    assert.ok(source && line);
    if (!sources.has(source)) sources.set(source, await fixture(source));
    assert.ok(sources.get(source)?.[Number(line) - 1]?.[0]);
    const name = wrapper.functionNames[Number(id)];
    assert.ok(name);
    const fn = bindings[name];
    if (!fn) {
      unbound++;
      continue;
    }
    const input = argumentsFor(name, unpack(args));
    if (status === "0") {
      const value = fn(...input);
      assert.equal(
        pack(typeof value === "number" ? [value] : value.flat()),
        want,
        `${label} ${name}`,
      );
    } else {
      const code = [1, 2].includes(Number(status) % 256) ? "#NUM!" : "#VALUE!";
      assert.throws((): unknown => fn(...input), new RegExp(code), `${label} ${name}`);
    }
    replayed++;
    seen.add(name);
  }
  for (const name of Object.keys(functions)) assert.ok(seen.has(name), `no replay for ${name}`);
  t.diagnostic(
    `Excel replay: ${replayed} f64 rows with equal bits/errors; ${unbound} unbound rows`,
  );
});
