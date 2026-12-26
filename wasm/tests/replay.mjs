import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { load, CubicEosError } from "../js/cubic-eos.js";

const module = await WebAssembly.compile(await readFile(
  process.argv[3] ?? "target/wasm/ricemath_cubic_eos_wasm.wasm"));
assert.deepEqual(WebAssembly.Module.imports(module), []);
const m = await load(module);
const bytes = new DataView(new ArrayBuffer(8));
const fromBits = s => { bytes.setBigUint64(0, BigInt(`0x${s}`)); return bytes.getFloat64(0); };
const toBits = n => { bytes.setFloat64(0, n); return bytes.getBigUint64(0).toString(16).padStart(16, "0"); };
const unpack = s => s === "-" ? [] : s.split(",").map(fromBits);
const pack = a => a.length ? a.map(toBits).join(",") : "-";
const seen = new Set();
let count = 0, end, differences = 0;
for (const line of (await readFile(process.argv[2] ?? "target/wasm/fixture_results.tsv", "utf8")).trimEnd().split("\n")) {
  if (line.startsWith("END ")) { assert.equal(end, undefined); end = Number(line.slice(4)); continue; }
  assert.equal(end, undefined, "row after END");
  const f = line.split("\t");
  assert.equal(f.length, 8);
  const [tag, type, number, label, args, want, status, field] = f;
  assert.equal(tag, "R");
  assert.ok(type === "f64" || type === "f32");
  const id = Number(number), name = m.functionNames[id];
  assert.ok(name, `unknown function ${number}`);
  seen.add(`${type}:${id}`);
  let result = [], code = 0, input = "-";
  try { result = m[type].call(name, unpack(args)); }
  catch (error) {
    if (!(error instanceof CubicEosError)) throw error;
    code = error.status; input = error.input || "-";
  }
  if (code !== Number(status) || pack(result) !== want || input !== field) {
    if (differences++ < 20) console.error(`${label} ${type} ${name}: expected ${status}/${want}/${field}, got ${code}/${pack(result)}/${input}`);
  }
  count++;
}
assert.equal(count, end, "row count differs from END");
// The twelve alpha-family functions have their reference file in tests/data/alpha.tsv, replayed by alpha_functions.mjs.
const alphaFamily = new Set(["alpha_derivs", "pure_a_derivs", "pressure_alpha", "z_alpha", "ln_phi_alpha", "mixture_pressure_alpha",
  "mixture_z_alpha", "mixture_ln_phi_alpha", "ge_params", "ge_ln_phi", "kij_value", "pt_flash_stable",
  "ph_flash", "ps_flash", "phase_envelope", "phase_envelope_with_options", "critical_point", "critical_point_from", "full_phase_envelope"]);
for (const type of ["f64", "f32"])
  for (let id = 0; id < m.functionNames.length; id++)
    if (!alphaFamily.has(m.functionNames[id])) assert.ok(seen.has(`${type}:${id}`), `missing ${type} ${m.functionNames[id]}`);
assert.equal(differences, 0, `${differences} fixture differences`);
for (const f of [m.f64, m.f32]) {
  assert.equal(toBits(f.omegaA(2)), toBits(f.call("omega_a", [2])[0]));
  assert.equal(toBits(f.alpha(2, 0.1, 1)), toBits(f.call("alpha", [2, 0.1, 1])[0]));
  const r = f.zRoots(2, 0.1, 0.02);
  assert.equal(pack([r.count, ...r.z]), pack(f.call("z_roots", [2, 0.1, 0.02])));
}
console.log(`wasm replay: ${count} fixture rows with equal bits`);
