import { load } from "../../wasm/js/cubic-eos.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
import * as uncertain from "./uncertain.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

export const bindings = {
  OMEGA_A: functions.omega_a,
  OMEGA_B: functions.omega_b,
  M_FACTOR: functions.m_factor,
  ALPHA: functions.alpha,
  PURE_A: functions.pure_a,
  PURE_DA_DT: functions.pure_da_dt,
  PURE_B: functions.pure_b,
  MIXTURE_PARAMS: functions.mixture_params,
  MIXTURE_D2A_DT2: functions.mixture_d2a_dt2,
  RACHFORD_RICE: functions.rachford_rice,
  PHASE_COMPOSITIONS: functions.phase_compositions,
  RESIDUAL_ENTHALPY: functions.residual_enthalpy,
  RESIDUAL_ENTROPY: functions.residual_entropy,
  RESIDUAL_GIBBS: functions.residual_gibbs,
  Z_ROOTS: functions.z_roots,
  Z_PHASE: functions.z_phase,
  PRESSURE: functions.pressure,
  TRANSLATED_VOLUME: functions.translated_volume,
  LN_PHI_SHIFT: functions.ln_phi_shift,
  WILSON_K: functions.wilson_k,
  WILSON_LN_K: functions.wilson_ln_k,
  WILSON_PRESSURE: functions.wilson_pressure,
  WILSON_BUBBLE_PRESSURE: functions.wilson_bubble_pressure,
  WILSON_DEW_PRESSURE: functions.wilson_dew_pressure,
  WILSON_BUBBLE_TEMPERATURE: functions.wilson_bubble_temperature,
  WILSON_DEW_TEMPERATURE: functions.wilson_dew_temperature,
  WILSON_VAPOR_FRACTION: functions.wilson_vapor_fraction,
  WILSON_FLASH: functions.wilson_flash,
  LN_PHI: functions.ln_phi,
  TANGENT_PLANE_DISTANCE: functions.tangent_plane_distance,
  STABILITY_TEST: functions.stability_test,
  SATURATION_PRESSURE: functions.saturation_pressure,
  SATURATION_Z: functions.saturation_z,
  SATURATION_TEMPERATURE: functions.saturation_temperature,
  BUBBLE_PRESSURE: functions.bubble_pressure,
  DEW_PRESSURE: functions.dew_pressure,
  PT_FLASH: functions.pt_flash,
  ALPHA_DERIVS: functions.alpha_derivs,
  PURE_A_DERIVS: functions.pure_a_derivs,
  PRESSURE_ALPHA: functions.pressure_alpha,
  Z_ALPHA: functions.z_alpha,
  LN_PHI_ALPHA: functions.ln_phi_alpha,
  MIXTURE_PRESSURE_ALPHA: functions.mixture_pressure_alpha,
  MIXTURE_Z_ALPHA: functions.mixture_z_alpha,
  MIXTURE_LN_PHI_ALPHA: functions.mixture_ln_phi_alpha,
  GE_PARAMS: functions.ge_params,
  GE_LN_PHI: functions.ge_ln_phi,
  KIJ_VALUE: functions.kij_value,
  PT_FLASH_STABLE: functions.pt_flash_stable,
  PH_FLASH: functions.ph_flash,
  PS_FLASH: functions.ps_flash,
  CRITICAL_POINT: functions.critical_point,
  CRITICAL_POINT_FROM: functions.critical_point_from,
  PHASE_ENVELOPE: functions.phase_envelope,
  PHASE_ENVELOPE_WITH_OPTIONS: functions.phase_envelope_with_options,
  FULL_PHASE_ENVELOPE: functions.full_phase_envelope,
  M_FACTOR_U: uncertain.m_factor_u,
  ALPHA_U: uncertain.alpha_u,
  PURE_A_U: uncertain.pure_a_u,
  PURE_DA_DT_U: uncertain.pure_da_dt_u,
  PURE_B_U: uncertain.pure_b_u,
  WILSON_K_U: uncertain.wilson_k_u,
  WILSON_LN_K_U: uncertain.wilson_ln_k_u,
  WILSON_PRESSURE_U: uncertain.wilson_pressure_u,
  LN_PHI_SHIFT_U: uncertain.ln_phi_shift_u,
  Z_ROOTS_U: uncertain.z_roots_u,
  Z_PHASE_U: uncertain.z_phase_u,
  ALPHA_DERIVS_U: uncertain.alpha_derivs_u,
  PURE_A_DERIVS_U: uncertain.pure_a_derivs_u,
  PRESSURE_ALPHA_U: uncertain.pressure_alpha_u,
  Z_ALPHA_U: uncertain.z_alpha_u,
  LN_PHI_ALPHA_U: uncertain.ln_phi_alpha_u,
  SATURATION_PRESSURE_U: uncertain.saturation_pressure_u,
  SATURATION_Z_U: uncertain.saturation_z_u,
  SATURATION_TEMPERATURE_U: uncertain.saturation_temperature_u,
};

Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_cubic_eos_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Wasm fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(bindings)) CustomFunctions.associate(id, fn);
});
