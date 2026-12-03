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
__version__ = LIB.rm_cubiceos_version().decode("ascii")
__all__ = [
    "Component",
    "CubicEosError",
    "Family",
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
