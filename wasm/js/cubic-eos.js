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
];

// Arguments that carry a count in front of their values.
const counted = new Set(["ka", "kb", "kc", "lg"]);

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
    case "ln_phi": case "saturation_z": return list();
    default: return r[0];
  }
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
    /** @type {Record<string, (...args: any[]) => any>} */
    const functions = {call};
    for (const [member, name, parameters] of members)
      functions[member] = (...args) => unpack(name, call(name, pack(parameters.split(" "), args)));
    return Object.freeze(functions);
  };
  return Object.freeze({version, exports: instance.exports, functionNames, f64: precision(false), f32: precision(true)});
}
