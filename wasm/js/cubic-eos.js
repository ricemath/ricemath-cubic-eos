import { numberForms } from "./number-forms.js";
import { exactForms } from "./number-exact.js";
import { inputRatio, roundedRatio, mapReal } from "./number-runtime.js";

/** @typedef {{tc: number, pc: number, omega: number}} Component */
/** @typedef {{family: number, comps: readonly Component[], kij?: readonly number[]}} Mixture */
/** @typedef {number | readonly number[] | Component | readonly Component[] | Mixture} Argument */
/** @typedef {Readonly<Record<string, number | readonly number[]>>} ResultObject */
/** @typedef {number | readonly number[] | ResultObject} ResultValue */

export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NO_CONVERGENCE: 3,
  NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100,
});

export class CubicEosError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input = "", reason = "") {
    super(`${code}${input ? ` (${input})` : ""}${reason ? `: ${reason}` : ""}`);
    this.name = "CubicEosError";
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

// Member, module function name, positional argument names. No function numbers live here.
/** @type {readonly [string, string, string][]} */
const members = [
  ["omegaA", "omega_a", "family"],
  ["omegaB", "omega_b", "family"],
  ["mFactor", "m_factor", "family omega"],
  ["alpha", "alpha", "family omega tr"],
  ["pureA", "pure_a", "family comp t"],
  ["pureDaDt", "pure_da_dt", "family comp t"],
  ["pureB", "pure_b", "family comp"],
  ["mixtureParams", "mixture_params", "mix x t"],
  ["mixtureD2aDt2", "mixture_d2a_dt2", "mix x t"],
  ["rachfordRice", "rachford_rice", "z k"],
  ["phaseCompositions", "phase_compositions", "z k v"],
  ["residualEnthalpy", "residual_enthalpy", "mix x t p z"],
  ["residualEntropy", "residual_entropy", "mix x t p z"],
  ["residualGibbs", "residual_gibbs", "mix x t p z"],
  ["zRoots", "z_roots", "family a b"],
  ["zPhase", "z_phase", "family a b phase"],
  ["pressure", "pressure", "mix x t v"],
  ["translatedVolume", "translated_volume", "x c v"],
  ["lnPhiShift", "ln_phi_shift", "c t p"],
  ["wilsonK", "wilson_k", "comp t p"],
  ["wilsonLnK", "wilson_ln_k", "comp t p"],
  ["wilsonPressure", "wilson_pressure", "comp t"],
  ["wilsonBubblePressure", "wilson_bubble_pressure", "comps x t"],
  ["wilsonDewPressure", "wilson_dew_pressure", "comps y t"],
  ["wilsonBubbleTemperature", "wilson_bubble_temperature", "comps x p"],
  ["wilsonDewTemperature", "wilson_dew_temperature", "comps y p"],
  ["wilsonVaporFraction", "wilson_vapor_fraction", "comps z t p"],
  ["wilsonFlash", "wilson_flash", "comps z t p"],
  ["lnPhi", "ln_phi", "mix x t p z"],
  ["tangentPlaneDistance", "tangent_plane_distance", "mix z w t p"],
  ["stabilityTest", "stability_test", "mix z t p"],
  ["saturationPressure", "saturation_pressure", "family comp t"],
  ["saturationZ", "saturation_z", "family comp t"],
  ["saturationTemperature", "saturation_temperature", "family comp p"],
  ["bubblePressure", "bubble_pressure", "mix x t"],
  ["dewPressure", "dew_pressure", "mix y t"],
  ["ptFlash", "pt_flash", "mix z t p"],
  ["alphaDerivs", "alpha_derivs", "form tc t"],
  ["pureADerivs", "pure_a_derivs", "family form comp t"],
  ["pressureAlpha", "pressure_alpha", "family form comp t v"],
  ["zAlpha", "z_alpha", "family form comp t p phase"],
  ["lnPhiAlpha", "ln_phi_alpha", "family form comp t p phase"],
  ["mixturePressureAlpha", "mixture_pressure_alpha", "mix forms x t v"],
  ["mixtureZAlpha", "mixture_z_alpha", "mix forms x t p phase"],
  ["mixtureLnPhiAlpha", "mixture_ln_phi_alpha", "mix forms x t p phase"],
  ["geParams", "ge_params", "method family comps ka kb kc x t ge lg"],
  ["geLnPhi", "ge_ln_phi", "method family comps ka kb kc x t p phase ge lg"],
  ["kijValue", "kij_value", "n ka kb kc i j t"],
  ["ptFlashStable", "pt_flash_stable", "mix z t p"],
  ["phFlash", "ph_flash", "mix z cp ref p target t_min t_max"],
  ["psFlash", "ps_flash", "mix z cp ref p target t_min t_max"],
  ["phaseEnvelope", "phase_envelope", "mix z t points"],
  ["phaseEnvelopeWithOptions", "phase_envelope_with_options", "mix z t branch step points"],
  ["criticalPoint", "critical_point", "mix z"],
  ["criticalPointFrom", "critical_point_from", "mix z guess_t guess_v"],
  ["fullPhaseEnvelope", "full_phase_envelope", "mix z t step points"],
];

// Arguments that carry a count in front of their values.
const counted = new Set(["ka", "kb", "kc", "lg", "cp"]);

/** @param {Component} c @returns {number[]} */
const component = c => [c.tc, c.pc, c.omega];
/** @param {string[]} names @param {Argument[]} args @returns {number[]} */
const pack = (names, args) => {
  if (args.length !== names.length) throw new CubicEosError(100, "bad_call", "", "wrong argument count");
  /** @type {number[]} */
  const out = [];
  if (names.join(" ") === "z k" || names.join(" ") === "z k v" || names.join(" ") === "x c v") {
    const first = /** @type {readonly number[]} */ (args[0]);
    const second = /** @type {readonly number[]} */ (args[1]);
    if (first.length !== second.length) throw new CubicEosError(100, "bad_call", "", "slice lengths differ");
    out.push(first.length);
  }
  names.forEach((name, i) => {
    const a = args[i];
    if (name === "comp") out.push(...component(/** @type {Component} */ (a)));
    else if (name === "comps" || name === "mix") {
      const mix = /** @type {Mixture} */ (a);
      const cs = name === "mix" ? mix.comps : /** @type {readonly Component[]} */ (a);
      if (name === "mix") out.push(mix.family);
      out.push(cs.length);
      for (const c of cs) for (const v of component(c)) out.push(v);
      if (name === "mix") {
        const kij = mix.kij ?? [];
        out.push(kij.length);
        for (const v of kij) out.push(v);
      }
    } else if (counted.has(name)) {
      const list = /** @type {readonly number[]} */ (a);
      out.push(list.length, ...list);
    } else if (typeof a === "number") out.push(a);
    else for (const v of /** @type {readonly number[]} */ (a)) out.push(v);
  });
  return out;
};

/** @param {string} name @param {number[]} r @returns {ResultValue} */
const unpack = (name, r) => {
  const list = (start = 0, end = r.length) => Object.freeze(r.slice(start, end));
  switch (name) {
    case "mixture_params": return Object.freeze({a: r[0], b: r[1], da_dt: r[2]});
    case "z_roots": return Object.freeze({count: r[0], z: list(1)});
    case "phase_compositions": return Object.freeze({x: list(0, r.length / 2), y: list(r.length / 2)});
    case "wilson_flash": return Object.freeze({v: r[0], x: list(1, (r.length + 1) / 2), y: list((r.length + 1) / 2)});
    case "stability_test": return Object.freeze({tm: r[0], w: list(1)});
    case "bubble_pressure": return Object.freeze({p: r[0], y: list(1)});
    case "dew_pressure": return Object.freeze({p: r[0], x: list(1)});
    case "alpha_derivs": case "pure_a_derivs": return Object.freeze({value: r[0], d1: r[1], d2: r[2]});
    case "ln_phi_alpha": return Object.freeze({ln_phi: r[0], z: r[1]});
    case "ge_params": return Object.freeze({a: r[0], b: r[1]});
    case "mixture_ln_phi_alpha": return Object.freeze({ln_phi: list(0, r.length - 1), z: r[r.length - 1]});
    case "ge_ln_phi": return list();
    case "pt_flash_stable": case "pt_flash": return Object.freeze({phase: r[0], v: r[1], z_liquid: r[2], z_vapor: r[3],
      iterations: r[4], x: list(5, (r.length + 5) / 2), y: list((r.length + 5) / 2)});
    case "ph_flash": case "ps_flash": return Object.freeze({t: r[0], phase: r[1], v: r[2], z_liquid: r[3], z_vapor: r[4],
      iterations: r[5], x: list(6, (r.length + 6) / 2), y: list((r.length + 6) / 2)});
    case "phase_envelope": case "phase_envelope_with_options": {
      const w = r[0], n = w > 0 ? (r.length - 3) / w - 4 : 0;
      return Object.freeze({written: w, max_temperature: r[1], max_pressure: r[2],
        points: list(3, 3 + 4 * w), incipient: list(3 + 4 * w, 3 + (4 + n) * w)});
    }
    case "critical_point": case "critical_point_from": return Object.freeze({t: r[0], p: r[1], v: r[2]});
    case "full_phase_envelope": {
      const w = r[0], n = (r.length - 13) / w - 4;
      return Object.freeze({written: w, critical_index: r[1], critical: list(2, 5), max_temperature: list(5, 9),
        max_pressure: list(9, 13), points: list(13, 13 + 4 * w), incipient: list(13 + 4 * w, 13 + (4 + n) * w)});
    }
    case "ln_phi": case "saturation_z": return list();
    default: return r[0];
  }
};

// ---- Measured inputs: { value, stdDev } records mixed with numbers (see docs/wasm.md) ----
const EXACT = new Set(["family", "form", "phase"]);
const STATUS_NAMES = {7: "bad_std_dev", 8: "bad_correlation", 9: "unavailable"};
/** Output names of the functions with several outputs; the others have one unnamed output. */
const OUTPUTS = {
  alpha_derivs: ["value", "d1", "d2"], pure_a_derivs: ["value", "d1", "d2"], ln_phi_alpha: ["ln_phi", "z"],
};
const UNAVAILABLE_REASON = "a formula jump lies within the uncertainty of an input";

/**
 * True when a scalar slot (or a component field) holds a non-number: only then are records inspected.
 * @param {string[]} names @param {any[]} args
 */
const wantsUncertain = (names, args) => {
  for (let i = 0; i < names.length; i++) {
    const a = args[i];
    if (typeof a === "number" || EXACT.has(names[i])) continue;
    if (names[i] === "comp") {
      if (a && (typeof a.tc !== "number" || typeof a.pc !== "number" || typeof a.omega !== "number")) return true;
    } else if (a !== null && typeof a === "object") return true;
  }
  return false;
};

/** @param {any} a */
const isUncertainObject = a => a.constructor?.name === "Uncertain" || typeof a.stdDev === "function" ||
  typeof a.std_dev === "function" || typeof a.value === "function";

/** @param {string} name @param {any} a @returns {[number, number]} */
const measure = (name, a) => {
  if (typeof a === "number") return [a, 0];
  if (a === null || typeof a !== "object")
    throw new CubicEosError(1, "invalid_input", name, "expected a number or a { value, stdDev } record");
  if (isUncertainObject(a))
    throw new CubicEosError(1, "invalid_input", name,
      "a RiceMath Uncertain object would lose its correlations; pass independent { value, stdDev } records");
  if (typeof a.value !== "number") throw new CubicEosError(1, "invalid_input", name, "value must be a number");
  const sd = a.stdDev;
  if (typeof sd !== "number" || !(sd >= 0) || sd === Infinity)
    throw new CubicEosError(7, "bad_std_dev", "std_dev", "std_dev is negative, infinite or NaN");
  return [a.value, sd];
};

/**
 * Split call arguments into the plain argument list, the standard deviations and the input names.
 * @param {string[]} names @param {any[]} args
 */
const flatten = (names, args) => {
  if (args.length !== names.length) throw new CubicEosError(100, "bad_call", "", "wrong argument count");
  /** @type {number[]} */ const plain = [];
  /** @type {number[]} */ const deviations = [];
  /** @type {string[]} */ const inputs = [];
  /** @param {string} n @param {any} a */
  const one = (n, a) => {
    const [value, sd] = measure(n, a);
    plain.push(value); deviations.push(sd); inputs.push(n);
  };
  names.forEach((name, i) => {
    const a = args[i];
    if (name === "comp") {
      if (a === null || typeof a !== "object") throw new CubicEosError(1, "invalid_input", name, "expected a component");
      if (isUncertainObject(a))
        throw new CubicEosError(1, "invalid_input", name, "a RiceMath Uncertain object would lose its correlations");
      one("tc", a.tc); one("pc", a.pc); one("omega", a.omega);
    } else if (name === "form") plain.push(...a);
    else if (EXACT.has(name)) plain.push(a);
    else one(name, a);
  });
  return {plain, deviations, inputs};
};

/**
 * Build the result of a measured call from the flat list of the module.
 * @param {string} name @param {number[]} r @param {string[]} inputs @param {number[]} plain
 * @param {(n: string, a: number[]) => number[]} call
 */
const measuredResult = (name, r, inputs, plain, call) => {
  const width = 3 + inputs.length, count = r.length / width;
  /** @type {{kind: string, input: string, message: string}[]} */ const warnings = [];
  /** @type {Record<string, string>} */ const unavailable = {};
  const labels = OUTPUTS[/** @type {keyof typeof OUTPUTS} */ (name)];
  const outputs = Array.from({length: count}, (_, k) => {
    const row = r.slice(k * width, (k + 1) * width), note = row[2];
    const label = labels ? labels[k] : String(k);
    if ((note & 255) === 2) { unavailable[label] = UNAVAILABLE_REASON; return null; }
    if ((note & 255) === 1) {
      const input = inputs[(note >> 8) - 1] ?? "";
      if (!warnings.some(w => w.input === input))
        warnings.push({kind: "near_limit", input, message: `near_limit: ${input} is within two standard deviations of a limit or corner`});
    }
    return Object.freeze({value: row[0], stdDev: row[1], gradient: Object.freeze(row.slice(3))});
  });
  for (const w of warnings) console.warn(w.message);
  const extra = {warnings: Object.freeze(warnings), unavailable: Object.freeze(unavailable)};
  if (labels) return Object.freeze({...Object.fromEntries(labels.map((l, k) => [l, outputs[k]])), ...extra});
  if (name === "z_roots") {
    const n = call(name, plain)[0];
    return Object.freeze({count: n, z: Object.freeze(outputs.slice(0, n)), ...extra});
  }
  if (name === "saturation_z") return Object.freeze({z: Object.freeze(outputs), ...extra});
  return Object.freeze({.../** @type {NonNullable<(typeof outputs)[0]>} */ (outputs[0]), ...extra});
};

/** File name of the module packaged next to this file by wasm/build-npm.sh. */
const PACKAGED = "cubic-eos.wasm";

/**
 * Read the packaged module: with node:fs for a file: URL (Node), else with fetch (browser).
 * @returns {Promise<ArrayBuffer | Uint8Array>}
 */
const packaged = async () => {
  const url = new URL(PACKAGED, import.meta.url);
  if (url.protocol === "file:") {
    // Specifiers in variables: the browser and the type check never resolve the Node modules.
    /** @type {string} */ const fsName = "node:fs/promises";
    /** @type {string} */ const urlName = "node:url";
    const [{ readFile }, { fileURLToPath }] = await Promise.all([import(fsName), import(urlName)]);
    return /** @type {Uint8Array} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new CubicEosError(100, "bad_call", "", `cannot fetch ${url.href}`);
  return response.arrayBuffer();
};

/**
 * Instantiate caller-supplied bytes or a compiled module without imports or network access.
 * With no argument, load the module packaged next to this file (cubic-eos.wasm).
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 */
export async function load(source) {
  if (source === undefined) source = await packaged();
  const bytes = ArrayBuffer.isView(source) ? new Uint8Array(source.buffer, source.byteOffset, source.byteLength) : source;
  const module = bytes instanceof WebAssembly.Module ? bytes : await WebAssembly.compile(bytes);
  const instance = await WebAssembly.instantiate(module);
  /** @type {WebAssembly.Exports & {memory: WebAssembly.Memory} & Record<string, any>} */
  const e = /** @type {any} */ (instance.exports);
  /** @param {number} ptr @param {number} [limit] */
  const string = (ptr, limit = Infinity) => {
    const bytes = new Uint8Array(e.memory.buffer);
    let end = ptr;
    while (end < bytes.length && end - ptr < limit && bytes[end] !== 0) end++;
    return new TextDecoder().decode(bytes.subarray(ptr, end));
  };
  const functionNames = Object.freeze(Array.from({length: e.rm_cubiceos_wasm_function_count()},
    (_, i) => string(e.rm_cubiceos_wasm_function_name(i))));
  const measuredNames = new Set(Array.from({length: e.rm_cubiceos_wasm_u_count()},
    (_, i) => string(e.rm_cubiceos_wasm_u_name(i))));
  const measuredIds = Array.from(measuredNames);
  const version = string(e.rm_cubiceos_wasm_version());
  /** @param {boolean} single */
  const precision = single => {
    /** @param {string} name @param {ArrayLike<number>} args @returns {number[]} */
    const call = (name, args) => {
      const id = functionNames.indexOf(name);
      if (id < 0) throw new CubicEosError(100, "bad_call", "", `unknown function: ${name}`);
      if (!Number.isInteger(args.length) || args.length < 0 || args.length > 16777216)
        throw new CubicEosError(100, "bad_call", "", "invalid argument count");
      const ptr = e.rm_cubiceos_wasm_args(args.length);
      if (ptr === 0) throw new CubicEosError(100, "bad_call");
      new Float64Array(e.memory.buffer, ptr, args.length).set(args);
      const status = single ? e.rm_cubiceos_wasm_call_f32(id) : e.rm_cubiceos_wasm_call(id);
      if (status !== 0) {
        const detail = e.rm_cubiceos_wasm_error_ptr();
        const input = string(detail + 48, 32), reason = string(detail + 80, 128);
        const code = string(e.rm_cubiceos_wasm_status_name(status));
        throw new CubicEosError(status, code, input, reason);
      }
      const result = e.rm_cubiceos_wasm_result_ptr(), length = e.rm_cubiceos_wasm_result_len();
      return Array.from(new Float64Array(e.memory.buffer, result, length));
    };
    /** @param {string} name @param {number[]} args @returns {number[]} */
    const callMeasured = (name, args) => {
      const id = measuredIds.indexOf(name);
      const ptr = e.rm_cubiceos_wasm_args(args.length);
      if (ptr === 0) throw new CubicEosError(100, "bad_call");
      new Float64Array(e.memory.buffer, ptr, args.length).set(args);
      const status = single ? e.rm_cubiceos_wasm_call_u_f32(id) : e.rm_cubiceos_wasm_call_u(id);
      if (status !== 0) {
        const detail = e.rm_cubiceos_wasm_error_ptr();
        const input = string(detail + 48, 32), reason = string(detail + 80, 128);
        const named = /** @type {Record<number, string>} */ (STATUS_NAMES)[status & 255];
        throw new CubicEosError(status, named ?? string(e.rm_cubiceos_wasm_status_name(status)), input, reason);
      }
      const result = e.rm_cubiceos_wasm_result_ptr(), length = e.rm_cubiceos_wasm_result_len();
      return Array.from(new Float64Array(e.memory.buffer, result, length));
    };
    /** @type {Record<string, (...args: any[]) => any>} */
    const functions = {call};
    for (const [member, name, parameters] of members) {
      const names = parameters.split(" ");
      /** @param {any[]} args */
      const plainCall = (...args) => unpack(name, call(name, pack(names, args)));
      functions[member] = !measuredNames.has(name) ? plainCall : (...args) => {
        if (!wantsUncertain(names, args)) return plainCall(...args);
        const {plain, deviations, inputs} = flatten(names, args);
        return measuredResult(name, callMeasured(name, [...plain, ...deviations]), inputs, plain, call);
      };
    }
    for (const [member, name, params, singleForm, ratioForm, integerForm] of numberForms) {
      const names = params.split(" ");
      /** @param {any[]} args @param {(v: any) => any} convert */
      const converted = (args, convert) => {
        if (args.length !== names.length) throw new TypeError("wrong argument count");
        return args.map((a, i) => {
          if (["family", "phase", "method", "n", "i", "j", "points", "branch"].includes(names[i])) return a;
          if (names[i] === "form") return [a[0], ...a.slice(1).map(convert)];
          return mapReal(a, convert);
        });
      };
      if (singleForm !== "-") functions[member + "F32"] = (...args) => {
        const flat = pack(names, converted(args, Math.fround));
        // Always use the native f32 kernel, including aliases in the f64 namespace.
        const id = functionNames.indexOf(name), ptr = e.rm_cubiceos_wasm_args(flat.length);
        if (!ptr) throw new CubicEosError(100, "bad_call");
        new Float64Array(e.memory.buffer, ptr, flat.length).set(flat);
        const status = e.rm_cubiceos_wasm_call_f32(id);
        if (status !== 0) throw new CubicEosError(status, string(e.rm_cubiceos_wasm_status_name(status)),
          string(e.rm_cubiceos_wasm_error_ptr() + 48, 32), string(e.rm_cubiceos_wasm_error_ptr() + 80, 128));
        return unpack(name, Array.from(new Float64Array(e.memory.buffer,
          e.rm_cubiceos_wasm_result_ptr(), e.rm_cubiceos_wasm_result_len())));
      };
      if (ratioForm !== "-") {
        functions[member + "Ratio"] = (...args) => {
          if (ratioForm === "exact") {
            const exact = converted(args, inputRatio);
            for (let i = 0; i < names.length; i++) {
              if (["t", "p"].includes(names[i]) && exact[i].num <= 0n)
                throw new CubicEosError(1, "invalid_input", names[i], "must be positive");
            }
            return exactForms[name](...exact);
          }
          return unpack(name, call(name, pack(names, converted(args, roundedRatio))));
        };
        if (integerForm !== "-") functions[member + "I64"] = (...args) => {
          converted(args, v => {
            if (typeof v !== "bigint") throw new TypeError("expected a signed 64-bit bigint");
            return inputRatio(v);
          });
          return functions[member + "Ratio"](...args);
        };
      }
    }
    return Object.freeze(functions);
  };
  return Object.freeze({version, exports: instance.exports, functionNames, f64: precision(false), f32: precision(true)});
}
