import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";

function sandbox(): string {
  const root = mkdtempSync(path.join(tmpdir(), "cubiceos-addin-"));
  cpSync("excel", path.join(root, "excel"), { recursive: true });
  return root;
}
function run(root: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [path.join(root, "excel/tools/addin.mjs"), ...args], {
    encoding: "utf8",
    timeout: 10000,
  });
}
function change(root: string, file: string, from: string, to: string): void {
  const target = path.join(root, "excel", file);
  const text = readFileSync(target, "utf8");
  assert.ok(text.includes(from));
  writeFileSync(target, text.replace(from, to));
}
await test("Given JSDoc, when metadata is checked, then 37 scalar and matrix functions match", (): void => {
  assert.equal(run(process.cwd(), "functions-json", "--check").status, 0);
  const metadata = JSON.parse(readFileSync("excel/generated/functions.json", "utf8")) as {
    functions: { id: string; result: { dimensionality: string } }[];
  };
  assert.equal(metadata.functions.length, 37);
  assert.ok(metadata.functions.some((f): boolean => f.result.dimensionality === "matrix"));
});
await test("Given changed param text, when checked, then the first differing line names OMEGA_A", (): void => {
  const root = sandbox();
  change(root, "src/functions.ts", "@param family Dimensionless", "@param family Changed");
  const result = run(root, "functions-json", "--check");
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /OMEGA_A.*line \d+/);
});
await test("Given missing descriptions, when generated, then the function is named", (): void => {
  for (const [from, to] of [
    ["Return the family\u0027s dimensionless critical attraction constant.", ""],
    ["@param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.", "@param family"],
  ]) {
    assert.ok(from !== undefined && to !== undefined);
    const root = sandbox();
    change(root, "src/functions.ts", from, to);
    const result = run(root, "functions-json");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /OMEGA_A/);
  }
});
await test("Given a manifest, when checked, then namespace, resources and XML are validated", (): void => {
  assert.equal(run(process.cwd(), "check-manifest").status, 0);
  for (const [from, to] of [
    ["CUBICEOS", "WRONG"],
    ["/excel/src/register.js", "/missing.js"],
    ["</Hosts>", "</Broken>"],
    ["0.1.0.0", "0.2.0.0"],
  ]) {
    assert.ok(from !== undefined && to !== undefined);
    const root = sandbox();
    change(root, "manifest.xml", from, to);
    assert.notEqual(run(root, "check-manifest").status, 0);
  }
});
await test("Given metadata, when runtime bindings are inspected, then every id maps to its export", (): void => {
  const source = readFileSync("excel/src/register.ts", "utf8");
  const bindings = [...source.matchAll(/^  ([A-Z_0-9]+): functions\.([a-z_0-9]+),$/gm)];
  const metadata = JSON.parse(readFileSync("excel/generated/functions.json", "utf8")) as {
    functions: { id: string }[];
  };
  assert.deepEqual(
    bindings.map((m): string => m[1] ?? "").sort(),
    metadata.functions.map((f): string => f.id).sort(),
  );
  for (const m of bindings) assert.equal(m[2], m[1]?.toLowerCase());
});
