// Given wasm/js/README.md and the built module, when the README is read, then the first `## Example (Node)`
// code block runs on the package and prints the output of its comments, the sections are in the order of the
// row, every link starts with https:// and no line names the old repository name.
// Usage: node --test wasm/tests/readme.mjs [module.wasm]
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const js = join(root, "wasm/js");
const readme = readFileSync(join(js, "README.md"), "utf8");
const SECTIONS = ["# @ricemath/cubic-eos", "## Install", "## Example (Node)", "## Example (browser)", "## Functions",
  "## Errors", "## Numbers and accuracy", "## Documentation", "## Licence"];
const OLD_NAME = "ricemath-cubic-eos-rust";

// Throws an error that names the line when a line has the old repository name or a link without https://.
const checkLines = text => {
  text.split("\n").forEach((line, index) => {
    const at = `README line ${index + 1}: ${line}`;
    if (line.includes(OLD_NAME)) throw new Error(`${at} names ${OLD_NAME}`);
    for (const match of line.matchAll(/\]\(([^)]*)\)|<([a-z]+:[^>]*)>|\b(?:[a-z]+:\/\/|www\.)[^\s)>`]*/g)) {
      const target = match[1] ?? match[2] ?? match[0];
      if (!target.startsWith("https://")) throw new Error(`${at} has a link that does not start with https://`);
    }
  });
};

const wasmPath = () => [process.argv.find((a, i) => i > 1 && a.endsWith(".wasm")),
  join(js, "cubic-eos.wasm"), join(root, "target/wasm/ricemath_cubic_eos_wasm.wasm"),
  join(root, "target/wasm32-unknown-unknown/release/ricemath_cubic_eos_wasm.wasm")]
  .find(p => p && existsSync(p));

test("the first Node example runs on the built package and prints the output of its comments", () => {
  const block = /^## Example \(Node\)\n+```js\n([\s\S]*?)\n```/m.exec(readme);
  assert.ok(block, "a js block after ## Example (Node)");
  const code = block[1];
  const expected = code.split("\n").flatMap(line => { const m = / \/\/ -> (.*)$/.exec(line); return m ? [m[1]] : []; });
  assert.ok(expected.length >= 2, "expected output in comments");
  const wasm = wasmPath();
  assert.ok(wasm, "a built module (run wasm/build-npm.sh or the gate build step)");
  const dir = join(root, "target/readme-test");
  const pkgDir = join(dir, "node_modules/@ricemath/cubic-eos");
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(pkgDir, { recursive: true });
  for (const file of ["package.json", "cubic-eos.js", "cubic-eos.d.ts"]) copyFileSync(join(js, file), join(pkgDir, file));
  copyFileSync(wasm, join(pkgDir, "cubic-eos.wasm"));
  writeFileSync(join(dir, "example.mjs"), code);
  const out = execFileSync("node", ["example.mjs"], { cwd: dir, encoding: "utf8" });
  rmSync(dir, { recursive: true, force: true });
  assert.deepEqual(out.trimEnd().split("\n"), expected);
});

test("the sections are in the order of the row", () => {
  const found = readme.split("\n").filter(l => /^#{1,2} /.test(l) && !readme.slice(0, 0).includes(l));
  const headings = [];
  let fence = false;
  for (const line of readme.split("\n")) {
    if (line.startsWith("```")) fence = !fence;
    else if (!fence && /^#{1,2} /.test(line)) headings.push(line);
  }
  assert.ok(found.length > 0);
  assert.deepEqual(headings, SECTIONS);
  assert.ok(readme.includes("https://github.com/ricemath/ricemath-cubic-eos/blob/HEAD/docs/wasm.md"));
});

test("every link starts with https:// and no line names the old repository name", () => {
  checkLines(readme);
});

test("a line with the old repository name fails and the error names the line", () => {
  const bad = `${readme}\nSee https://github.com/ricemath/${OLD_NAME}/\n`;
  const lines = bad.split("\n").length;
  assert.throws(() => checkLines(bad), error => error.message.includes(`README line ${lines - 1}:`) && error.message.includes(OLD_NAME));
  assert.throws(() => checkLines("[x](docs/wasm.md)"), /does not start with https/);
});
