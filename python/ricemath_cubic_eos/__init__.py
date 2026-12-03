"""Cubic equations of state through the C library, in SI units."""

from ricemath_cubic_eos._errors import (
    CubicEosError,
    InvalidInputError,
    NoConvergenceError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
)
from ricemath_cubic_eos._functions import (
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
from ricemath_cubic_eos._native import LibraryNotFoundError

omega_a = PUBLIC["omega_a"]
omega_a_f32 = PUBLIC["omega_a_f32"]
omega_b = PUBLIC["omega_b"]
omega_b_f32 = PUBLIC["omega_b_f32"]
m_factor = PUBLIC["m_factor"]
m_factor_f32 = PUBLIC["m_factor_f32"]
alpha = PUBLIC["alpha"]
alpha_f32 = PUBLIC["alpha_f32"]
pure_a = PUBLIC["pure_a"]
pure_a_f32 = PUBLIC["pure_a_f32"]
pure_da_dt = PUBLIC["pure_da_dt"]
pure_da_dt_f32 = PUBLIC["pure_da_dt_f32"]
pure_b = PUBLIC["pure_b"]
pure_b_f32 = PUBLIC["pure_b_f32"]
mixture_params = PUBLIC["mixture_params"]
mixture_params_f32 = PUBLIC["mixture_params_f32"]
mixture_d2a_dt2 = PUBLIC["mixture_d2a_dt2"]
mixture_d2a_dt2_f32 = PUBLIC["mixture_d2a_dt2_f32"]
rachford_rice = PUBLIC["rachford_rice"]
rachford_rice_f32 = PUBLIC["rachford_rice_f32"]
phase_compositions = PUBLIC["phase_compositions"]
phase_compositions_f32 = PUBLIC["phase_compositions_f32"]
residual_enthalpy = PUBLIC["residual_enthalpy"]
residual_enthalpy_f32 = PUBLIC["residual_enthalpy_f32"]
residual_entropy = PUBLIC["residual_entropy"]
residual_entropy_f32 = PUBLIC["residual_entropy_f32"]
residual_gibbs = PUBLIC["residual_gibbs"]
residual_gibbs_f32 = PUBLIC["residual_gibbs_f32"]
z_roots = PUBLIC["z_roots"]
z_roots_f32 = PUBLIC["z_roots_f32"]
z_phase = PUBLIC["z_phase"]
z_phase_f32 = PUBLIC["z_phase_f32"]
pressure = PUBLIC["pressure"]
pressure_f32 = PUBLIC["pressure_f32"]
translated_volume = PUBLIC["translated_volume"]
translated_volume_f32 = PUBLIC["translated_volume_f32"]
ln_phi_shift = PUBLIC["ln_phi_shift"]
ln_phi_shift_f32 = PUBLIC["ln_phi_shift_f32"]
wilson_k = PUBLIC["wilson_k"]
wilson_k_f32 = PUBLIC["wilson_k_f32"]
wilson_ln_k = PUBLIC["wilson_ln_k"]
wilson_ln_k_f32 = PUBLIC["wilson_ln_k_f32"]
wilson_pressure = PUBLIC["wilson_pressure"]
wilson_pressure_f32 = PUBLIC["wilson_pressure_f32"]
wilson_bubble_pressure = PUBLIC["wilson_bubble_pressure"]
wilson_bubble_pressure_f32 = PUBLIC["wilson_bubble_pressure_f32"]
wilson_dew_pressure = PUBLIC["wilson_dew_pressure"]
wilson_dew_pressure_f32 = PUBLIC["wilson_dew_pressure_f32"]
wilson_bubble_temperature = PUBLIC["wilson_bubble_temperature"]
wilson_bubble_temperature_f32 = PUBLIC["wilson_bubble_temperature_f32"]
wilson_dew_temperature = PUBLIC["wilson_dew_temperature"]
wilson_dew_temperature_f32 = PUBLIC["wilson_dew_temperature_f32"]
wilson_vapor_fraction = PUBLIC["wilson_vapor_fraction"]
wilson_vapor_fraction_f32 = PUBLIC["wilson_vapor_fraction_f32"]
wilson_flash = PUBLIC["wilson_flash"]
wilson_flash_f32 = PUBLIC["wilson_flash_f32"]
ln_phi = PUBLIC["ln_phi"]
ln_phi_f32 = PUBLIC["ln_phi_f32"]
tangent_plane_distance = PUBLIC["tangent_plane_distance"]
tangent_plane_distance_f32 = PUBLIC["tangent_plane_distance_f32"]
stability_test = PUBLIC["stability_test"]
stability_test_f32 = PUBLIC["stability_test_f32"]
saturation_pressure = PUBLIC["saturation_pressure"]
saturation_pressure_f32 = PUBLIC["saturation_pressure_f32"]
saturation_z = PUBLIC["saturation_z"]
saturation_z_f32 = PUBLIC["saturation_z_f32"]
saturation_temperature = PUBLIC["saturation_temperature"]
saturation_temperature_f32 = PUBLIC["saturation_temperature_f32"]
bubble_pressure = PUBLIC["bubble_pressure"]
bubble_pressure_f32 = PUBLIC["bubble_pressure_f32"]
dew_pressure = PUBLIC["dew_pressure"]
dew_pressure_f32 = PUBLIC["dew_pressure_f32"]
pt_flash = PUBLIC["pt_flash"]
pt_flash_f32 = PUBLIC["pt_flash_f32"]
__version__ = LIB.rm_cubiceos_version().decode("ascii")
__all__ = [
    "Component",
    "CubicEosError",
    "Family",
    "Flash",
    "InvalidInputError",
    "LibraryNotFoundError",
    "MixParams",
    "Mixture",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Phase",
    "Roots",
    "UnknownError",
    "wilson_k",
    "wilson_k_f32",
    "wilson_ln_k",
    "wilson_ln_k_f32",
    "wilson_pressure",
    "wilson_pressure_f32",
    "wilson_bubble_pressure",
    "wilson_bubble_pressure_f32",
    "wilson_dew_pressure",
    "wilson_dew_pressure_f32",
    "wilson_bubble_temperature",
    "wilson_bubble_temperature_f32",
    "wilson_dew_temperature",
    "wilson_dew_temperature_f32",
    "wilson_vapor_fraction",
    "wilson_vapor_fraction_f32",
    "wilson_flash",
    "wilson_flash_f32",
    "ln_phi",
    "ln_phi_f32",
    "tangent_plane_distance",
    "tangent_plane_distance_f32",
    "stability_test",
    "stability_test_f32",
    "saturation_pressure",
    "saturation_pressure_f32",
    "saturation_z",
    "saturation_z_f32",
    "saturation_temperature",
    "saturation_temperature_f32",
    "bubble_pressure",
    "bubble_pressure_f32",
    "dew_pressure",
    "dew_pressure_f32",
    "pt_flash",
    "pt_flash_f32",
    "alpha",
    "alpha_f32",
    "ln_phi_shift",
    "ln_phi_shift_f32",
    "m_factor",
    "m_factor_f32",
    "mixture_d2a_dt2",
    "mixture_d2a_dt2_f32",
    "mixture_params",
    "mixture_params_f32",
    "omega_a",
    "omega_a_f32",
    "omega_b",
    "omega_b_f32",
    "phase_compositions",
    "phase_compositions_f32",
    "pressure",
    "pressure_f32",
    "pure_a",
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
    "translated_volume",
    "translated_volume_f32",
    "z_phase",
    "z_phase_f32",
    "z_roots",
    "z_roots_f32",
]
