// Given each raw export of the wasm module, when this script calls it directly (without the
// JavaScript wrapper), then its result agrees with the public protocol: every generated fixture row
// (target/wasm/fixture_results.tsv) gives the same status, result bits and input field through
// rm_cubiceos_wasm_call / rm_cubiceos_wasm_call_f32, and each status maps to a CubicEosError with
// the status, the code of rm_cubiceos_wasm_status_name, the input and a reason.
// Usage: node wasm/tests/raw.mjs <fixture_results.tsv> <module.wasm>
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { load, CubicEosError, STATUS } from "../js/cubic-eos.js";

const m = await load(await readFile(process.argv[3] ?? "target/wasm/ricemath_cubic_eos_wasm.wasm"));
const e = /** @type {any} */ (m.exports);
const raw = [
  "rm_cubiceos_wasm_args", "rm_cubiceos_wasm_call", "rm_cubiceos_wasm_call_f32", "rm_cubiceos_wasm_result_ptr",
  "rm_cubiceos_wasm_result_len", "rm_cubiceos_wasm_error_ptr", "rm_cubiceos_wasm_function_count",
  "rm_cubiceos_wasm_function_name", "rm_cubiceos_wasm_status_name", "rm_cubiceos_wasm_version",
];
for (const name of raw) assert.equal(typeof e[name], "function", `raw export ${name}`);
assert.ok(e.memory instanceof WebAssembly.Memory, "memory export");

const string = (ptr, limit = Infinity) => {
  const b = new Uint8Array(e.memory.buffer);
  let end = ptr;
  while (end < b.length && end - ptr < limit && b[end] !== 0) end++;
  return new TextDecoder().decode(b.subarray(ptr, end));
};

// Version, function names and status names.
assert.match(string(e.rm_cubiceos_wasm_version()), /^\d+\.\d+\.\d+/);
assert.equal(string(e.rm_cubiceos_wasm_version()), m.version);
const count = e.rm_cubiceos_wasm_function_count();
assert.equal(count, m.functionNames.length);
for (let i = 0; i < count; i++) assert.equal(string(e.rm_cubiceos_wasm_function_name(i)), m.functionNames[i]);
assert.equal(e.rm_cubiceos_wasm_function_name(count), 0, "a name past the last function is 0");
assert.equal(e.rm_cubiceos_wasm_function_name(0xffffffff), 0, "u32::MAX has no name");
const names = {0: "ok", 100: "bad_call", 1: "invalid_input", 2: "no_value", 3: "no_convergence",
  4: "null_pointer", 5: "panic", 6: "unknown_error", 7: "unknown_error"};
for (const [status, name] of Object.entries(names)) assert.equal(string(e.rm_cubiceos_wasm_status_name(Number(status))), name);
for (const low of [1, 2, 3, 4, 5]) for (const index of [1, 2, 9])
  assert.equal(string(e.rm_cubiceos_wasm_status_name(low + 256 * index)), names[low], `status ${low} at input ${index}`);
for (const [key, code] of Object.entries(STATUS)) if (code !== 0) assert.notEqual(string(e.rm_cubiceos_wasm_status_name(code)), "", key);

// The argument list limit.
assert.equal(e.rm_cubiceos_wasm_args(16777217), 0, "above the limit gives 0");

// Raw call of a flat argument list: status, result values, detail code, input and reason.
const rawCall = (single, id, args) => {
  const ptr = e.rm_cubiceos_wasm_args(args.length);
  assert.notEqual(ptr, 0);
  new Float64Array(e.memory.buffer, ptr, args.length).set(args);
  const status = single ? e.rm_cubiceos_wasm_call_f32(id) : e.rm_cubiceos_wasm_call(id);
  const detail = e.rm_cubiceos_wasm_error_ptr();
  const code = new DataView(e.memory.buffer).getInt32(detail, true);
  const values = Array.from(new Float64Array(e.memory.buffer, e.rm_cubiceos_wasm_result_ptr(), e.rm_cubiceos_wasm_result_len()));
  return {status, code, values, input: string(detail + 48, 32), reason: string(detail + 80, 128)};
};

const bytes = new DataView(new ArrayBuffer(8));
const fromBits = s => { bytes.setBigUint64(0, BigInt(`0x${s}`)); return bytes.getFloat64(0); };
const toBits = n => { bytes.setFloat64(0, n); return bytes.getBigUint64(0).toString(16).padStart(16, "0"); };
const unpack = s => s === "-" ? [] : s.split(",").map(fromBits);
const pack = a => a.length ? a.map(toBits).join(",") : "-";

let rows = 0, errors = 0;
const statuses = new Set();
for (const line of (await readFile(process.argv[2] ?? "target/wasm/fixture_results.tsv", "utf8")).trimEnd().split("\n")) {
  if (line.startsWith("END ")) continue;
  const [, type, number, label, args, want, status, field] = line.split("\t");
  const id = Number(number), single = type === "f32", what = `${label} ${type} ${m.functionNames[id]}`;
  const r = rawCall(single, id, unpack(args));
  assert.equal(r.status, Number(status), what);
  assert.equal(pack(r.values), want, what);
  if (r.status === 0) { assert.equal(r.code, 0, what); rows++; continue; }
  assert.deepEqual(r.values, [], `${what}: no result on an error`);
  assert.equal(r.code, r.status, `${what}: detail code`);
  assert.equal(r.input || "-", field, what);
  statuses.add(r.status === 100 ? 100 : r.status & 255);
  // The same call through the protocol wrapper gives a CubicEosError with the same fields.
  let thrown;
  try { m[type].call(m.functionNames[id], unpack(args)); } catch (error) { thrown = error; }
  assert.ok(thrown instanceof CubicEosError, what);
  assert.equal(thrown.status, r.status, what);
  assert.equal(thrown.code, string(e.rm_cubiceos_wasm_status_name(r.status)), what);
  assert.notEqual(thrown.code, "unknown_error", what);
  assert.equal(thrown.input, r.input, what);
  assert.equal(thrown.reason, r.reason, what);
  if (r.status !== 100) assert.notEqual(thrown.reason, "", `${what}: a core error has a reason`);
  errors++; rows++;
}
for (const s of [STATUS.INVALID_INPUT, STATUS.NO_VALUE]) assert.ok(statuses.has(s), `no fixture row with status ${s}`);

// BAD_CALL through the raw exports: an unknown function number and a wrong count.
for (const single of [false, true]) {
  for (const [id, args] of [[count, [1]], [0xffffffff, []], [m.functionNames.indexOf("alpha"), [2, 0.1]]]) {
    const r = rawCall(single, id, args);
    assert.deepEqual([r.status, r.code, r.values, r.input], [STATUS.BAD_CALL, STATUS.BAD_CALL, [], ""], `bad call ${id}`);
    assert.equal(string(e.rm_cubiceos_wasm_status_name(r.status)), "bad_call");
  }
  // A success after an error clears the detail.
  const ok = rawCall(single, m.functionNames.indexOf("omega_a"), [2]);
  assert.deepEqual([ok.status, ok.code, ok.input, ok.values.length], [0, 0, "", 1]);
}
const bad = new CubicEosError(STATUS.NO_VALUE, "no_value", "t", "saturation requires t < tc");
assert.equal(bad.message, "no_value (t): saturation requires t < tc");
console.log(`wasm raw: ${rows} fixture rows (${errors} errors; statuses ${[...statuses].sort((a, b) => a - b).join(",")}) agree through the raw exports`);
