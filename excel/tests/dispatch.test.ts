import assert from "node:assert/strict";
import { mkdtemp, mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";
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
  for (const family of [NaN, Infinity, -Infinity, -1, 0.5, 4, 2 ** 32]) {
    for (const fn of [omega_a, omega_b]) {
      assert.throws((): number => fn(family), /#NUM!.*family/);
    }
    assert.throws((): number => m_factor(family, 0), /#NUM!.*family/);
    assert.throws((): number => alpha(family, 0, 1), /#NUM!.*family/);
  }
  for (const omega of [NaN, Infinity, -Infinity, -1.01, 3.01]) {
    assert.throws((): number => m_factor(2, omega), /#NUM!.*omega/);
    assert.throws((): number => alpha(2, omega, 1), /#NUM!.*omega/);
  }
  for (const tr of [NaN, Infinity, -Infinity, -1, 0, 100]) {
    assert.throws((): number => alpha(2, 0.3, tr), /#NUM!.*tr/);
  }
  assert.throws((): number => m_factor(2, NaN), /#NUM!.*omega/);
  assert.throws((): number => alpha(2, 0.3, 0), /#NUM!.*tr/);
});

await test("Given wrapper errors, when mapped, then kinds and messages survive", (): void => {
  for (const status of [1, 2, 3, 513, 514, STATUS.PANIC, STATUS.BAD_CALL]) {
    const code = [1, 2].includes(status % 256) ? "#NUM!" : "#VALUE!";
    assert.throws(
      (): never =>
        call((): never => {
          throw new CubicEosError(status, "failure", "omega", "reason");
        }),
      new RegExp(`${code}.*omega.*reason`),
    );
  }
  for (const original of [new Error("unrelated"), "unrelated", null]) {
    assert.throws(
      (): never =>
        call((): never => {
          // eslint-disable-next-line @typescript-eslint/only-throw-error -- Verify non-Error exceptions pass through unchanged.
          throw original;
        }),
      (caught: unknown): boolean => caught === original,
    );
  }
  const custom = new TypeError("custom Excel error");
  setErrorFactory((code, message): Error => {
    assert.equal(code, "#NUM!");
    assert.match(message, /omega/);
    return custom;
  });
  assert.throws(
    (): number => m_factor(2, 4),
    (caught: unknown): boolean => caught === custom,
  );
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
});

const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const excelGate = gate.slice(
  gate.indexOf('step "Excel: eslint (typescript-eslint strict) and prettier --check"'),
);
const disable = "eslint-" + "disable";
const gatePrelude = `set -euo pipefail
step() { echo "$*"; }
`;

await test("Given absent tools, when the Excel gate runs, then it fails without writes", async (): Promise<void> => {
  const parent = new URL("../../target/excel/", import.meta.url);
  await mkdir(parent, { recursive: true });
  const cwd = await mkdtemp(fileURLToPath(new URL("gate-test-", parent)));
  await mkdir(path.join(cwd, "excel"));
  const source = path.join(cwd, "excel", "valid.ts");
  await writeFile(source, `// ${disable}-next-line some-rule -- explicit reason\n`);
  const before = await readFile(source, "utf8");
  const emptyBin = path.join(cwd, "empty-bin");
  await mkdir(emptyBin);
  const fail = gate.match(/^fail\(\) \{[^\n]+\}$/m)?.[0];
  const requireTool = gate.match(/^require_tool\(\) \{\n[\s\S]*?^\}/m)?.[0];
  assert.ok(fail, "gate must define fail");
  assert.ok(requireTool, "gate must define require_tool");
  const helpers = `${fail}\n${requireTool}`;
  const script = `${gatePrelude}${helpers}
for tool in tsc prettier eslint; do
  require_tool "$tool"
done
`;
  const result = spawnSync("/bin/bash", ["-c", script], {
    cwd,
    encoding: "utf8",
    env: { ...process.env, PATH: emptyBin },
  });
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /gate: ERROR: MISSING TOOL: tsc/);
  assert.doesNotMatch(`${result.stdout}${result.stderr}`, /SKIPPED|GATE GREEN/);
  assert.deepEqual(await readdir(path.join(cwd, "excel")), ["valid.ts"]);
  assert.equal(await readFile(source, "utf8"), before);
});

await test("Given malformed lint exceptions, when the gate runs, then file and line are named", async (): Promise<void> => {
  const parent = new URL("../../target/excel/", import.meta.url);
  await mkdir(parent, { recursive: true });
  const cwd = await mkdtemp(fileURLToPath(new URL("gate-test-", parent)));
  await mkdir(path.join(cwd, "excel"));
  for (const comment of [
    `// ${disable}`,
    `// ${disable}-next-line rule`,
    `// ${disable}-next-line -- reason`,
  ]) {
    await writeFile(path.join(cwd, "excel", "invalid.ts"), comment);
    const result = spawnSync("bash", ["-c", gatePrelude + excelGate], { cwd, encoding: "utf8" });
    assert.notEqual(result.status, 0);
    assert.match(
      result.stderr,
      /excel\/invalid.ts:1: lint exception needs named rules and -- reason/,
    );
  }
});
