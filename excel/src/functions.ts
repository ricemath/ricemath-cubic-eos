import { CubicEosError, STATUS } from "../../wasm/js/cubic-eos.js";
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
