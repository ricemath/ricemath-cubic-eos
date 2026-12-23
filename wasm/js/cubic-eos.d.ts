export const STATUS: Readonly<{ OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NO_CONVERGENCE: 3;
  NULL_POINTER: 4; PANIC: 5; UNKNOWN_ERROR: 6; BAD_CALL: 100 }>;
export class CubicEosError extends Error {
  constructor(status: number, code: string, input?: string, reason?: string);
  status: number;
  code: string;
  input: string;
  reason: string;
}
export interface Component { tc: number; pc: number; omega: number }
export interface Mixture { family: number; comps: readonly Component[]; kij?: readonly number[] }
export type Values = readonly number[];
export type MixParams = Readonly<{ a: number; b: number; da_dt: number }>;
export type Roots = Readonly<{ count: number; z: Values }>;
export type PhaseCompositions = Readonly<{ x: Values; y: Values }>;
export type WilsonFlash = Readonly<{ v: number; x: Values; y: Values }>;
export type Stability = Readonly<{ tm: number; w: Values }>;
export type BubblePressure = Readonly<{ p: number; y: Values }>;
export type DewPressure = Readonly<{ p: number; x: Values }>;
export type Flash = Readonly<{ phase: number; v: number; z_liquid: number; z_vapor: number;
  iterations: number; x: Values; y: Values }>;
export interface Functions {
  call(name: string, args: ArrayLike<number>): number[];
  omegaA(family: number): number;
  omegaB(family: number): number;
  mFactor(family: number, omega: number): number;
  alpha(family: number, omega: number, tr: number): number;
  pureA(family: number, comp: Component, t: number): number;
  pureDaDt(family: number, comp: Component, t: number): number;
  pureB(family: number, comp: Component): number;
  mixtureParams(mix: Mixture, x: Values, t: number): MixParams;
  mixtureD2aDt2(mix: Mixture, x: Values, t: number): number;
  rachfordRice(z: Values, k: Values): number;
  phaseCompositions(z: Values, k: Values, v: number): PhaseCompositions;
  residualEnthalpy(mix: Mixture, x: Values, t: number, p: number, z: number): number;
  residualEntropy(mix: Mixture, x: Values, t: number, p: number, z: number): number;
  residualGibbs(mix: Mixture, x: Values, t: number, p: number, z: number): number;
  zRoots(family: number, a: number, b: number): Roots;
  zPhase(family: number, a: number, b: number, phase: number): number;
  pressure(mix: Mixture, x: Values, t: number, v: number): number;
  translatedVolume(x: Values, c: Values, v: number): number;
  lnPhiShift(c: number, t: number, p: number): number;
  wilsonK(comp: Component, t: number, p: number): number;
  wilsonLnK(comp: Component, t: number, p: number): number;
  wilsonPressure(comp: Component, t: number): number;
  wilsonBubblePressure(comps: readonly Component[], x: Values, t: number): number;
  wilsonDewPressure(comps: readonly Component[], y: Values, t: number): number;
  wilsonBubbleTemperature(comps: readonly Component[], x: Values, p: number): number;
  wilsonDewTemperature(comps: readonly Component[], y: Values, p: number): number;
  wilsonVaporFraction(comps: readonly Component[], z: Values, t: number, p: number): number;
  wilsonFlash(comps: readonly Component[], z: Values, t: number, p: number): WilsonFlash;
  lnPhi(mix: Mixture, x: Values, t: number, p: number, z: number): Values;
  tangentPlaneDistance(mix: Mixture, z: Values, w: Values, t: number, p: number): number;
  stabilityTest(mix: Mixture, z: Values, t: number, p: number): Stability;
  saturationPressure(family: number, comp: Component, t: number): number;
  saturationZ(family: number, comp: Component, t: number): Values;
  saturationTemperature(family: number, comp: Component, p: number): number;
  bubblePressure(mix: Mixture, x: Values, t: number): BubblePressure;
  dewPressure(mix: Mixture, y: Values, t: number): DewPressure;
  ptFlash(mix: Mixture, z: Values, t: number, p: number): Flash;
  alphaDerivs(form: Values, tc: number, t: number): AlphaDerivs;
  pureADerivs(family: number, form: Values, comp: Component, t: number): AlphaDerivs;
  pressureAlpha(family: number, form: Values, comp: Component, t: number, v: number): number;
  zAlpha(family: number, form: Values, comp: Component, t: number, p: number, phase: number): number;
  lnPhiAlpha(family: number, form: Values, comp: Component, t: number, p: number, phase: number): {readonly ln_phi: number; readonly z: number};
  mixturePressureAlpha(mix: Mixture, forms: Values, x: Values, t: number, v: number): number;
  mixtureZAlpha(mix: Mixture, forms: Values, x: Values, t: number, p: number, phase: number): number;
  mixtureLnPhiAlpha(mix: Mixture, forms: Values, x: Values, t: number, p: number, phase: number): {readonly ln_phi: Values; readonly z: number};
  geParams(method: number, family: number, comps: readonly Component[], ka: Values, kb: Values, kc: Values, x: Values, t: number, ge: number, lg: Values): {readonly a: number; readonly b: number};
  geLnPhi(method: number, family: number, comps: readonly Component[], ka: Values, kb: Values, kc: Values, x: Values, t: number, p: number, phase: number, ge: number, lg: Values): Values;
  kijValue(n: number, ka: Values, kb: Values, kc: Values, i: number, j: number, t: number): number;
  ptFlashStable(mix: Mixture, z: Values, t: number, p: number): Flash;
}
export interface AlphaDerivs {
  readonly value: number;
  readonly d1: number;
  readonly d2: number;
}
export interface CubicEos {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Readonly<Functions>;
  readonly f32: Readonly<Functions>;
}
/** With no argument, loads cubic-eos.wasm packaged next to cubic-eos.js. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<CubicEos>;
