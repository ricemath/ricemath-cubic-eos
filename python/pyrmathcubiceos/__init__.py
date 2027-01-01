"""Cubic equations of state in SI units: the pyo3 module when it is complete, else ctypes.

`BACKEND` names the layer in use: `"pyrmathcubiceos._native_pyo3"` or `"ctypes"`.
"""

from pyrmathcubiceos import _backend, _energy, _errors
from pyrmathcubiceos._energy import (
    CriticalPoint,
    EnergyFlash,
    EnvelopePoint,
    FullPhaseEnvelope,
    PhaseEnvelope,
)
from pyrmathcubiceos._functions import (
    LIB,
    PUBLIC,
    Component,
    Family,
    Flash,
    MixParams,
    Mixture,
    Phase,
    Roots,
)
from pyrmathcubiceos._native import LibraryNotFoundError
from pyrmathcubiceos._number_forms import _install
from pyrmathcubiceos._uncertain import NearLimitWarning, UncertainRoots, UncertainTuple

PUBLIC.update(_energy.build())
_PYO3 = _backend.choose(_backend.load_pyo3(), tuple(PUBLIC))
_LAYER = _errors if _PYO3 is None else _PYO3
BACKEND = "ctypes" if _PYO3 is None else _backend.PYO3_MODULE
_IMPL = PUBLIC if _PYO3 is None else {name: getattr(_PYO3, name) for name in PUBLIC}
CubicEosError = _LAYER.CubicEosError
InvalidInputError = _LAYER.InvalidInputError
NoConvergenceError = _LAYER.NoConvergenceError
NoValueError = _LAYER.NoValueError
NullPointerError = _LAYER.NullPointerError
PanicError = _LAYER.PanicError
UnknownError = _LAYER.UnknownError

