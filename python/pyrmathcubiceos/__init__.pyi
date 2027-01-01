import fractions
import typing

from pyrmathcubiceos._energy import CriticalPoint as CriticalPoint
from pyrmathcubiceos._energy import EnergyFlash as EnergyFlash
from pyrmathcubiceos._energy import EnvelopePoint as EnvelopePoint
from pyrmathcubiceos._energy import FullPhaseEnvelope as FullPhaseEnvelope
from pyrmathcubiceos._energy import PhaseEnvelope as PhaseEnvelope
from pyrmathcubiceos._errors import CubicEosError as CubicEosError
from pyrmathcubiceos._errors import InvalidInputError as InvalidInputError
from pyrmathcubiceos._errors import NoConvergenceError as NoConvergenceError
from pyrmathcubiceos._errors import NoValueError as NoValueError
from pyrmathcubiceos._errors import NullPointerError as NullPointerError
from pyrmathcubiceos._errors import PanicError as PanicError
from pyrmathcubiceos._errors import UnknownError as UnknownError
from pyrmathcubiceos._functions import Component as Component
from pyrmathcubiceos._functions import Family as Family
from pyrmathcubiceos._functions import Flash as Flash
from pyrmathcubiceos._functions import MixParams as MixParams
from pyrmathcubiceos._functions import Mixture as Mixture
from pyrmathcubiceos._functions import Phase as Phase
from pyrmathcubiceos._functions import Roots as Roots
from pyrmathcubiceos._native import LibraryNotFoundError as LibraryNotFoundError
from pyrmathcubiceos._uncertain import NearLimitWarning as NearLimitWarning
from pyrmathcubiceos._uncertain import UncertainRoots as UncertainRoots
from pyrmathcubiceos._uncertain import UncertainTuple as UncertainTuple

class _Float32(typing.Protocol):
    def __float__(self) -> float: ...

_Real: typing.TypeAlias = float | int | fractions.Fraction | _Float32

class Measured(typing.Protocol):
    nominal: float
    std_dev: float

class MeasuredComponent(typing.Protocol):
    tc: float | Measured
    pc: float | Measured
    omega: float | Measured

BACKEND: str
__version__: str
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

