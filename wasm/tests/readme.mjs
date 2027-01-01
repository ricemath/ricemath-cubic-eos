// Given wasm/js/README.md and the built module, when the README is read, then each Quick start program and each
// function example runs on the package and prints the text block after it, the sections are in the order of the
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
const SECTIONS = ["# @ricemath/cubic-eos, for JavaScript and TypeScript", "## Install", "## Quick start", "## Functions",
  "## Numbers with an uncertainty", "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes"];
const OLD_NAME = "ricemath-cubic-eos-rust";

// Throws an error that names the line when a line has the old repository name or a link without https://.
const checkLines = text => {
  text.split("\n").forEach((line, index) => {
    const at = `README line ${index + 1}: ${line}`;
    if (line.includes(OLD_NAME)) throw new Error(`${at} names ${OLD_NAME}`);
    for (const match of line.matchAll(/\]\(([^)]*)\)|<([a-z]+:[^>]*)>|\b(?:[a-z]+:\/\/|www\.)[^\s)>`]*/g)) {
      const target = match[1] ?? match[2] ?? match[0];
      if (!target.startsWith("https://") && !target.startsWith("#")) throw new Error(`${at} has a link that does not start with https://`);
    }
  });
};

const wasmPath = () => [process.argv.find((a, i) => i > 1 && a.endsWith(".wasm")),
  join(js, "cubic-eos.wasm"), join(root, "target/wasm/ricemath_cubic_eos_wasm.wasm"),
  join(root, "target/wasm32-unknown-unknown/release/ricemath_cubic_eos_wasm.wasm")]
  .find(p => p && existsSync(p));

// Returns the pairs of a code block and the text block right after it, for the blocks of the given language.
const pairs = (text, lang) => [...text.matchAll(new RegExp("```" + lang + "\\n([\\s\\S]*?)\\n```\\n\\n```text\\n([\\s\\S]*?)\\n```", "g"))]
  .map(m => ({ code: m[1], out: m[2] }));

// Runs a program in a copy of the package and returns its printed lines.
const runOnPackage = code => {
  const wasm = wasmPath();
  assert.ok(wasm, "a built module (run wasm/build-npm.sh or the gate build step)");
  const dir = join(root, "target/readme-test");
  const pkgDir = join(dir, "node_modules/@ricemath/cubic-eos");
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(pkgDir, { recursive: true });
  for (const file of ["package.json", "cubic-eos.js", "cubic-eos.d.ts", "number-forms.js", "number-exact.js", "number-runtime.js", "number-forms.d.ts"]) copyFileSync(join(js, file), join(pkgDir, file));
  copyFileSync(wasm, join(pkgDir, "cubic-eos.wasm"));
  writeFileSync(join(dir, "example.mjs"), code);
  const out = execFileSync("node", ["example.mjs"], { cwd: dir, encoding: "utf8" });
  rmSync(dir, { recursive: true, force: true });
  return out.trimEnd();
};
const part = name => { const i = readme.indexOf(`\n## ${name}\n`); return readme.slice(i, readme.indexOf("\n## ", i + 1)); };

test("the Quick start programs run on the built package and print the text block after each", () => {
  const found = pairs(part("Quick start"), "js");
  assert.equal(found.length, 2, "one program with a result and one with an error");
  for (const { code, out } of found) assert.equal(runOnPackage(code), out);
});

test("every function example runs on the built package and prints the text block after it", () => {
  const functions = part("Functions");
  const setup = /```js setup\n([\s\S]*?)\n```/.exec(functions);
  assert.ok(setup, "a js setup block");
  const found = pairs(functions, "js");
  const names = [...functions.matchAll(/^### `(\w+)`$/gm)].map(m => m[1]);
  assert.ok(names.length >= 37, "a section for each function");
  const withExample = functions.split(/^(?=### `)/m).filter(b => b.startsWith("### `") && b.includes("```js\n")).length;
  assert.equal(found.length, withExample, "each js example has its text block");
  assert.ok(found.length >= 37, "the examples of the first 37 sections stay");
  assert.deepEqual(runOnPackage(`${setup[1]}\n${found.map(f => f.code).join("\n")}\n`).split("\n"), found.map(f => f.out));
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
  assert.ok(readme.includes("https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/wasm.md"));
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

// Each new form needs an executable example because bigint results cannot use JSON.stringify.
test("number type examples print their documented results", () => {
  const found = pairs(part("Number types"), "js");
  assert.equal(found.length, 1);
  for (const {code, out} of found)
    assert.equal(runOnPackage('import { load } from "@ricemath/cubic-eos";\nconst m = await load();\n' + code), out);
});