omega_a = _IMPL["omega_a"]
omega_a_f32 = _IMPL["omega_a_f32"]
omega_b = _IMPL["omega_b"]
omega_b_f32 = _IMPL["omega_b_f32"]
m_factor = _IMPL["m_factor"]
m_factor_f32 = _IMPL["m_factor_f32"]
alpha = _IMPL["alpha"]
alpha_f32 = _IMPL["alpha_f32"]
pure_a = _IMPL["pure_a"]
pure_a_f32 = _IMPL["pure_a_f32"]
pure_da_dt = _IMPL["pure_da_dt"]
pure_da_dt_f32 = _IMPL["pure_da_dt_f32"]
pure_b = _IMPL["pure_b"]
pure_b_f32 = _IMPL["pure_b_f32"]
mixture_params = _IMPL["mixture_params"]
mixture_params_f32 = _IMPL["mixture_params_f32"]
mixture_d2a_dt2 = _IMPL["mixture_d2a_dt2"]
mixture_d2a_dt2_f32 = _IMPL["mixture_d2a_dt2_f32"]
rachford_rice = _IMPL["rachford_rice"]
rachford_rice_f32 = _IMPL["rachford_rice_f32"]
phase_compositions = _IMPL["phase_compositions"]
phase_compositions_f32 = _IMPL["phase_compositions_f32"]
residual_enthalpy = _IMPL["residual_enthalpy"]
residual_enthalpy_f32 = _IMPL["residual_enthalpy_f32"]
residual_entropy = _IMPL["residual_entropy"]
residual_entropy_f32 = _IMPL["residual_entropy_f32"]
residual_gibbs = _IMPL["residual_gibbs"]
residual_gibbs_f32 = _IMPL["residual_gibbs_f32"]
z_roots = _IMPL["z_roots"]
z_roots_f32 = _IMPL["z_roots_f32"]
z_phase = _IMPL["z_phase"]
z_phase_f32 = _IMPL["z_phase_f32"]
pressure = _IMPL["pressure"]
pressure_f32 = _IMPL["pressure_f32"]
translated_volume = _IMPL["translated_volume"]
translated_volume_f32 = _IMPL["translated_volume_f32"]
ln_phi_shift = _IMPL["ln_phi_shift"]
ln_phi_shift_f32 = _IMPL["ln_phi_shift_f32"]
wilson_k = _IMPL["wilson_k"]
wilson_k_f32 = _IMPL["wilson_k_f32"]
wilson_ln_k = _IMPL["wilson_ln_k"]
wilson_ln_k_f32 = _IMPL["wilson_ln_k_f32"]
wilson_pressure = _IMPL["wilson_pressure"]
wilson_pressure_f32 = _IMPL["wilson_pressure_f32"]
wilson_bubble_pressure = _IMPL["wilson_bubble_pressure"]
wilson_bubble_pressure_f32 = _IMPL["wilson_bubble_pressure_f32"]
wilson_dew_pressure = _IMPL["wilson_dew_pressure"]
wilson_dew_pressure_f32 = _IMPL["wilson_dew_pressure_f32"]
wilson_bubble_temperature = _IMPL["wilson_bubble_temperature"]
wilson_bubble_temperature_f32 = _IMPL["wilson_bubble_temperature_f32"]
wilson_dew_temperature = _IMPL["wilson_dew_temperature"]
wilson_dew_temperature_f32 = _IMPL["wilson_dew_temperature_f32"]
wilson_vapor_fraction = _IMPL["wilson_vapor_fraction"]
wilson_vapor_fraction_f32 = _IMPL["wilson_vapor_fraction_f32"]
wilson_flash = _IMPL["wilson_flash"]
wilson_flash_f32 = _IMPL["wilson_flash_f32"]
ln_phi = _IMPL["ln_phi"]
ln_phi_f32 = _IMPL["ln_phi_f32"]
tangent_plane_distance = _IMPL["tangent_plane_distance"]
tangent_plane_distance_f32 = _IMPL["tangent_plane_distance_f32"]
stability_test = _IMPL["stability_test"]
stability_test_f32 = _IMPL["stability_test_f32"]
saturation_pressure = _IMPL["saturation_pressure"]
saturation_pressure_f32 = _IMPL["saturation_pressure_f32"]
saturation_z = _IMPL["saturation_z"]
saturation_z_f32 = _IMPL["saturation_z_f32"]
saturation_temperature = _IMPL["saturation_temperature"]
saturation_temperature_f32 = _IMPL["saturation_temperature_f32"]
bubble_pressure = _IMPL["bubble_pressure"]
bubble_pressure_f32 = _IMPL["bubble_pressure_f32"]
dew_pressure = _IMPL["dew_pressure"]
dew_pressure_f32 = _IMPL["dew_pressure_f32"]
ph_flash = _IMPL["ph_flash"]
ph_flash_f32 = _IMPL["ph_flash_f32"]
ps_flash = _IMPL["ps_flash"]
ps_flash_f32 = _IMPL["ps_flash_f32"]
critical_point = _IMPL["critical_point"]
critical_point_f32 = _IMPL["critical_point_f32"]
critical_point_from = _IMPL["critical_point_from"]
critical_point_from_f32 = _IMPL["critical_point_from_f32"]
phase_envelope = _IMPL["phase_envelope"]
phase_envelope_f32 = _IMPL["phase_envelope_f32"]
phase_envelope_with_options = _IMPL["phase_envelope_with_options"]
phase_envelope_with_options_f32 = _IMPL["phase_envelope_with_options_f32"]
full_phase_envelope = _IMPL["full_phase_envelope"]
full_phase_envelope_f32 = _IMPL["full_phase_envelope_f32"]
pt_flash = _IMPL["pt_flash"]
pt_flash_f32 = _IMPL["pt_flash_f32"]
__version__ = LIB.rm_cubiceos_version().decode("ascii")
alpha_derivs = _IMPL["alpha_derivs"]
alpha_derivs_f32 = _IMPL["alpha_derivs_f32"]
pure_a_derivs = _IMPL["pure_a_derivs"]
pure_a_derivs_f32 = _IMPL["pure_a_derivs_f32"]
pressure_alpha = _IMPL["pressure_alpha"]
pressure_alpha_f32 = _IMPL["pressure_alpha_f32"]
z_alpha = _IMPL["z_alpha"]
z_alpha_f32 = _IMPL["z_alpha_f32"]
ln_phi_alpha = _IMPL["ln_phi_alpha"]
ln_phi_alpha_f32 = _IMPL["ln_phi_alpha_f32"]
mixture_pressure_alpha = _IMPL["mixture_pressure_alpha"]
mixture_pressure_alpha_f32 = _IMPL["mixture_pressure_alpha_f32"]
mixture_z_alpha = _IMPL["mixture_z_alpha"]
mixture_z_alpha_f32 = _IMPL["mixture_z_alpha_f32"]
mixture_ln_phi_alpha = _IMPL["mixture_ln_phi_alpha"]
mixture_ln_phi_alpha_f32 = _IMPL["mixture_ln_phi_alpha_f32"]
ge_params = _IMPL["ge_params"]
ge_params_f32 = _IMPL["ge_params_f32"]
ge_ln_phi = _IMPL["ge_ln_phi"]
ge_ln_phi_f32 = _IMPL["ge_ln_phi_f32"]
kij_value = _IMPL["kij_value"]
kij_value_f32 = _IMPL["kij_value_f32"]
pt_flash_stable = _IMPL["pt_flash_stable"]
pt_flash_stable_f32 = _IMPL["pt_flash_stable_f32"]