def omega_a(family: int) -> float: ...
def omega_a_f32(family: int) -> float: ...
def omega_b(family: int) -> float: ...
def omega_b_f32(family: int) -> float: ...
@typing.overload
def m_factor(family: int, omega: _Real) -> float: ...
@typing.overload
def m_factor(family: int, omega: _Real | Measured) -> object: ...
@typing.overload
def m_factor_f32(family: int, omega: float) -> float: ...
@typing.overload
def m_factor_f32(family: int, omega: float | Measured) -> object: ...
@typing.overload
def alpha(family: int, omega: _Real, tr: _Real) -> float: ...
@typing.overload
def alpha(family: int, omega: _Real | Measured, tr: _Real | Measured) -> object: ...
@typing.overload
def alpha_f32(family: int, omega: float, tr: float) -> float: ...
@typing.overload
def alpha_f32(family: int, omega: float | Measured, tr: float | Measured) -> object: ...
@typing.overload
def pure_a(family: int, comp: Component, t: _Real) -> float: ...
@typing.overload
def pure_a(family: int, comp: MeasuredComponent, t: _Real | Measured) -> object: ...
@typing.overload
def pure_a_f32(family: int, comp: Component, t: float) -> float: ...
@typing.overload
def pure_a_f32(family: int, comp: MeasuredComponent, t: float | Measured) -> object: ...
@typing.overload
def pure_da_dt(family: int, comp: Component, t: _Real) -> float: ...
@typing.overload
def pure_da_dt(family: int, comp: MeasuredComponent, t: _Real | Measured) -> object: ...
@typing.overload
def pure_da_dt_f32(family: int, comp: Component, t: float) -> float: ...
@typing.overload
def pure_da_dt_f32(family: int, comp: MeasuredComponent, t: float | Measured) -> object: ...
@typing.overload
def pure_b(family: int, comp: Component) -> float: ...
@typing.overload
def pure_b(family: int, comp: MeasuredComponent) -> object: ...
@typing.overload
def pure_b_f32(family: int, comp: Component) -> float: ...
@typing.overload
def pure_b_f32(family: int, comp: MeasuredComponent) -> object: ...
def mixture_params(mix: Mixture, x: list[float], t: _Real, work: list[float]) -> MixParams: ...
def mixture_params_f32(mix: Mixture, x: list[float], t: float, work: list[float]) -> MixParams: ...
def mixture_d2a_dt2(mix: Mixture, x: list[float], t: _Real, work: list[float]) -> float: ...
def mixture_d2a_dt2_f32(mix: Mixture, x: list[float], t: float, work: list[float]) -> float: ...
def rachford_rice(z: list[float], k: list[float]) -> float: ...
def rachford_rice_f32(z: list[float], k: list[float]) -> float: ...
def phase_compositions(
    z: list[float], k: list[float], v: _Real, x: list[float], y: list[float]
) -> None: ...
def phase_compositions_f32(
    z: list[float], k: list[float], v: float, x: list[float], y: list[float]
) -> None: ...
def residual_enthalpy(
    mix: Mixture, x: list[float], t: _Real, p: _Real, z: _Real, work: list[float]
) -> float: ...
def residual_enthalpy_f32(
    mix: Mixture, x: list[float], t: float, p: float, z: float, work: list[float]
) -> float: ...
def residual_entropy(
    mix: Mixture, x: list[float], t: _Real, p: _Real, z: _Real, work: list[float]
) -> float: ...
def residual_entropy_f32(
    mix: Mixture, x: list[float], t: float, p: float, z: float, work: list[float]
) -> float: ...
def residual_gibbs(
    mix: Mixture, x: list[float], t: _Real, p: _Real, z: _Real, work: list[float]
) -> float: ...
def residual_gibbs_f32(
    mix: Mixture, x: list[float], t: float, p: float, z: float, work: list[float]
) -> float: ...
@typing.overload
def z_roots(family: int, a: _Real, b: _Real) -> Roots: ...
@typing.overload
def z_roots(family: int, a: _Real | Measured, b: _Real | Measured) -> object: ...
@typing.overload
def z_roots_f32(family: int, a: float, b: float) -> Roots: ...
@typing.overload
def z_roots_f32(family: int, a: float | Measured, b: float | Measured) -> object: ...
@typing.overload
def z_phase(family: int, a: _Real, b: _Real, phase: int) -> float: ...
@typing.overload
def z_phase(family: int, a: _Real | Measured, b: _Real | Measured, phase: int) -> object: ...
@typing.overload
def z_phase_f32(family: int, a: float, b: float, phase: int) -> float: ...
@typing.overload
def z_phase_f32(family: int, a: float | Measured, b: float | Measured, phase: int) -> object: ...
def pressure(mix: Mixture, x: list[float], t: _Real, v: _Real, work: list[float]) -> float: ...
def pressure_f32(mix: Mixture, x: list[float], t: float, v: float, work: list[float]) -> float: ...
def translated_volume(x: list[float], c: list[float], v: _Real) -> float: ...
def translated_volume_f32(x: list[float], c: list[float], v: float) -> float: ...
@typing.overload
def ln_phi_shift(
    c: int | fractions.Fraction, t: int | fractions.Fraction, p: int | fractions.Fraction
) -> fractions.Fraction: ...
@typing.overload
def ln_phi_shift(c: float, t: float, p: float) -> float: ...
@typing.overload
def ln_phi_shift(c: _Real, t: _Real, p: _Real) -> float | fractions.Fraction: ...
@typing.overload
def ln_phi_shift(c: _Real | Measured, t: _Real | Measured, p: _Real | Measured) -> object: ...
@typing.overload
def ln_phi_shift_f32(c: float, t: float, p: float) -> float: ...
@typing.overload
def ln_phi_shift_f32(c: float | Measured, t: float | Measured, p: float | Measured) -> object: ...
@typing.overload
def wilson_k(comp: Component, t: _Real, p: _Real) -> float: ...
@typing.overload
def wilson_k(comp: MeasuredComponent, t: _Real | Measured, p: _Real | Measured) -> object: ...
@typing.overload
def wilson_k_f32(comp: Component, t: float, p: float) -> float: ...
@typing.overload
def wilson_k_f32(comp: MeasuredComponent, t: float | Measured, p: float | Measured) -> object: ...
@typing.overload
def wilson_ln_k(comp: Component, t: _Real, p: _Real) -> float: ...
@typing.overload
def wilson_ln_k(comp: MeasuredComponent, t: _Real | Measured, p: _Real | Measured) -> object: ...
@typing.overload
def wilson_ln_k_f32(comp: Component, t: float, p: float) -> float: ...
@typing.overload
def wilson_ln_k_f32(
    comp: MeasuredComponent, t: float | Measured, p: float | Measured
) -> object: ...
@typing.overload
def wilson_pressure(comp: Component, t: _Real) -> float: ...
@typing.overload
def wilson_pressure(comp: MeasuredComponent, t: _Real | Measured) -> object: ...
@typing.overload
def wilson_pressure_f32(comp: Component, t: float) -> float: ...
@typing.overload
def wilson_pressure_f32(comp: MeasuredComponent, t: float | Measured) -> object: ...
def wilson_bubble_pressure(comps: tuple[Component, ...], x: list[float], t: _Real) -> float: ...
def wilson_bubble_pressure_f32(comps: tuple[Component, ...], x: list[float], t: float) -> float: ...
def wilson_dew_pressure(comps: tuple[Component, ...], y: list[float], t: _Real) -> float: ...
def wilson_dew_pressure_f32(comps: tuple[Component, ...], y: list[float], t: float) -> float: ...
def wilson_bubble_temperature(comps: tuple[Component, ...], x: list[float], p: _Real) -> float: ...
def wilson_bubble_temperature_f32(
    comps: tuple[Component, ...], x: list[float], p: float
) -> float: ...
def wilson_dew_temperature(comps: tuple[Component, ...], y: list[float], p: _Real) -> float: ...
def wilson_dew_temperature_f32(comps: tuple[Component, ...], y: list[float], p: float) -> float: ...
def wilson_vapor_fraction(
    comps: tuple[Component, ...], z: list[float], t: _Real, p: _Real, k: list[float]
) -> float: ...
def wilson_vapor_fraction_f32(
    comps: tuple[Component, ...], z: list[float], t: float, p: float, k: list[float]
) -> float: ...
def wilson_flash(
    comps: tuple[Component, ...],
    z: list[float],
    t: _Real,
    p: _Real,
    k: list[float],
    x: list[float],
    y: list[float],
) -> float: ...
def wilson_flash_f32(
    comps: tuple[Component, ...],
    z: list[float],
    t: float,
    p: float,
    k: list[float],
    x: list[float],
    y: list[float],
) -> float: ...
def ln_phi(
    mix: Mixture,
    x: list[float],
    t: _Real,
    p: _Real,
    z: _Real,
    work: list[float],
    out: list[float],
) -> None: ...
def ln_phi_f32(
    mix: Mixture,
    x: list[float],
    t: float,
    p: float,
    z: float,
    work: list[float],
    out: list[float],
) -> None: ...
def tangent_plane_distance(
    mix: Mixture, z: list[float], w: list[float], t: _Real, p: _Real, work: list[float]
) -> float: ...
def tangent_plane_distance_f32(
    mix: Mixture, z: list[float], w: list[float], t: float, p: float, work: list[float]
) -> float: ...
def stability_test(
    mix: Mixture,
    z: list[float],
    t: _Real,
    p: _Real,
    work: list[float],
    out: list[float],
) -> float: ...
def stability_test_f32(
    mix: Mixture,
    z: list[float],
    t: float,
    p: float,
    work: list[float],
    out: list[float],
) -> float: ...
@typing.overload
def saturation_pressure(family: int, comp: Component, t: _Real) -> float: ...
@typing.overload
def saturation_pressure(family: int, comp: MeasuredComponent, t: _Real | Measured) -> object: ...
@typing.overload
def saturation_pressure_f32(family: int, comp: Component, t: float) -> float: ...
@typing.overload
def saturation_pressure_f32(
    family: int, comp: MeasuredComponent, t: float | Measured
) -> object: ...
@typing.overload
def saturation_z(family: int, comp: Component, t: _Real) -> tuple[float, float]: ...
@typing.overload
def saturation_z(family: int, comp: MeasuredComponent, t: _Real | Measured) -> object: ...
@typing.overload
def saturation_z_f32(family: int, comp: Component, t: float) -> tuple[float, float]: ...
@typing.overload
def saturation_z_f32(family: int, comp: MeasuredComponent, t: float | Measured) -> object: ...
@typing.overload
def saturation_temperature(family: int, comp: Component, p: _Real) -> float: ...
@typing.overload
def saturation_temperature(family: int, comp: MeasuredComponent, p: _Real | Measured) -> object: ...
@typing.overload
def saturation_temperature_f32(family: int, comp: Component, p: float) -> float: ...
@typing.overload
def saturation_temperature_f32(
    family: int, comp: MeasuredComponent, p: float | Measured
) -> object: ...
def bubble_pressure(
    mix: Mixture, x: list[float], t: _Real, work: list[float], y: list[float]
) -> float: ...
def bubble_pressure_f32(
    mix: Mixture, x: list[float], t: float, work: list[float], y: list[float]
) -> float: ...
def dew_pressure(
    mix: Mixture, y: list[float], t: _Real, work: list[float], x: list[float]
) -> float: ...
def dew_pressure_f32(
    mix: Mixture, y: list[float], t: float, work: list[float], x: list[float]
) -> float: ...
def pt_flash(
    mix: Mixture,
    z: list[float],
    t: _Real,
    p: _Real,
    work: list[float],
    x: list[float],
    y: list[float],
) -> Flash: ...
def pt_flash_f32(
    mix: Mixture,
    z: list[float],
    t: float,
    p: float,
    work: list[float],
    x: list[float],
    y: list[float],
) -> Flash: ...
def ph_flash(
    mix: Mixture,
    z: list[float],
    coefficients: list[float],
    reference: list[float],
    p: _Real,
    target: _Real,
    t_min: _Real,
    t_max: _Real,
) -> EnergyFlash: ...
def ph_flash_f32(
    mix: Mixture,
    z: list[float],
    coefficients: list[float],
    reference: list[float],
    p: float,
    target: float,
    t_min: float,
    t_max: float,
) -> EnergyFlash: ...
def ps_flash(
    mix: Mixture,
    z: list[float],
    coefficients: list[float],
    reference: list[float],
    p: _Real,
    target: _Real,
    t_min: _Real,
    t_max: _Real,
) -> EnergyFlash: ...
def ps_flash_f32(
    mix: Mixture,
    z: list[float],
    coefficients: list[float],
    reference: list[float],
    p: float,
    target: float,
    t_min: float,
    t_max: float,
) -> EnergyFlash: ...
def critical_point(mix: Mixture, z: list[float]) -> CriticalPoint: ...
def critical_point_f32(mix: Mixture, z: list[float]) -> CriticalPoint: ...
def critical_point_from(
    mix: Mixture, z: list[float], t_guess: _Real, v_guess: _Real
) -> CriticalPoint: ...
def critical_point_from_f32(
    mix: Mixture, z: list[float], t_guess: float, v_guess: float
) -> CriticalPoint: ...
def phase_envelope(mix: Mixture, z: list[float], t: _Real, points: int) -> PhaseEnvelope: ...
def phase_envelope_f32(mix: Mixture, z: list[float], t: float, points: int) -> PhaseEnvelope: ...
def phase_envelope_with_options(
    mix: Mixture, z: list[float], t: _Real, branch: int, step: _Real, points: int
) -> PhaseEnvelope: ...
def phase_envelope_with_options_f32(
    mix: Mixture, z: list[float], t: float, branch: int, step: float, points: int
) -> PhaseEnvelope: ...
def full_phase_envelope(
    mix: Mixture, z: list[float], t: _Real, step: _Real, npoints: int
) -> FullPhaseEnvelope: ...
def full_phase_envelope_f32(
    mix: Mixture, z: list[float], t: float, step: float, npoints: int
) -> FullPhaseEnvelope: ...
@typing.overload
def alpha_derivs(
    form: int, f1: _Real, f2: _Real, f3: _Real, tc: _Real, t: _Real
) -> tuple[float, float, float]: ...
@typing.overload
def alpha_derivs(
    form: int,
    f1: _Real,
    f2: _Real,
    f3: _Real,
    tc: _Real | Measured,
    t: _Real | Measured,
) -> object: ...
@typing.overload
def alpha_derivs_f32(
    form: int, f1: float, f2: float, f3: float, tc: float, t: float
) -> tuple[float, float, float]: ...
@typing.overload
def alpha_derivs_f32(
    form: int,
    f1: float,
    f2: float,
    f3: float,
    tc: float | Measured,
    t: float | Measured,
) -> object: ...
@typing.overload
def pure_a_derivs(
    family: int, form: int, f1: _Real, f2: _Real, f3: _Real, comp: Component, t: _Real
) -> tuple[float, float, float]: ...
@typing.overload
def pure_a_derivs(
    family: int,
    form: int,
    f1: _Real,
    f2: _Real,
    f3: _Real,
    comp: MeasuredComponent,
    t: _Real | Measured,
) -> object: ...
@typing.overload
def pure_a_derivs_f32(
    family: int, form: int, f1: float, f2: float, f3: float, comp: Component, t: float
) -> tuple[float, float, float]: ...
@typing.overload
def pure_a_derivs_f32(
    family: int,
    form: int,
    f1: float,
    f2: float,
    f3: float,
    comp: MeasuredComponent,
    t: float | Measured,
) -> object: ...
@typing.overload
def pressure_alpha(
    family: int,
    form: int,
    f1: _Real,
    f2: _Real,
    f3: _Real,
    comp: Component,
    t: _Real,
    v: _Real,
) -> float: ...
@typing.overload
def pressure_alpha(
    family: int,
    form: int,
    f1: _Real,
    f2: _Real,
    f3: _Real,
    comp: MeasuredComponent,
    t: _Real | Measured,
    v: _Real | Measured,
) -> object: ...
@typing.overload
def pressure_alpha_f32(
    family: int,
    form: int,
    f1: float,
    f2: float,
    f3: float,
    comp: Component,
    t: float,
    v: float,
) -> float: ...
@typing.overload
def pressure_alpha_f32(
    family: int,
    form: int,
    f1: float,
    f2: float,
    f3: float,
    comp: MeasuredComponent,
    t: float | Measured,
    v: float | Measured,
) -> object: ...
@typing.overload
def z_alpha(
    family: int,
    form: int,
    f1: _Real,
    f2: _Real,
    f3: _Real,
    comp: Component,
    t: _Real,
    p: _Real,
    phase: int,
) -> float: ...
@typing.overload
def z_alpha(
    family: int,
    form: int,
    f1: _Real,
    f2: _Real,
    f3: _Real,
    comp: MeasuredComponent,
    t: _Real | Measured,
    p: _Real | Measured,
    phase: int,
) -> object: ...
@typing.overload
def z_alpha_f32(
    family: int,
    form: int,
    f1: float,
    f2: float,
    f3: float,
    comp: Component,
    t: float,
    p: float,
    phase: int,
) -> float: ...
@typing.overload
def z_alpha_f32(
    family: int,
    form: int,
    f1: float,
    f2: float,
    f3: float,
    comp: MeasuredComponent,
    t: float | Measured,
    p: float | Measured,
    phase: int,
) -> object: ...
@typing.overload
def ln_phi_alpha(
    family: int,
    form: int,
    f1: _Real,
    f2: _Real,
    f3: _Real,
    comp: Component,
    t: _Real,
    p: _Real,
    phase: int,
) -> tuple[float, float]: ...
@typing.overload
def ln_phi_alpha(
    family: int,
    form: int,
    f1: _Real,
    f2: _Real,
    f3: _Real,
    comp: MeasuredComponent,
    t: _Real | Measured,
    p: _Real | Measured,
    phase: int,
) -> object: ...
@typing.overload
def ln_phi_alpha_f32(
    family: int,
    form: int,
    f1: float,
    f2: float,
    f3: float,
    comp: Component,
    t: float,
    p: float,
    phase: int,
) -> tuple[float, float]: ...
@typing.overload
def ln_phi_alpha_f32(
    family: int,
    form: int,
    f1: float,
    f2: float,
    f3: float,
    comp: MeasuredComponent,
    t: float | Measured,
    p: float | Measured,
    phase: int,
) -> object: ...
def mixture_pressure_alpha(
    mix: Mixture, forms: list[float], x: list[float], t: _Real, v: _Real
) -> float: ...
def mixture_pressure_alpha_f32(
    mix: Mixture, forms: list[float], x: list[float], t: float, v: float
) -> float: ...
def mixture_z_alpha(
    mix: Mixture, forms: list[float], x: list[float], t: _Real, p: _Real, phase: int
) -> float: ...
def mixture_z_alpha_f32(
    mix: Mixture, forms: list[float], x: list[float], t: float, p: float, phase: int
) -> float: ...
def mixture_ln_phi_alpha(
    mix: Mixture, forms: list[float], x: list[float], t: _Real, p: _Real, phase: int
) -> tuple[float, ...]: ...
def mixture_ln_phi_alpha_f32(
    mix: Mixture, forms: list[float], x: list[float], t: float, p: float, phase: int
) -> tuple[float, ...]: ...
def ge_params(
    method: int,
    family: int,
    comps: list[Component],
    ka: list[float],
    kb: list[float],
    kc: list[float],
    x: list[float],
    t: _Real,
    ge: _Real,
    ln_gamma: list[float],
) -> tuple[float, float]: ...
def ge_params_f32(
    method: int,
    family: int,
    comps: list[Component],
    ka: list[float],
    kb: list[float],
    kc: list[float],
    x: list[float],
    t: float,
    ge: float,
    ln_gamma: list[float],
) -> tuple[float, float]: ...
def ge_ln_phi(
    method: int,
    family: int,
    comps: list[Component],
    ka: list[float],
    kb: list[float],
    kc: list[float],
    x: list[float],
    t: _Real,
    p: _Real,
    phase: int,
    ge: _Real,
    ln_gamma: list[float],
) -> tuple[float, ...]: ...
def ge_ln_phi_f32(
    method: int,
    family: int,
    comps: list[Component],
    ka: list[float],
    kb: list[float],
    kc: list[float],
    x: list[float],
    t: float,
    p: float,
    phase: int,
    ge: float,
    ln_gamma: list[float],
) -> tuple[float, ...]: ...
def kij_value(
    n: int, ka: list[float], kb: list[float], kc: list[float], i: int, j: int, t: _Real
) -> float: ...
def kij_value_f32(
    n: int, ka: list[float], kb: list[float], kc: list[float], i: int, j: int, t: float
) -> float: ...
def pt_flash_stable(
    mix: Mixture,
    z: list[float],
    t: _Real,
    p: _Real,
    work: list[float],
    x: list[float],
    y: list[float],
) -> Flash: ...
def pt_flash_stable_f32(
    mix: Mixture,
    z: list[float],
    t: float,
    p: float,
    work: list[float],
    x: list[float],
    y: list[float],
) -> Flash: ...
