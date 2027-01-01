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
function argumentsFor(name: string, values: number[], column: boolean): Argument[] {
  const a = [...values];
  const take = (): number => {
    const v = a.shift();
    assert.ok(v !== undefined);
    return v;
  };
  const range = (n: number): number[][] => {
    const values = a.splice(0, n);
    return column ? values.map((v): number[] => [v]) : [values];
  };
  if (/^pure_|^saturation_|^wilson_(k|ln_k|pressure)$/.test(name)) {
    return [...(/^(pure_|saturation_)/.test(name) ? [take()] : []), range(3), ...a];
  }
  if (name.startsWith("wilson_")) {
    const n = take();
    const comps = Array.from({ length: n }, (): number[] => a.splice(0, 3));
    return [comps, range(n), ...a];
  }
  if (
    /^(mixture_|residual_|pressure$|ln_phi$|tangent_plane_distance$|stability_test$|bubble_pressure$|dew_pressure$|pt_flash$)/.test(
      name,
    )
  ) {
    const family = take(),
      n = take();
    const comps = Array.from({ length: n }, (): number[] => a.splice(0, 3));
    const kij = a.splice(0, take());
    const mix = comps.map((c, i): number[] => [family, ...c, ...kij.slice(i * n, (i + 1) * n)]);
    return [mix, range(n), ...(name === "tangent_plane_distance" ? [range(n)] : []), ...a];
  }
  if (["rachford_rice", "phase_compositions", "translated_volume"].includes(name)) {
    const n = take();
    return [range(n), range(n), ...a];
  }
  return a;
}
await test("Given part 2, when exports are inspected, then all 17 bindings exist", (): void => {
  assert.equal(pack(unpack("-")), "-");
  for (const name of added) assert.equal(typeof bindings[name], "function", name);
});
// Numeric worksheet cells use plain bindings; F32, Ratio and I64 are JavaScript number forms.
const worksheetMember = (name: string): boolean =>
  name !== "call" && !/(?:F32|Ratio|I64)$/.test(name);
await test("Given native results, when bound functions replay, then bits and mapped errors match", async (t): Promise<void> => {
  const rows = await results();
  const wasm = process.env.RICEMATH_CUBIC_EOS_WASM;
  assert.ok(wasm, "RICEMATH_CUBIC_EOS_WASM must name the wasm module");
  const wrapper = await load(await readFile(wasm));
  setEngine(wrapper);
  assert.equal((await fixture("cases")).size - 1, 89);
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = [...source.matchAll(/@customfunction (\w+)/g)].map((m): string => m[1] ?? "");
  function requireBinding(member: string, available: Record<string, Binding>): void {
    const name = member.replace(/[A-Z]/g, (c): string => `_${c.toLowerCase()}`);
    assert.equal(typeof available[name], "function", `missing custom function for ${member}`);
    assert.equal(ids.filter((id): boolean => id === name.toUpperCase()).length, 1, member);
  }
  for (const member of Object.keys(wrapper.f64).filter(worksheetMember)) {
    requireBinding(member, bindings);
    const name = member.replace(/[A-Z]/g, (c): string => `_${c.toLowerCase()}`);
    const missing = Object.fromEntries(
      Object.entries(bindings).filter(([key]): boolean => key !== name),
    );
    assert.throws((): void => {
      requireBinding(member, missing);
    }, new RegExp(member));
  }
  let replayed = 0;
  const seen = new Set<string>();
  for (const row of rows) {
    const [, , id, label, args, want, status] = row;
    assert.ok(id && label && args && want && status);
    const name = wrapper.functionNames[Number(id)];
    assert.ok(name);
    const fn = bindings[name];
    assert.ok(fn, `missing custom function for ${name}`);
    for (const column of [false, true]) {
      const input = argumentsFor(name, unpack(args), column);
      if (status === "0") {
        const value: number | number[][] = fn(...input);
        if (Array.isArray(value)) {
          if (["ln_phi", "saturation_z"].includes(name)) {
            assert.ok(
              value.every((r): boolean => r.length === 1),
              "list spills as a column",
            );
          } else assert.equal(value.length, 1, "struct spills as one row");
        }
        assert.equal(
          pack(typeof value === "number" ? [value] : value.flat()),
          want,
          `${label} ${name}`,
        );
      } else {
        const code = [1, 2].includes(Number(status) % 256) ? "#NUM!" : "#VALUE!";
        assert.throws((): unknown => fn(...input), new RegExp(code), `${label} ${name}`);
      }
    }
    replayed++;
    seen.add(name);
  }
  // component, familyCode, invalid and form are shared helpers, not functions. The alpha family has its reference file tests/data/alpha.tsv, replayed by wasm/tests/alpha_functions.mjs.
  const alphaFamily = [
    "alpha_derivs",
    "pure_a_derivs",
    "pressure_alpha",
    "z_alpha",
    "ln_phi_alpha",
  ];
  alphaFamily.push("mixture_pressure_alpha", "mixture_z_alpha", "mixture_ln_phi_alpha");
  alphaFamily.push("ge_params", "ge_ln_phi", "kij_value", "pt_flash_stable");
  // The energy flash, critical point and envelope functions are replayed by energy_envelope.test.ts.
  alphaFamily.push("ph_flash", "ps_flash", "critical_point", "critical_point_from");
  alphaFamily.push("phase_envelope", "phase_envelope_with_options", "full_phase_envelope");
  for (const name of Object.keys(functions))
    if (!alphaFamily.includes(name) && !/^(component|familyCode|invalid|form)$/.test(name))
      assert.ok(seen.has(name), `no replay for ${name}`);
  assert.equal(replayed, rows.length);
  t.diagnostic(
    `Excel replay: ${String(replayed)} f64 rows with equal bits/errors; zero unbound rows`,
  );
});
await test("Given malformed ranges and codes, when called, then NUM prevents coercion", (): void => {
  for (const code of [NaN, Infinity, -1, 0.5, 4, 2 ** 32]) {
    assert.throws((): unknown => bindings.z_roots?.(code, 0, 1), /#NUM!.*family/);
    assert.throws((): unknown => bindings.z_phase?.(2, 0, 1, code), /#NUM!.*phase/);
  }
  for (const comp of [[], [[1, 2]], [[1, 2, 3, 4]]]) {
    assert.throws((): unknown => bindings.pure_b?.(2, comp), /#NUM!.*comp/);
  }
  for (const mix of [
    [],
    [[2, 1, 2]],
    [
      [2, 1, 2, 0],
      [1, 1, 2, 0],
    ],
  ]) {
    assert.throws((): unknown => bindings.mixture_params?.(mix, [[1]], 1), /#NUM!/);
  }
});