__all__ = [
    "Component",
    "CriticalPoint",
    "CubicEosError",
    "EnergyFlash",
    "EnvelopePoint",
    "Family",
    "Flash",
    "FullPhaseEnvelope",
    "InvalidInputError",
    "LibraryNotFoundError",
    "MixParams",
    "Mixture",
    "NearLimitWarning",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Phase",
    "PhaseEnvelope",
    "Roots",
    "UncertainRoots",
    "UncertainTuple",
    "UnknownError",
    "alpha",
    "alpha_derivs",
    "alpha_derivs_f32",
    "alpha_f32",
    "bubble_pressure",
    "bubble_pressure_f32",
    "critical_point",
    "critical_point_f32",
    "critical_point_from",
    "critical_point_from_f32",
    "dew_pressure",
    "dew_pressure_f32",
    "full_phase_envelope",
    "full_phase_envelope_f32",
    "ge_ln_phi",
    "ge_ln_phi_f32",
    "ge_params",
    "ge_params_f32",
    "kij_value",
    "kij_value_f32",
    "ln_phi",
    "ln_phi_alpha",
    "ln_phi_alpha_f32",
    "ln_phi_f32",
    "ln_phi_shift",
    "ln_phi_shift_f32",
    "m_factor",
    "m_factor_f32",
    "mixture_d2a_dt2",
    "mixture_d2a_dt2_f32",
    "mixture_ln_phi_alpha",
    "mixture_ln_phi_alpha_f32",
    "mixture_params",
    "mixture_params_f32",
    "mixture_pressure_alpha",
    "mixture_pressure_alpha_f32",
    "mixture_z_alpha",
    "mixture_z_alpha_f32",
    "omega_a",
    "omega_a_f32",
    "omega_b",
    "omega_b_f32",
    "ph_flash",
    "ph_flash_f32",
    "phase_compositions",
    "phase_compositions_f32",
    "phase_envelope",
    "phase_envelope_f32",
    "phase_envelope_with_options",
    "phase_envelope_with_options_f32",
    "pressure",
    "pressure_alpha",
    "pressure_alpha_f32",
    "pressure_f32",
    "ps_flash",
    "ps_flash_f32",
    "pt_flash",
    "pt_flash_f32",
    "pt_flash_stable",
    "pt_flash_stable_f32",
    "pure_a",
    "pure_a_derivs",
    "pure_a_derivs_f32",
    "pure_a_f32",
    "pure_b",
    "pure_b_f32",
    "pure_da_dt",
    "pure_da_dt_f32",
    "rachford_rice",
    "rachford_rice_f32",
    "residual_enthalpy",
    "residual_enthalpy_f32",
    "residual_entropy",
    "residual_entropy_f32",
    "residual_gibbs",
    "residual_gibbs_f32",
    "saturation_pressure",
    "saturation_pressure_f32",
    "saturation_temperature",
    "saturation_temperature_f32",
    "saturation_z",
    "saturation_z_f32",
    "stability_test",
    "stability_test_f32",
    "tangent_plane_distance",
    "tangent_plane_distance_f32",
    "translated_volume",
    "translated_volume_f32",
    "wilson_bubble_pressure",
    "wilson_bubble_pressure_f32",
    "wilson_bubble_temperature",
    "wilson_bubble_temperature_f32",
    "wilson_dew_pressure",
    "wilson_dew_pressure_f32",
    "wilson_dew_temperature",
    "wilson_dew_temperature_f32",
    "wilson_flash",
    "wilson_flash_f32",
    "wilson_k",
    "wilson_k_f32",
    "wilson_ln_k",
    "wilson_ln_k_f32",
    "wilson_pressure",
    "wilson_pressure_f32",
    "wilson_vapor_fraction",
    "wilson_vapor_fraction_f32",
    "z_alpha",
    "z_alpha_f32",
    "z_phase",
    "z_phase_f32",
    "z_roots",
    "z_roots_f32",
]

# Dispatch plain inputs through the selected backend and retain explicit f32 aliases.
globals().update(_install(_IMPL, _LAYER))
