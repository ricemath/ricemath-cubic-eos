import { CubicEosError, STATUS } from "../../wasm/js/cubic-eos.js";
import type { Component, Mixture } from "../../wasm/js/cubic-eos.js";
import { call, engine } from "./engine.ts";

function familyCode(family: number): number {
  if (!Number.isInteger(family) || family < 0 || family > 3) {
    throw new CubicEosError(STATUS.INVALID_INPUT, "invalid_input", "family", "integer in [0, 3]");
  }
  return family;
}

/**
 * Return the family's dimensionless critical attraction constant.
 * @customfunction OMEGA_A
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
 * @returns Dimensionless Omega_a.
 */
export function omega_a(family: number): number {
  return call(() => engine().f64.omegaA(familyCode(family)));
}

/**
 * Return the family's dimensionless critical co-volume constant.
 * @customfunction OMEGA_B
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
 * @returns Dimensionless Omega_b.
 */
export function omega_b(family: number): number {
  return call(() => engine().f64.omegaB(familyCode(family)));
}

/**
 * Return the alpha correlation factor, with the PR78 switch above omega = 0.491.
 * @customfunction M_FACTOR
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
 * @param omega Dimensionless acentric factor, finite in [-1, 3].
 * @returns Dimensionless m factor.
 */
export function m_factor(family: number, omega: number): number {
  return call(() => engine().f64.mFactor(familyCode(family), omega));
}

/**
 * Return the attraction temperature multiplier (1 + m (1 - sqrt(tr)))^2.
 * @customfunction ALPHA
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
 * @param omega Dimensionless acentric factor, finite in [-1, 3].
 * @param tr Dimensionless T/Tc, finite > 0; 1 + m (1 - sqrt(tr)) must be > 0.
 * @returns Dimensionless alpha multiplier.
 */
export function alpha(family: number, omega: number, tr: number): number {
  return call(() => engine().f64.alpha(familyCode(family), omega, tr));
}

type Range = number[][];
function invalid(name: string): never {
  throw new CubicEosError(
    STATUS.INVALID_INPUT,
    "invalid_input",
    name,
    "invalid range shape or code",
  );
}
function component(comp: Range): Component {
  const a = comp.flat();
  if (a.length !== 3) invalid("comp");
  return { tc: a[0] ?? NaN, pc: a[1] ?? NaN, omega: a[2] ?? NaN };
}
function mixture(mix: Range): Mixture {
  const family = familyCode(mix[0]?.[0] ?? NaN);
  const n = mix.length,
    width = mix[0]?.length ?? 0;
  if (width !== 4 && width !== 4 + n) invalid("mix");
  for (const row of mix) {
    if (row.length !== width || row[0] !== family) invalid("mix");
  }
  return {
    family,
    comps: mix.map((row): Component => component([row.slice(1, 4)])),
    kij: mix.flatMap((row): number[] => row.slice(4)),
  };
}
/** Return pure attraction parameter.
 * @customfunction PURE_A
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
 * @param comp Row-major tc (K), pc (Pa), omega; finite tc,pc > 0, omega in [-1,3].
 * @param t Temperature in K, finite >0; component alpha root factors must stay >0.
 * @returns Attraction in Pa m^6/mol^2.
 */
export function pure_a(family: number, comp: Range, t: number): number {
  return call(() => engine().f64.pureA(familyCode(family), component(comp), t));
}
/** Return the pure attraction temperature derivative.
 * @customfunction PURE_DA_DT
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
 * @param comp Row-major tc (K), pc (Pa), omega; finite tc,pc > 0, omega in [-1,3].
 * @param t Temperature in K, finite >0; component alpha root factors must stay >0.
 * @returns Derivative in Pa m^6/(mol^2 K).
 */
export function pure_da_dt(family: number, comp: Range, t: number): number {
  return call(() => engine().f64.pureDaDt(familyCode(family), component(comp), t));
}
/** Return pure co-volume.
 * @customfunction PURE_B
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
 * @param comp Row-major tc (K), pc (Pa), omega; finite tc,pc > 0, omega in [-1,3].
 * @returns Co-volume in m^3/mol.
 */
