import { CubicEosError, STATUS } from "../../wasm/js/cubic-eos.js";
import type { Component, Mixture } from "../../wasm/js/cubic-eos.js";
import { call, engine } from "./engine.ts";

export function familyCode(family: number): number {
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

export type Range = number[][];
export function invalid(name: string): never {
  throw new CubicEosError(
    STATUS.INVALID_INPUT,
    "invalid_input",
    name,
    "invalid range shape or code",
  );
}
export function component(comp: Range): Component {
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

function components(comps: Range): Component[] {
  return comps.map((row): Component => component([row]));
}
/** Return the Wilson vapor-pressure estimate.
 * @customfunction WILSON_PRESSURE
 * @param comp Row-major tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].
 * @param t Temperature in K, finite >0.
 * @returns Pressure in Pa.
 */
export function wilson_pressure(comp: Range, t: number): number {
  return call(() => engine().f64.wilsonPressure(component(comp), t));
}

/** Estimate bubble pressure with Wilson K values.
 * @customfunction WILSON_BUBBLE_PRESSURE
 * @param comps One row per component: tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].
 * @param x Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.
 * @param t Temperature in K, finite >0.
 * @returns Pressure in Pa.
 */
export function wilson_bubble_pressure(comps: Range, x: Range, t: number): number {
  return call(() => engine().f64.wilsonBubblePressure(components(comps), x.flat(), t));
}

/** Estimate dew pressure with Wilson K values.
 * @customfunction WILSON_DEW_PRESSURE
 * @param comps One row per component: tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].
 * @param y Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.
 * @param t Temperature in K, finite >0.
 * @returns Pressure in Pa.
 */
export function wilson_dew_pressure(comps: Range, y: Range, t: number): number {
  return call(() => engine().f64.wilsonDewPressure(components(comps), y.flat(), t));
}

/** Estimate bubble temperature with Wilson K values.
 * @customfunction WILSON_BUBBLE_TEMPERATURE
 * @param comps One row per component: tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].
 * @param x Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.
 * @param p Pressure in Pa, finite >0.
 * @returns Temperature in K.
 */
export function wilson_bubble_temperature(comps: Range, x: Range, p: number): number {
  return call(() => engine().f64.wilsonBubbleTemperature(components(comps), x.flat(), p));
}

/** Estimate dew temperature with Wilson K values.
 * @customfunction WILSON_DEW_TEMPERATURE
 * @param comps One row per component: tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].
 * @param y Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.
 * @param p Pressure in Pa, finite >0.
 * @returns Temperature in K.
 */
export function wilson_dew_temperature(comps: Range, y: Range, p: number): number {
  return call(() => engine().f64.wilsonDewTemperature(components(comps), y.flat(), p));
}

/** Solve the unconstrained vapor fraction with Wilson K values.
 * @customfunction WILSON_VAPOR_FRACTION
 * @param comps One row per component: tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].
 * @param z Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.
 * @param t Temperature in K, finite >0.
 * @param p Pressure in Pa, finite >0.
 * @returns Dimensionless vapor fraction, possibly outside [0,1]; active K must straddle 1.
 */
export function wilson_vapor_fraction(comps: Range, z: Range, t: number, p: number): number {
  return call(() => engine().f64.wilsonVaporFraction(components(comps), z.flat(), t, p));
}

/** Compute Wilson vapor fraction and phase compositions.
 * @customfunction WILSON_FLASH
 * @param comps One row per component: tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].
 * @param z Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.
 * @param t Temperature in K, finite >0.
 * @param p Pressure in Pa, finite >0.
 * @returns One row: v, all x, all y; dimensionless, active K must straddle 1.
 */
export function wilson_flash(comps: Range, z: Range, t: number, p: number): Range {
  return call(() => {
    const r = engine().f64.wilsonFlash(components(comps), z.flat(), t, p);
    return [[r.v, ...r.x, ...r.y]];
  });
}

/** Return component natural log fugacity coefficients.
 * @customfunction LN_PHI
 * @param mix Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.
 * @param x Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.
 * @param t Temperature in K, finite >0; EOS alpha root factors must stay >0.
 * @param p Pressure in Pa, finite >0.
 * @param z Dimensionless compressibility, finite >0 and > reduced co-volume B.
 * @returns Column of dimensionless ln phi values.
 */
export function ln_phi(mix: Range, x: Range, t: number, p: number, z: number): Range {
  return call(() =>
    engine()
      .f64.lnPhi(mixture(mix), x.flat(), t, p, z)
      .map((v): number[] => [v]),
  );
}

/** Evaluate a trial composition against the stable feed.
 * @customfunction TANGENT_PLANE_DISTANCE
 * @param mix Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.
 * @param z Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.
 * @param w Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.
 * @param t Temperature in K, finite >0; EOS alpha root factors must stay >0.
 * @param p Pressure in Pa, finite >0.
 * @returns Dimensionless tangent-plane distance.
 */
export function tangent_plane_distance(
  mix: Range,
  z: Range,
  w: Range,
  t: number,
  p: number,
): number {
  return call(() => engine().f64.tangentPlaneDistance(mixture(mix), z.flat(), w.flat(), t, p));
}

/** Search Wilson trials for a negative tangent-plane distance.
 * @customfunction STABILITY_TEST
 * @param mix Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.
 * @param z Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.
 * @param t Temperature in K, finite >0; EOS alpha root factors must stay >0.
 * @param p Pressure in Pa, finite >0.
 * @returns One row: dimensionless tm, then normalized trial w values; negative tm indicates instability.
 */
export function stability_test(mix: Range, z: Range, t: number, p: number): Range {
  return call(() => {
    const r = engine().f64.stabilityTest(mixture(mix), z.flat(), t, p);
    return [[r.tm, ...r.w]];
  });
}

/** Solve pure-component saturation pressure from equal fugacities.
 * @customfunction SATURATION_PRESSURE
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
 * @param comp Row-major tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].
 * @param t Temperature in K, finite >0 and <tc.
 * @returns Saturation pressure in Pa.
 */
export function saturation_pressure(family: number, comp: Range, t: number): number {
  return call(() => engine().f64.saturationPressure(familyCode(family), component(comp), t));
}

/** Return liquid and vapor saturation compressibilities.
 * @customfunction SATURATION_Z
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
 * @param comp Row-major tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].
 * @param t Temperature in K, finite >0 and <tc.
 * @returns Column of dimensionless roots: liquid, then vapor.
 */
export function saturation_z(family: number, comp: Range, t: number): Range {
  return call(() =>
    engine()
      .f64.saturationZ(familyCode(family), component(comp), t)
      .map((v): number[] => [v]),
  );
}

/** Solve pure-component saturation temperature.
 * @customfunction SATURATION_TEMPERATURE
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
 * @param comp Row-major tc (K), pc (Pa), omega; finite tc,pc >0, omega finite in [-1,3].
 * @param p Pressure in Pa, finite >0 and <pc.
 * @returns Saturation temperature in K.
 */
export function saturation_temperature(family: number, comp: Range, p: number): number {
  return call(() => engine().f64.saturationTemperature(familyCode(family), component(comp), p));
}

/** Solve bubble pressure and incipient vapor composition.
 * @customfunction BUBBLE_PRESSURE
 * @param mix Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.
 * @param x Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.
 * @param t Temperature in K, finite >0; EOS alpha root factors must stay >0.
 * @returns One row: p (Pa), then normalized dimensionless vapor y values.
 */
export function bubble_pressure(mix: Range, x: Range, t: number): Range {
  return call(() => {
    const r = engine().f64.bubblePressure(mixture(mix), x.flat(), t);
    return [[r.p, ...r.y]];
  });
}

/** Solve dew pressure and incipient liquid composition.
 * @customfunction DEW_PRESSURE
 * @param mix Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.
 * @param y Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.
 * @param t Temperature in K, finite >0; EOS alpha root factors must stay >0.
 * @returns One row: p (Pa), then normalized dimensionless liquid x values.
 */
export function dew_pressure(mix: Range, y: Range, t: number): Range {
  return call(() => {
    const r = engine().f64.dewPressure(mixture(mix), y.flat(), t);
    return [[r.p, ...r.x]];
  });
}

/** Solve phase equilibrium at fixed temperature and pressure.
 * @customfunction PT_FLASH
 * @param mix Rows: family,tc,pc,omega, optional kij row; family 0 vdW/1 SRK/2 PR/3 PR78; tc(K),pc(Pa) finite >0, omega finite [-1,3]; kij finite <1, symmetric, diagonal 0.
 * @param z Dimensionless amounts, finite >=0, finite positive sum, one per component; normalized.
 * @param t Temperature in K, finite >0; EOS alpha root factors must stay >0.
 * @param p Pressure in Pa, finite >0.
 * @returns One row: phase (0 liquid,1 vapor,2 two-phase,3 single), v (NaN for single), z_liquid, z_vapor, iterations, all x, all y; dimensionless.
 */
export function pt_flash(mix: Range, z: Range, t: number, p: number): Range {
  return call(() => {
    const r = engine().f64.ptFlash(mixture(mix), z.flat(), t, p);
    return [[r.phase, r.v, r.z_liquid, r.z_vapor, r.iterations, ...r.x, ...r.y]];
  });
}

export function form(f: Range): number[] {
  const a = f.flat();
  if (a.length !== 4) invalid("form");
  return a;
}
function forms(f: Range, n: number): number[] {
  const a = f.flat();
  if (a.length !== 4 * n) invalid("forms");
  return a;
}
function kijModel(ka: Range, kb: Range, kc: Range): { ka: number[]; kb: number[]; kc: number[] } {
  return { ka: ka.flat(), kb: kb.flat(), kc: kc.flat() };
}

/** Return the alpha function and its first two temperature derivatives.
 * @customfunction ALPHA_DERIVS
 * @param form_ Row: code (0 RK1949, 1 Twu, 2 Mathias-Copeman), then three parameters; dimensionless.
 * @param tc Critical temperature in K, finite >0.
 * @param t Temperature in K, finite >0.
 * @returns One row: value (dimensionless), d1 (1/K), d2 (1/K^2).
 */
export function alpha_derivs(form_: Range, tc: number, t: number): Range {
  return call(() => {
    const r = engine().f64.alphaDerivs(form(form_), tc, t);
    return [[r.value, r.d1, r.d2]];
  });
}

/** Return a pure-component attraction parameter a(T) and its first two derivatives.
 * @customfunction PURE_A_DERIVS
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
 * @param form_ Row: alpha form code, then three parameters.
 * @param comp Row-major tc (K), pc (Pa), omega.
 * @param t Temperature in K, finite >0.
 * @returns One row: a (Pa m^6/mol^2), da/dT, d2a/dT2.
 */
export function pure_a_derivs(family: number, form_: Range, comp: Range, t: number): Range {
  return call(() => {
    const r = engine().f64.pureADerivs(familyCode(family), form(form_), component(comp), t);
    return [[r.value, r.d1, r.d2]];
  });
}

/** Return the pressure of a pure component with a chosen alpha form.
 * @customfunction PRESSURE_ALPHA
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
 * @param form_ Row: alpha form code, then three parameters.
 * @param comp Row-major tc (K), pc (Pa), omega.
 * @param t Temperature in K, finite >0.
 * @param v Molar volume in m^3/mol, finite >0.
 * @returns Pressure in Pa.
 */
export function pressure_alpha(
  family: number,
  form_: Range,
  comp: Range,
  t: number,
  v: number,
): number {
  return call(() =>
    engine().f64.pressureAlpha(familyCode(family), form(form_), component(comp), t, v),
  );
}

/** Return the compressibility factor of a pure component with a chosen alpha form.
 * @customfunction Z_ALPHA
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
 * @param form_ Row: alpha form code, then three parameters.
 * @param comp Row-major tc (K), pc (Pa), omega.
 * @param t Temperature in K, finite >0.
 * @param p Pressure in Pa, finite >0.
 * @param phase Dimensionless enum: 0 liquid, 1 vapor, 2 stable.
 * @returns Dimensionless Z.
 */
export function z_alpha(
  family: number,
  form_: Range,
  comp: Range,
  t: number,
  p: number,
  phase: number,
): number {
  return call(() =>
    engine().f64.zAlpha(familyCode(family), form(form_), component(comp), t, p, phase),
  );
}

/** Return the log fugacity coefficient of a pure component with a chosen alpha form.
 * @customfunction LN_PHI_ALPHA
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
 * @param form_ Row: alpha form code, then three parameters.
 * @param comp Row-major tc (K), pc (Pa), omega.
 * @param t Temperature in K, finite >0.
 * @param p Pressure in Pa, finite >0.
 * @param phase Dimensionless enum: 0 liquid, 1 vapor, 2 stable.
 * @returns One row: ln phi, Z; dimensionless.
 */
export function ln_phi_alpha(
  family: number,
  form_: Range,
  comp: Range,
  t: number,
  p: number,
  phase: number,
): Range {
  return call(() => {
    const r = engine().f64.lnPhiAlpha(
      familyCode(family),
      form(form_),
      component(comp),
      t,
      p,
      phase,
    );
    return [[r.ln_phi, r.z]];
  });
}

/** Return the pressure of a mixture with one alpha form for each component.
 * @customfunction MIXTURE_PRESSURE_ALPHA
 * @param mix Rows: family,tc,pc,omega, optional kij row.
 * @param forms_ One row per component: alpha form code, then three parameters.
 * @param x Dimensionless amounts, finite >=0, finite positive sum, one per component.
 * @param t Temperature in K, finite >0.
 * @param v Molar volume in m^3/mol, finite >0.
 * @returns Pressure in Pa.
 */
export function mixture_pressure_alpha(
  mix: Range,
  forms_: Range,
  x: Range,
  t: number,
  v: number,
): number {
  return call(() =>
    engine().f64.mixturePressureAlpha(mixture(mix), forms(forms_, mix.length), x.flat(), t, v),
  );
}

/** Return the compressibility factor of a mixture with one alpha form for each component.
 * @customfunction MIXTURE_Z_ALPHA
 * @param mix Rows: family,tc,pc,omega, optional kij row.
 * @param forms_ One row per component: alpha form code, then three parameters.
 * @param x Dimensionless amounts, finite >=0, finite positive sum, one per component.
 * @param t Temperature in K, finite >0.
 * @param p Pressure in Pa, finite >0.
 * @param phase Dimensionless enum: 0 liquid, 1 vapor, 2 stable.
 * @returns Dimensionless Z.
 */
export function mixture_z_alpha(
  mix: Range,
  forms_: Range,
  x: Range,
  t: number,
  p: number,
  phase: number,
): number {
  return call(() =>
    engine().f64.mixtureZAlpha(mixture(mix), forms(forms_, mix.length), x.flat(), t, p, phase),
  );
}

/** Return the log fugacity coefficients of a mixture with one alpha form for each component.
 * @customfunction MIXTURE_LN_PHI_ALPHA
 * @param mix Rows: family,tc,pc,omega, optional kij row.
 * @param forms_ One row per component: alpha form code, then three parameters.
 * @param x Dimensionless amounts, finite >=0, finite positive sum, one per component.
 * @param t Temperature in K, finite >0.
 * @param p Pressure in Pa, finite >0.
 * @param phase Dimensionless enum: 0 liquid, 1 vapor, 2 stable.
 * @returns One row: ln phi for each component, then Z; dimensionless.
 */
export function mixture_ln_phi_alpha(
  mix: Range,
  forms_: Range,
  x: Range,
  t: number,
  p: number,
  phase: number,
): Range {
  return call(() => {
    const r = engine().f64.mixtureLnPhiAlpha(
      mixture(mix),
      forms(forms_, mix.length),
      x.flat(),
      t,
      p,
      phase,
    );
    return [[...r.ln_phi, r.z]];
  });
}

/** Return a and b of an excess-Gibbs mixing rule.
 * @customfunction GE_PARAMS
 * @param method Dimensionless enum: 0 van der Waals asymmetric, 1 Huron-Vidal, 2 Wong-Sandler.
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
 * @param comps Rows: tc (K), pc (Pa), omega.
 * @param ka kij constant term A, empty or n*n values.
 * @param kb kij term B per K, empty or n*n values.
 * @param kc kij term C in K, empty or n*n values.
 * @param x Dimensionless amounts, one per component.
 * @param t Temperature in K, finite >0.
 * @param ge Excess Gibbs energy in J/mol.
 * @param lg Log activity coefficients, one per component (dimensionless).
 * @returns One row: a (Pa m^6/mol^2), b (m^3/mol).
 */
export function ge_params(
  method: number,
  family: number,
  comps: Range,
  ka: Range,
  kb: Range,
  kc: Range,
  x: Range,
  t: number,
  ge: number,
  lg: Range,
): Range {
  return call(() => {
    const k = kijModel(ka, kb, kc);
    const r = engine().f64.geParams(
      method,
      familyCode(family),
      comps.map((row) => component([row])),
      k.ka,
      k.kb,
      k.kc,
      x.flat(),
      t,
      ge,
      lg.flat(),
    );
    return [[r.a, r.b]];
  });
}

/** Return the log fugacity coefficients of an excess-Gibbs mixing rule.
 * @customfunction GE_LN_PHI
 * @param method Dimensionless enum: 0 van der Waals asymmetric, 1 Huron-Vidal, 2 Wong-Sandler.
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
 * @param comps Rows: tc (K), pc (Pa), omega.
 * @param ka kij constant term A, empty or n*n values.
 * @param kb kij term B per K, empty or n*n values.
 * @param kc kij term C in K, empty or n*n values.
 * @param x Dimensionless amounts, one per component.
 * @param t Temperature in K, finite >0.
 * @param p Pressure in Pa, finite >0.
 * @param phase Dimensionless enum: 0 liquid, 1 vapor, 2 stable.
 * @param ge Excess Gibbs energy in J/mol.
 * @param lg Log activity coefficients, one per component (dimensionless).
 * @returns One row: ln phi for each component.
 */
export function ge_ln_phi(
  method: number,
  family: number,
  comps: Range,
  ka: Range,
  kb: Range,
  kc: Range,
  x: Range,
  t: number,
  p: number,
  phase: number,
  ge: number,
  lg: Range,
): Range {
  return call(() => {
    const k = kijModel(ka, kb, kc);
    const r = engine().f64.geLnPhi(
      method,
      familyCode(family),
      comps.map((row) => component([row])),
      k.ka,
      k.kb,
      k.kc,
      x.flat(),
      t,
      p,
      phase,
      ge,
      lg.flat(),
    );
    return [[...r]];
  });
}

/** Return kij = A + B t + C / t for one pair of components.
 * @customfunction KIJ_VALUE
 * @param n Component count, whole number >0.
 * @param ka kij constant term A, empty or n*n values.
 * @param kb kij term B per K, empty or n*n values.
 * @param kc kij term C in K, empty or n*n values.
 * @param i Row index from 0, below n.
 * @param j Column index from 0, below n.
 * @param t Temperature in K, finite >0.
 * @returns Dimensionless kij.
 */
export function kij_value(
  n: number,
  ka: Range,
  kb: Range,
  kc: Range,
  i: number,
  j: number,
  t: number,
): number {
  return call(() => {
    const k = kijModel(ka, kb, kc);
    return engine().f64.kijValue(n, k.ka, k.kb, k.kc, i, j, t);
  });
}

/** Solve phase equilibrium at fixed temperature and pressure with the stability screen.
 * @customfunction PT_FLASH_STABLE
 * @param mix Rows: family,tc,pc,omega, optional kij row.
 * @param z Dimensionless amounts, finite >=0, finite positive sum, one per component.
 * @param t Temperature in K, finite >0.
 * @param p Pressure in Pa, finite >0.
 * @returns One row: phase (0 liquid,1 vapor,2 two-phase,3 single), v, z_liquid, z_vapor, iterations, all x, all y.
 */
export function pt_flash_stable(mix: Range, z: Range, t: number, p: number): Range {
  return call(() => {
    const r = engine().f64.ptFlashStable(mixture(mix), z.flat(), t, p);
    return [[r.phase, r.v, r.z_liquid, r.z_vapor, r.iterations, ...r.x, ...r.y]];
  });
}

function energyFlash(
  ph: boolean,
  [mix, z, cp, ref]: [Range, Range, Range, Range],
  [p, target, tMin, tMax]: [number, number, number, number],
): Range {
  return call(() => {
    const solve = ph ? engine().f64.phFlash : engine().f64.psFlash;
    const r = solve(mixture(mix), z.flat(), cp.flat(), ref.flat(), p, target, tMin, tMax);
    return [[r.t, r.phase, r.v, r.z_liquid, r.z_vapor, r.iterations, ...r.x, ...r.y]];
  });
}

/** Solve temperature and phase equilibrium at fixed pressure and molar enthalpy.
 * @customfunction PH_FLASH
 * @param mix Rows: family,tc,pc,omega, optional kij row.
 * @param z Dimensionless amounts, finite >=0, finite positive sum, one per component.
 * @param cp Ideal-gas Cp coefficients in J/mol/K, one row of three for each component.
 * @param ref Reference values, one row of four for each component: T in K, P in Pa, enthalpy in J/mol, entropy in J/mol/K.
 * @param p Pressure in Pa, finite >0.
 * @param h Target molar enthalpy in J/mol.
 * @param t_min Lowest temperature to search in K, finite >0.
 * @param t_max Highest temperature to search in K, finite, above t_min.
 * @returns One row: T in K, phase, v, z_liquid, z_vapor, iterations, all x, all y.
 */
export function ph_flash(
  mix: Range,
  z: Range,
  cp: Range,
  ref: Range,
  p: number,
  h: number,
  t_min: number,
  t_max: number,
): Range {
  return energyFlash(true, [mix, z, cp, ref], [p, h, t_min, t_max]);
}

/** Solve temperature and phase equilibrium at fixed pressure and molar entropy.
 * @customfunction PS_FLASH
 * @param mix Rows: family,tc,pc,omega, optional kij row.
 * @param z Dimensionless amounts, finite >=0, finite positive sum, one per component.
 * @param cp Ideal-gas Cp coefficients in J/mol/K, one row of three for each component.
 * @param ref Reference values, one row of four for each component: T in K, P in Pa, enthalpy in J/mol, entropy in J/mol/K.
 * @param p Pressure in Pa, finite >0.
 * @param s Target molar entropy in J/mol/K.
 * @param t_min Lowest temperature to search in K, finite >0.
 * @param t_max Highest temperature to search in K, finite, above t_min.
 * @returns One row: T in K, phase, v, z_liquid, z_vapor, iterations, all x, all y.
 */
export function ps_flash(
  mix: Range,
  z: Range,
  cp: Range,
  ref: Range,
  p: number,
  s: number,
  t_min: number,
  t_max: number,
): Range {
  return energyFlash(false, [mix, z, cp, ref], [p, s, t_min, t_max]);
}

/** Find the critical point of a mixture.
 * @customfunction CRITICAL_POINT
 * @param mix Rows: family,tc,pc,omega, optional kij row.
 * @param z Dimensionless amounts, finite >0, one per component.
 * @returns One row: T in K, P in Pa, V in m^3/mol.
 */
export function critical_point(mix: Range, z: Range): Range {
  return call(() => {
    const r = engine().f64.criticalPoint(mixture(mix), z.flat());
    return [[r.t, r.p, r.v]];
  });
}

/** Find the critical point of a mixture from an estimate.
 * @customfunction CRITICAL_POINT_FROM
 * @param mix Rows: family,tc,pc,omega, optional kij row.
 * @param z Dimensionless amounts, finite >0, one per component.
 * @param t_guess Start temperature in K, finite >0.
 * @param v_guess Start volume in m^3/mol, finite >0.
 * @returns One row: T in K, P in Pa, V in m^3/mol.
 */
export function critical_point_from(mix: Range, z: Range, t_guess: number, v_guess: number): Range {
  return call(() => {
    const r = engine().f64.criticalPointFrom(mixture(mix), z.flat(), t_guess, v_guess);
    return [[r.t, r.p, r.v]];
  });
}

function pointRows(
  points: readonly number[],
  incipient: readonly number[],
  written: number,
): Range {
  const n = written > 0 ? incipient.length / written : 0;
  return Array.from({ length: written }, (_, i): number[] => [
    ...points.slice(4 * i, 4 * i + 4),
    ...incipient.slice(i * n, (i + 1) * n),
  ]);
}

/** Trace the bubble curve of a mixture for 8 points.
 * @customfunction PHASE_ENVELOPE
 * @param mix Rows: family,tc,pc,omega, optional kij row.
 * @param z Dimensionless amounts, finite >=0, finite positive sum, one per component.
 * @param t Start temperature in K, finite >0.
 * @returns 8 rows: T in K, P in Pa, Z liquid, Z vapor, then one incipient fraction for each component.
 */
export function phase_envelope(mix: Range, z: Range, t: number): Range {
  return call(() => {
    const r = engine().f64.phaseEnvelope(mixture(mix), z.flat(), t, 8);
    return pointRows(r.points, r.incipient, r.written);
  });
}

/** Trace a bubble or dew curve with a chosen branch, step and number of points.
 * @customfunction PHASE_ENVELOPE_WITH_OPTIONS
 * @param mix Rows: family,tc,pc,omega, optional kij row.
 * @param z Dimensionless amounts, finite >=0, finite positive sum, one per component.
 * @param t Start temperature in K, finite >0.
 * @param branch 0 for the bubble curve, 1 for the dew curve.
 * @param step Largest step in the log coordinates, greater than 0 and at most 1.
 * @param points Number of points, 1 to 1024.
 * @returns One row for each point: T in K, P in Pa, Z liquid, Z vapor, then one incipient fraction for each component.
 */
export function phase_envelope_with_options(
  mix: Range,
  z: Range,
  t: number,
  branch: number,
  step: number,
  points: number,
): Range {
  return call(() => {
    const r = engine().f64.phaseEnvelopeWithOptions(
      mixture(mix),
      z.flat(),
      t,
      branch,
      step,
      points,
    );
    return pointRows(r.points, r.incipient, r.written);
  });
}

/** Join the bubble and dew curves of a mixture at its critical point.
 * @customfunction FULL_PHASE_ENVELOPE
 * @param mix Rows: family,tc,pc,omega, optional kij row.
 * @param z Dimensionless amounts, finite >=0, finite positive sum, one per component.
 * @param t Start temperature in K, finite >0.
 * @param step Largest step in the log coordinates, greater than 0 and at most 1.
 * @param points Largest number of points of each branch, 1 to 511.
 * @returns One row for each point, then one last row with eleven values: the critical T, P and V, then T, P, Z liquid and Z vapor at the highest temperature and at the highest pressure.
 */
export function full_phase_envelope(
  mix: Range,
  z: Range,
  t: number,
  step: number,
  points: number,
): Range {
  return call(() => {
    const r = engine().f64.fullPhaseEnvelope(mixture(mix), z.flat(), t, step, points);
    const rows = pointRows(r.points, r.incipient, r.written);
    const width = Math.max(11, ...rows.map((row): number => row.length));
    const last = [...r.critical, ...r.max_temperature, ...r.max_pressure];
    const pad = (row: number[]): number[] => [
      ...row,
      ...Array<number>(width - row.length).fill(NaN),
    ];
    return [...rows.map(pad), pad(last)];
  });
}
