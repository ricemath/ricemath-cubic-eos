import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import * as js from "../js/cubic-eos.js";

const source = await readFile(new URL("../js/cubic-eos.js", import.meta.url), "utf8");
const types = await readFile(new URL("../js/cubic-eos.d.ts", import.meta.url), "utf8");
assert.doesNotMatch(source, /export\s*(?:\{|default\b)/);
const names = text => [...text.matchAll(/^export (?:async )?(?:const|class|function) (\w+)/gm)]
  .map(m => m[1]).sort();
assert.deepEqual(names(source), Object.keys(js).sort());
assert.deepEqual(names(types), Object.keys(js).sort());
const pkg = JSON.parse(await readFile(new URL("../js/package.json", import.meta.url), "utf8"));
assert.equal(pkg.private, undefined);
for (const key of ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"])
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
const m = await js.load(await readFile(process.argv[2] ?? "target/wasm/ricemath_cubic_eos_wasm.wasm"));
const body = types.match(/export interface Functions extends NumberForms \{([\s\S]*?)\n\}/)?.[1];
assert.ok(body, "Functions declaration");
const forms = await readFile(new URL("../js/number-forms.d.ts", import.meta.url), "utf8");
const members = [...new Set([...(body + "\n" + forms).matchAll(/^  (\w+)\(/gm)].map(m => m[1]))].sort();
assert.deepEqual(members, Object.keys(m.f64).sort());
assert.deepEqual(members, Object.keys(m.f32).sort());
console.log(`types check: ${names(types).length} value exports, ${members.length} functions per precision`);

await import("./number-forms.mjs");