export function pure_b(family: number, comp: Range): number {
  return call(() => engine().f64.pureB(familyCode(family), component(comp)));
}
/** Return mixture attraction properties at fixed composition.
 * @customfunction MIXTURE_PARAMS
 * @param mix Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.
 * @param x Dimensionless amounts, finite >=0, finite positive sum, one per component.
 * @param t Temperature in K, finite >0; component alpha root factors must stay >0.
 * @returns One row: a (Pa m^6/mol^2), b (m^3/mol), da_dt (Pa m^6/(mol^2 K)).
 */
export function mixture_params(mix: Range, x: Range, t: number): Range {
  return call(() => {
    const r = engine().f64.mixtureParams(mixture(mix), x.flat(), t);
    return [[r.a, r.b, r.da_dt]];
  });
}
/** Return the second temperature derivative of mixture attraction at fixed composition.
 * @customfunction MIXTURE_D2A_DT2
 * @param mix Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.
 * @param x Dimensionless amounts, finite >=0, finite positive sum, one per component.
 * @param t Temperature in K, finite >0; component alpha root factors must stay >0.
 * @returns Second derivative in Pa m^6/(mol^2 K^2).
 */
export function mixture_d2a_dt2(mix: Range, x: Range, t: number): number {
  return call(() => engine().f64.mixtureD2aDt2(mixture(mix), x.flat(), t));
}
/** Compute the unconstrained flash fraction or phase compositions.
 * @customfunction RACHFORD_RICE
 * @param z Dimensionless amounts, finite >=0, finite positive sum, one per component.
 * @param k Dimensionless K range, one finite >0 per feed entry; for fraction solving, straddle 1 over positive feed.
 * @returns Dimensionless vapor fraction, possibly outside [0,1].
 */
export function rachford_rice(z: Range, k: Range): number {
  return call(() => engine().f64.rachfordRice(z.flat(), k.flat()));
}
/** Compute the unconstrained flash fraction or phase compositions.
 * @customfunction PHASE_COMPOSITIONS
 * @param z Dimensionless amounts, finite >=0, finite positive sum, one per component.
 * @param k Dimensionless K range, one finite >0 per feed entry; for fraction solving, straddle 1 over positive feed.
 * @param v Dimensionless finite vapor fraction; 1+v(K-1)>0 over positive feed.
 * @returns One row: all liquid x values, then all vapor y values, dimensionless.
 */
export function phase_compositions(z: Range, k: Range, v: number): Range {
  return call(() => {
    const r = engine().f64.phaseCompositions(z.flat(), k.flat(), v);
    return [[...r.x, ...r.y]];
  });
}
/** Return residual enthalpy.
 * @customfunction RESIDUAL_ENTHALPY
 * @param mix Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.
 * @param x Dimensionless amounts, finite >=0, finite positive sum, one per component.
 * @param t Temperature in K, finite >0; component alpha root factors must stay >0.
 * @param p Pressure in Pa, finite >0.
 * @param z Compressibility, dimensionless finite > B and >0.
 * @returns J/mol.
 */
export function residual_enthalpy(mix: Range, x: Range, t: number, p: number, z: number): number {
  return call(() => engine().f64.residualEnthalpy(mixture(mix), x.flat(), t, p, z));
}
/** Return residual entropy.
 * @customfunction RESIDUAL_ENTROPY
 * @param mix Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.
 * @param x Dimensionless amounts, finite >=0, finite positive sum, one per component.
 * @param t Temperature in K, finite >0; component alpha root factors must stay >0.
 * @param p Pressure in Pa, finite >0.
 * @param z Compressibility, dimensionless finite > B and >0.
 * @returns J/(mol K).
 */
export function residual_entropy(mix: Range, x: Range, t: number, p: number, z: number): number {
  return call(() => engine().f64.residualEntropy(mixture(mix), x.flat(), t, p, z));
}
/** Return residual Gibbs energy.
 * @customfunction RESIDUAL_GIBBS
 * @param mix Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.
 * @param x Dimensionless amounts, finite >=0, finite positive sum, one per component.
 * @param t Temperature in K, finite >0; component alpha root factors must stay >0.
 * @param p Pressure in Pa, finite >0.
 * @param z Compressibility, dimensionless finite > B and >0.
 * @returns J/mol.
 */
