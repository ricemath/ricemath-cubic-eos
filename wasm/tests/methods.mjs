// Given each JavaScript convenience method of wasm/js/cubic-eos.js, when it is called with the
// structured form of every generated fixture row (target/wasm/fixture_results.tsv), then its result
// equals the dispatch result of call() bit for bit, and its error equals the dispatch error.
// Malformed shapes (wrong argument count, wrong slice length, wrong type, unknown name) give the
// documented protocol error.
// Usage: node wasm/tests/methods.mjs <fixture_results.tsv> <module.wasm>
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { load, CubicEosError, STATUS } from "../js/cubic-eos.js";

const m = await load(await readFile(process.argv[3] ?? "target/wasm/ricemath_cubic_eos_wasm.wasm"));
// Test-owned copy of the member table: member, module function name, positional argument names.
const members = [
  ["omegaA", "omega_a", "family"], ["omegaB", "omega_b", "family"], ["mFactor", "m_factor", "family omega"],
  ["alpha", "alpha", "family omega tr"], ["pureA", "pure_a", "family comp t"], ["pureDaDt", "pure_da_dt", "family comp t"],
  ["pureB", "pure_b", "family comp"], ["mixtureParams", "mixture_params", "mix x t"],
  ["mixtureD2aDt2", "mixture_d2a_dt2", "mix x t"], ["rachfordRice", "rachford_rice", "z k"],
  ["phaseCompositions", "phase_compositions", "z k v"], ["residualEnthalpy", "residual_enthalpy", "mix x t p z"],
  ["residualEntropy", "residual_entropy", "mix x t p z"], ["residualGibbs", "residual_gibbs", "mix x t p z"],
  ["zRoots", "z_roots", "family a b"], ["zPhase", "z_phase", "family a b phase"], ["pressure", "pressure", "mix x t v"],
  ["translatedVolume", "translated_volume", "x c v"], ["lnPhiShift", "ln_phi_shift", "c t p"],
  ["wilsonK", "wilson_k", "comp t p"], ["wilsonLnK", "wilson_ln_k", "comp t p"], ["wilsonPressure", "wilson_pressure", "comp t"],
  ["wilsonBubblePressure", "wilson_bubble_pressure", "comps x t"], ["wilsonDewPressure", "wilson_dew_pressure", "comps y t"],
  ["wilsonBubbleTemperature", "wilson_bubble_temperature", "comps x p"],
  ["wilsonDewTemperature", "wilson_dew_temperature", "comps y p"],
  ["wilsonVaporFraction", "wilson_vapor_fraction", "comps z t p"], ["wilsonFlash", "wilson_flash", "comps z t p"],
  ["lnPhi", "ln_phi", "mix x t p z"], ["tangentPlaneDistance", "tangent_plane_distance", "mix z w t p"],
  ["stabilityTest", "stability_test", "mix z t p"], ["saturationPressure", "saturation_pressure", "family comp t"],
  ["saturationZ", "saturation_z", "family comp t"], ["saturationTemperature", "saturation_temperature", "family comp p"],
  ["bubblePressure", "bubble_pressure", "mix x t"], ["dewPressure", "dew_pressure", "mix y t"], ["ptFlash", "pt_flash", "mix z t p"],
  ["alphaDerivs", "alpha_derivs", "form tc t"], ["pureADerivs", "pure_a_derivs", "family form comp t"],
  ["pressureAlpha", "pressure_alpha", "family form comp t v"], ["zAlpha", "z_alpha", "family form comp t p phase"],
  ["lnPhiAlpha", "ln_phi_alpha", "family form comp t p phase"], ["mixturePressureAlpha", "mixture_pressure_alpha", "mix forms x t v"],
  ["mixtureZAlpha", "mixture_z_alpha", "mix forms x t p phase"], ["mixtureLnPhiAlpha", "mixture_ln_phi_alpha", "mix forms x t p phase"],
  ["geParams", "ge_params", "method family comps ka kb kc x t ge lg"],
  ["geLnPhi", "ge_ln_phi", "method family comps ka kb kc x t p phase ge lg"],
  ["kijValue", "kij_value", "n ka kb kc i j t"], ["ptFlashStable", "pt_flash_stable", "mix z t p"],
  ["phFlash", "ph_flash", "mix z cp ref p target t_min t_max"],
  ["psFlash", "ps_flash", "mix z cp ref p target t_min t_max"],
  ["phaseEnvelope", "phase_envelope", "mix z t points"],
  ["phaseEnvelopeWithOptions", "phase_envelope_with_options", "mix z t branch step points"],
  ["criticalPoint", "critical_point", "mix z"],
  ["criticalPointFrom", "critical_point_from", "mix z guess_t guess_v"],
  ["fullPhaseEnvelope", "full_phase_envelope", "mix z t step points"],
];
const byName = new Map(members.map(([member, name, params]) => [name, [member, params.split(" ")]]));
for (const name of m.functionNames) assert.ok(byName.has(name), `no member for ${name}`);
for (const [member] of members) for (const f of [m.f64, m.f32]) assert.equal(typeof f[member], "function", member);

const bytes = new DataView(new ArrayBuffer(8));
const fromBits = s => { bytes.setBigUint64(0, BigInt(`0x${s}`)); return bytes.getFloat64(0); };
const toBits = n => { bytes.setFloat64(0, n); return bytes.getBigUint64(0).toString(16).padStart(16, "0"); };
const unpackArgs = s => s === "-" ? [] : s.split(",").map(fromBits);

