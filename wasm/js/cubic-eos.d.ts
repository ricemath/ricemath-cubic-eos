import type { NumberForms } from "./number-forms.js";
export type { Ratio, RatioInput, RatioComponent, RatioValues, RatioAlphaForm, IntegerComponent, IntegerValues, IntegerAlphaForm } from "./number-forms.js";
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
/** A measured number: a nominal value and its standard deviation (independent of the other inputs). */
export interface MeasuredRecord { value: number; stdDev: number }
/** A number (exact, standard deviation 0) or a measured record. */
export type Measured = number | MeasuredRecord;
export interface MeasuredComponent { tc: Measured; pc: Measured; omega: Measured }
/** One output: value, standard deviation and the gradient with respect to the measured inputs in plain order. */
export interface UncertainValue { readonly value: number; readonly stdDev: number; readonly gradient: readonly number[] }
export interface NearLimitWarning { readonly kind: "near_limit"; readonly input: string; readonly message: string }
export interface MeasuredNotes {
  readonly warnings: readonly NearLimitWarning[];
  /** The reason of each output that is null. */
  readonly unavailable: Readonly<Record<string, string>>;
}
export type MeasuredResult = UncertainValue & MeasuredNotes;
export type MeasuredAlphaDerivs = MeasuredNotes & { readonly value: UncertainValue | null; readonly d1: UncertainValue | null; readonly d2: UncertainValue | null };
export type MeasuredLnPhiAlpha = MeasuredNotes & { readonly ln_phi: UncertainValue | null; readonly z: UncertainValue | null };
export type MeasuredRoots = MeasuredNotes & { readonly count: number; readonly z: readonly (UncertainValue | null)[] };
export type MeasuredSaturationZ = MeasuredNotes & { readonly z: readonly (UncertainValue | null)[] };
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
export interface Functions extends NumberForms {
  call(name: string, args: ArrayLike<number>): number[];
  omegaA(family: number): number;
  omegaB(family: number): number;
  mFactor(family: number, omega: number): number;
  mFactor(family: number, omega: Measured): MeasuredResult;
  alpha(family: number, omega: number, tr: number): number;
  alpha(family: number, omega: Measured, tr: Measured): MeasuredResult;
  pureA(family: number, comp: Component, t: number): number;
  pureA(family: number, comp: MeasuredComponent, t: Measured): MeasuredResult;
  pureDaDt(family: number, comp: Component, t: number): number;
  pureDaDt(family: number, comp: MeasuredComponent, t: Measured): MeasuredResult;
  pureB(family: number, comp: Component): number;
  pureB(family: number, comp: MeasuredComponent): MeasuredResult;
  mixtureParams(mix: Mixture, x: Values, t: number): MixParams;
  mixtureD2aDt2(mix: Mixture, x: Values, t: number): number;
  rachfordRice(z: Values, k: Values): number;
  phaseCompositions(z: Values, k: Values, v: number): PhaseCompositions;
  residualEnthalpy(mix: Mixture, x: Values, t: number, p: number, z: number): number;
  residualEntropy(mix: Mixture, x: Values, t: number, p: number, z: number): number;
  residualGibbs(mix: Mixture, x: Values, t: number, p: number, z: number): number;
  zRoots(family: number, a: number, b: number): Roots;
  zRoots(family: number, a: Measured, b: Measured): MeasuredRoots;
  zPhase(family: number, a: number, b: number, phase: number): number;
  zPhase(family: number, a: Measured, b: Measured, phase: number): MeasuredResult;
  pressure(mix: Mixture, x: Values, t: number, v: number): number;
  translatedVolume(x: Values, c: Values, v: number): number;
  lnPhiShift(c: number, t: number, p: number): number;
  lnPhiShift(c: Measured, t: Measured, p: Measured): MeasuredResult;
  wilsonK(comp: Component, t: number, p: number): number;
  wilsonK(comp: MeasuredComponent, t: Measured, p: Measured): MeasuredResult;
  wilsonLnK(comp: Component, t: number, p: number): number;
  wilsonLnK(comp: MeasuredComponent, t: Measured, p: Measured): MeasuredResult;
  wilsonPressure(comp: Component, t: number): number;
  wilsonPressure(comp: MeasuredComponent, t: Measured): MeasuredResult;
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
  saturationPressure(family: number, comp: MeasuredComponent, t: Measured): MeasuredResult;
  saturationZ(family: number, comp: Component, t: number): Values;
  saturationZ(family: number, comp: MeasuredComponent, t: Measured): MeasuredSaturationZ;
  saturationTemperature(family: number, comp: Component, p: number): number;
  saturationTemperature(family: number, comp: MeasuredComponent, p: Measured): MeasuredResult;
  bubblePressure(mix: Mixture, x: Values, t: number): BubblePressure;
  dewPressure(mix: Mixture, y: Values, t: number): DewPressure;
  ptFlash(mix: Mixture, z: Values, t: number, p: number): Flash;
  alphaDerivs(form: Values, tc: number, t: number): AlphaDerivs;
  alphaDerivs(form: Values, tc: Measured, t: Measured): MeasuredAlphaDerivs;
  pureADerivs(family: number, form: Values, comp: Component, t: number): AlphaDerivs;
  pureADerivs(family: number, form: Values, comp: MeasuredComponent, t: Measured): MeasuredAlphaDerivs;
  pressureAlpha(family: number, form: Values, comp: Component, t: number, v: number): number;
  pressureAlpha(family: number, form: Values, comp: MeasuredComponent, t: Measured, v: Measured): MeasuredResult;
  zAlpha(family: number, form: Values, comp: Component, t: number, p: number, phase: number): number;
  zAlpha(family: number, form: Values, comp: MeasuredComponent, t: Measured, p: Measured, phase: number): MeasuredResult;
  lnPhiAlpha(family: number, form: Values, comp: Component, t: number, p: number, phase: number): {readonly ln_phi: number; readonly z: number};
  lnPhiAlpha(family: number, form: Values, comp: MeasuredComponent, t: Measured, p: Measured, phase: number): MeasuredLnPhiAlpha;
  mixturePressureAlpha(mix: Mixture, forms: Values, x: Values, t: number, v: number): number;
  mixtureZAlpha(mix: Mixture, forms: Values, x: Values, t: number, p: number, phase: number): number;
  mixtureLnPhiAlpha(mix: Mixture, forms: Values, x: Values, t: number, p: number, phase: number): {readonly ln_phi: Values; readonly z: number};
  geParams(method: number, family: number, comps: readonly Component[], ka: Values, kb: Values, kc: Values, x: Values, t: number, ge: number, lg: Values): {readonly a: number; readonly b: number};
  geLnPhi(method: number, family: number, comps: readonly Component[], ka: Values, kb: Values, kc: Values, x: Values, t: number, p: number, phase: number, ge: number, lg: Values): Values;
  kijValue(n: number, ka: Values, kb: Values, kc: Values, i: number, j: number, t: number): number;
  ptFlashStable(mix: Mixture, z: Values, t: number, p: number): Flash;
  phFlash(mix: Mixture, z: Values, cp: Values, ref: Values, p: number, target: number, tMin: number, tMax: number): EnergyFlash;
  psFlash(mix: Mixture, z: Values, cp: Values, ref: Values, p: number, target: number, tMin: number, tMax: number): EnergyFlash;
  phaseEnvelope(mix: Mixture, z: Values, t: number, points: number): Envelope;
  phaseEnvelopeWithOptions(mix: Mixture, z: Values, t: number, branch: number, step: number, points: number): Envelope;
  criticalPoint(mix: Mixture, z: Values): CriticalPoint;
  criticalPointFrom(mix: Mixture, z: Values, guessT: number, guessV: number): CriticalPoint;
  fullPhaseEnvelope(mix: Mixture, z: Values, t: number, step: number, points: number): FullEnvelope;
}
export interface EnergyFlash {
  readonly t: number;
  readonly phase: number;
  readonly v: number;
  readonly z_liquid: number;
  readonly z_vapor: number;
  readonly iterations: number;
  readonly x: Values;
  readonly y: Values;
}
export interface CriticalPoint {
  readonly t: number;
  readonly p: number;
  readonly v: number;
}
/** `points` holds t, p, z_liquid, z_vapor for each written point; `incipient` holds n values for each point. */
export interface Envelope {
  readonly written: number;
  readonly max_temperature: number;
  readonly max_pressure: number;
  readonly points: Values;
  readonly incipient: Values;
}
/** `critical` is t, p, v; `max_temperature` and `max_pressure` are t, p, z_liquid, z_vapor. */
export interface FullEnvelope {
  readonly written: number;
  readonly critical_index: number;
  readonly critical: Values;
  readonly max_temperature: Values;
  readonly max_pressure: Values;
  readonly points: Values;
  readonly incipient: Values;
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