export function residual_gibbs(mix: Range, x: Range, t: number, p: number, z: number): number {
  return call(() => engine().f64.residualGibbs(mixture(mix), x.flat(), t, p, z));
}
/** Find physical compressibility roots.
 * @customfunction Z_ROOTS
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
 * @param a Reduced attraction A, dimensionless finite >=0.
 * @param b Reduced co-volume B, dimensionless finite >0.
 * @returns One row: count,z0,z1,z2; dimensionless ascending roots >B, unused slots zero.
 */
export function z_roots(family: number, a: number, b: number): Range {
  return call(() => {
    const r = engine().f64.zRoots(familyCode(family), a, b);
    return [[r.count, ...r.z]];
  });
}
/** Find physical compressibility roots.
 * @customfunction Z_PHASE
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
 * @param a Reduced attraction A, dimensionless finite >=0.
 * @param b Reduced co-volume B, dimensionless finite >0.
 * @param phase Dimensionless enum: 0 liquid, 1 vapor, 2 stable (least residual Gibbs).
 * @returns Dimensionless compressibility >B.
 */
export function z_phase(family: number, a: number, b: number, phase: number): number {
  return call(() =>
    engine().f64.zPhase(
      familyCode(family),
      a,
      b,
      Number.isInteger(phase) && phase >= 0 && phase <= 2 ? phase : invalid("phase"),
    ),
  );
}
/** Return EOS pressure from untranslated molar volume.
 * @customfunction PRESSURE
 * @param mix Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.
 * @param x Dimensionless amounts, finite >=0, finite positive sum, one per component.
 * @param t Temperature in K, finite >0; component alpha root factors must stay >0.
 * @param v Untranslated molar volume in m^3/mol, finite >0 and > mixture b.
 * @returns Pressure in Pa.
 */
export function pressure(mix: Range, x: Range, t: number, v: number): number {
  return call(() => engine().f64.pressure(mixture(mix), x.flat(), t, v));
}
/** Apply constant Peneloux volume shifts.
 * @customfunction TRANSLATED_VOLUME
 * @param x Dimensionless amounts, finite >=0, finite positive sum, one per component.
 * @param c Shift range in m^3/mol, finite, one per x entry; either sign.
 * @param v Molar volume in m^3/mol, finite; either sign.
 * @returns Translated molar volume in m^3/mol; either sign.
 */
export function translated_volume(x: Range, c: Range, v: number): number {
  return call(() => engine().f64.translatedVolume(x.flat(), c.flat(), v));
}
/** Return the component log fugacity correction.
 * @customfunction LN_PHI_SHIFT
 * @param c Component shift in m^3/mol, finite; either sign.
 * @param t Temperature in K, finite >0.
 * @param p Pressure in Pa, finite >0.
 * @returns Dimensionless log fugacity correction.
 */
export function ln_phi_shift(c: number, t: number, p: number): number {
  return call(() => engine().f64.lnPhiShift(c, t, p));
}
/** Return the Wilson K estimate.
 * @customfunction WILSON_K
 * @param comp Row-major tc (K), pc (Pa), omega; finite tc,pc > 0, omega in [-1,3].
 * @param t Temperature in K, finite >0.
 * @param p Pressure in Pa, finite >0.
 * @returns Dimensionless K value.
 */
export function wilson_k(comp: Range, t: number, p: number): number {
  return call(() => engine().f64.wilsonK(component(comp), t, p));
}
/** Return the Wilson log K estimate.
 * @customfunction WILSON_LN_K
 * @param comp Row-major tc (K), pc (Pa), omega; finite tc,pc > 0, omega in [-1,3].
 * @param t Temperature in K, finite >0.
 * @param p Pressure in Pa, finite >0.
 * @returns Dimensionless natural logarithm of K.
 */
export function wilson_ln_k(comp: Range, t: number, p: number): number {
  return call(() => engine().f64.wilsonLnK(component(comp), t, p));
}