// The structured arguments of a flat dispatch argument list, or undefined for a malformed list.
const short = new Error("short");
const structure = (params, flat) => { try { return structureOf(params, flat); } catch (e) { if (e === short) return undefined; throw e; } };
const structureOf = (params, flat) => {
  let i = 0, n = 0;
  const take = k => { if (!(k >= 0 && i + k <= flat.length)) throw short; const out = flat.slice(i, i + k); i += k; return out; };
  const comp = () => { const [tc, pc, omega] = take(3); return {tc, pc, omega}; };
  const comps = () => { n = take(1)[0]; return Array.from({length: n}, comp); };
  const sliced = ["z k", "z k v", "x c v"].includes(params.join(" "));
  if (sliced) n = take(1)[0];
  const args = params.map(p => {
    if (p === "comp") return comp();
    if (p === "comps") return comps();
    if (p === "mix") {
      const family = take(1)[0], cs = comps(), kij = take(take(1)[0]);
      return {family, comps: cs, kij};
    }
    if (["x", "y", "z", "w", "k"].includes(p) || (p === "c" && sliced)) return take(n);
    return take(1)[0];
  });
  return i === flat.length ? args : undefined;
};
const flatten = v => typeof v === "number" ? [v] : Array.isArray(v) ? [...v]
  : Object.values(v).flatMap(flatten);
const outcome = f => {
  try { return {value: f()}; }
  catch (error) {
    if (!(error instanceof CubicEosError)) throw error;
    return {status: error.status, input: error.input, reason: error.reason};
  }
};

let rows = 0, errors = 0, skipped = 0;
const covered = new Set();
for (const line of (await readFile(process.argv[2] ?? "target/wasm/fixture_results.tsv", "utf8")).trimEnd().split("\n")) {
  if (line.startsWith("END ")) continue;
  const [, type, number, label, args] = line.split("\t");
  const name = m.functionNames[Number(number)], [member, params] = byName.get(name), f = m[type];
  const flat = unpackArgs(args), structured = structure(params, flat);
  if (structured === undefined) { skipped++; continue; } // a malformed flat list: covered by replay.mjs
  const want = outcome(() => f.call(name, flat)), got = outcome(() => f[member](...structured));
  if (want.value === undefined) {
    errors++;
    assert.deepEqual(got, want, `${label} ${type} ${member}`);
  } else {
    assert.equal(got.value === undefined, false, `${label} ${type} ${member}: ${JSON.stringify(got)}`);
    const g = flatten(got.value).map(toBits), w = want.value.map(toBits);
    // mixture_params gives a, b and da_dt of the dispatch result; every other member gives all values.
    assert.deepEqual(g, name === "mixture_params" ? w.slice(0, 3) : w, `${label} ${type} ${member}`);
  }
  covered.add(`${type}:${member}`);
  rows++;
}
// Functions of the alpha family are replayed by alpha_functions.mjs from tests/data/alpha.tsv.
const alphaFamily = new Set(["alpha_derivs", "pure_a_derivs", "pressure_alpha", "z_alpha", "ln_phi_alpha", "mixture_pressure_alpha",
  "mixture_z_alpha", "mixture_ln_phi_alpha", "ge_params", "ge_ln_phi", "kij_value", "pt_flash_stable",
  "ph_flash", "ps_flash", "phase_envelope", "phase_envelope_with_options", "critical_point", "critical_point_from", "full_phase_envelope"]);
for (const type of ["f64", "f32"]) for (const [member, name] of members) if (!alphaFamily.has(name)) assert.ok(covered.has(`${type}:${member}`), `no row for ${type} ${member}`);

// Malformed shapes: each gives BAD_CALL (100) or the documented invalid_input code at its argument.
const comp = {tc: 300, pc: 4e6, omega: 0.1};
const badCall = (f, why) => assert.throws(f, e => e instanceof CubicEosError && e.status === STATUS.BAD_CALL && e.code === "bad_call", why);
for (const f of [m.f64, m.f32]) {
  badCall(() => f.alpha(2, 0.1), "too few arguments");
  badCall(() => f.alpha(2, 0.1, 1, 4), "too many arguments");
  badCall(() => f.rachfordRice([0.5, 0.5], [2]), "slice lengths differ");
  badCall(() => f.translatedVolume([0.5, 0.5], [1e-6], 1e-3), "slice lengths differ");
  badCall(() => f.call("no_such_function", [1]), "unknown function");
  badCall(() => f.call("alpha", [2, 0.1]), "short dispatch list");
  badCall(() => f.call("alpha", [2, 0.1, 1, 4]), "long dispatch list");
  badCall(() => f.wilsonK(comp, "warm", 1e6), "a string argument");
  badCall(() => f.wilsonK(comp, "300", 1e6), "a numeric string argument");
  const nan = outcome(() => f.wilsonK(comp, Number.NaN, 1e6));
  assert.deepEqual([nan.status, nan.input], [STATUS.INVALID_INPUT + 256 * 2, "t"], "NaN is invalid input at t");
}
console.log(`wasm methods: ${rows} fixture rows (${errors} error rows; ${skipped} malformed rows left to replay.mjs) equal the dispatch results`);
