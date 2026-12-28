<?php
// DO NOT EDIT. This file is written by tools/gen_php.py from the C headers.
// A thin layer: no calculation of its own.
declare(strict_types=1);

namespace RiceMath\CubicEos;

/** One static method for each wrapped function of the C library. */
final class Cubiceos
{
    public const OK = 0;
    public const INVALID_INPUT = 1;
    public const NO_VALUE = 2;
    public const NO_CONVERGENCE = 3;
    public const NULL_POINTER = 4;
    public const PANIC = 5;
    public const UNKNOWN_ERROR = 6;
    public const FAMILY_VAN_DER_WAALS = 0;
    public const FAMILY_SRK = 1;
    public const FAMILY_PR = 2;
    public const FAMILY_PR78 = 3;
    public const PHASE_LIQUID = 0;
    public const PHASE_VAPOR = 1;
    public const PHASE_STABLE = 2;
    public const MAX_COMPONENTS = 64;
    public const MIX_WORK = 3;
    public const GAS_CONSTANT = 8.31446261815324;
    public const FLASH_LIQUID = 0;
    public const FLASH_VAPOR = 1;
    public const FLASH_TWO_PHASE = 2;
    public const FLASH_SINGLE = 3;
    public const FLASH_UNKNOWN = -1;
    public const ENVELOPE_BUBBLE = 0;
    public const ENVELOPE_DEW = 1;
    public const ENVELOPE_MAX_POINTS = 1024;
    public const ENVELOPE_MAX_INCIPIENT = 8192;
    public const DETAIL_EXPECTED = 1;
    public const DETAIL_FOUND = 2;
    public const DETAIL_INDEX = 4;
    public const DETAIL_EXPECTED_VALUE = 8;
    public const DETAIL_FOUND_VALUE = 16;
    public const BAD_STD_DEV = 7;
    public const BAD_CORRELATION = 8;
    public const UNAVAILABLE = 9;
    public const NOTE_NEAR_LIMIT = 1;
    public const NOTE_UNAVAILABLE = 2;

    /** The C function and the PHP method of each wrapped function. */
    public const FUNCTIONS = [
        'rm_cubiceos_ln_phi' => 'lnPhi',
        'rm_cubiceos_ln_phi_f32' => 'lnPhiF32',
        'rm_cubiceos_residual_enthalpy' => 'residualEnthalpy',
        'rm_cubiceos_residual_enthalpy_f32' => 'residualEnthalpyF32',
        'rm_cubiceos_residual_entropy' => 'residualEntropy',
        'rm_cubiceos_residual_entropy_f32' => 'residualEntropyF32',
        'rm_cubiceos_residual_gibbs' => 'residualGibbs',
        'rm_cubiceos_residual_gibbs_f32' => 'residualGibbsF32',
        'rm_cubiceos_pressure' => 'pressure',
        'rm_cubiceos_pressure_f32' => 'pressureF32',
        'rm_cubiceos_phase_compositions' => 'phaseCompositions',
        'rm_cubiceos_phase_compositions_f32' => 'phaseCompositionsF32',
        'rm_cubiceos_tangent_plane_distance' => 'tangentPlaneDistance',
        'rm_cubiceos_tangent_plane_distance_f32' => 'tangentPlaneDistanceF32',
        'rm_cubiceos_stability_test' => 'stabilityTest',
        'rm_cubiceos_stability_test_f32' => 'stabilityTestF32',
        'rm_cubiceos_pt_flash' => 'ptFlash',
        'rm_cubiceos_pt_flash_f32' => 'ptFlashF32',
        'rm_cubiceos_pt_flash_stable' => 'ptFlashStable',
        'rm_cubiceos_pt_flash_stable_f32' => 'ptFlashStableF32',
        'rm_cubiceos_alpha_derivs' => 'alphaDerivs',
        'rm_cubiceos_alpha_derivs_f32' => 'alphaDerivsF32',
        'rm_cubiceos_pure_a_derivs' => 'pureADerivs',
        'rm_cubiceos_pure_a_derivs_f32' => 'pureADerivsF32',
        'rm_cubiceos_pressure_alpha' => 'pressureAlpha',
        'rm_cubiceos_pressure_alpha_f32' => 'pressureAlphaF32',
        'rm_cubiceos_z_alpha' => 'zAlpha',
        'rm_cubiceos_z_alpha_f32' => 'zAlphaF32',
        'rm_cubiceos_ln_phi_alpha' => 'lnPhiAlpha',
        'rm_cubiceos_ln_phi_alpha_f32' => 'lnPhiAlphaF32',
        'rm_cubiceos_mixture_pressure_alpha' => 'mixturePressureAlpha',
        'rm_cubiceos_mixture_pressure_alpha_f32' => 'mixturePressureAlphaF32',
        'rm_cubiceos_mixture_z_alpha' => 'mixtureZAlpha',
        'rm_cubiceos_mixture_z_alpha_f32' => 'mixtureZAlphaF32',
        'rm_cubiceos_mixture_ln_phi_alpha' => 'mixtureLnPhiAlpha',
        'rm_cubiceos_mixture_ln_phi_alpha_f32' => 'mixtureLnPhiAlphaF32',
        'rm_cubiceos_ge_ln_phi' => 'geLnPhi',
        'rm_cubiceos_ge_ln_phi_f32' => 'geLnPhiF32',
        'rm_cubiceos_kij_value' => 'kijValue',
        'rm_cubiceos_kij_value_f32' => 'kijValueF32',
        'rm_cubiceos_mixture_check' => 'mixtureCheck',
        'rm_cubiceos_mixture_check_f32' => 'mixtureCheckF32',
        'rm_cubiceos_mixture_params' => 'mixtureParams',
        'rm_cubiceos_mixture_params_f32' => 'mixtureParamsF32',
        'rm_cubiceos_reduced' => 'reduced',
        'rm_cubiceos_reduced_f32' => 'reducedF32',
        'rm_cubiceos_z_roots' => 'zRoots',
        'rm_cubiceos_z_roots_f32' => 'zRootsF32',
        'rm_cubiceos_z_phase' => 'zPhase',
        'rm_cubiceos_z_phase_f32' => 'zPhaseF32',
        'rm_cubiceos_rachford_rice' => 'rachfordRice',
        'rm_cubiceos_rachford_rice_f32' => 'rachfordRiceF32',
        'rm_cubiceos_omega_a' => 'omegaA',
        'rm_cubiceos_omega_a_f32' => 'omegaAF32',
        'rm_cubiceos_omega_b' => 'omegaB',
        'rm_cubiceos_omega_b_f32' => 'omegaBF32',
        'rm_cubiceos_m_factor' => 'mFactor',
        'rm_cubiceos_m_factor_f32' => 'mFactorF32',
        'rm_cubiceos_alpha' => 'alpha',
        'rm_cubiceos_alpha_f32' => 'alphaF32',
        'rm_cubiceos_pure_a' => 'pureA',
        'rm_cubiceos_pure_a_f32' => 'pureAF32',
        'rm_cubiceos_pure_da_dt' => 'pureDaDt',
        'rm_cubiceos_pure_da_dt_f32' => 'pureDaDtF32',
        'rm_cubiceos_pure_b' => 'pureB',
        'rm_cubiceos_pure_b_f32' => 'pureBF32',
        'rm_cubiceos_wilson_k' => 'wilsonK',
        'rm_cubiceos_wilson_k_f32' => 'wilsonKF32',
        'rm_cubiceos_wilson_ln_k' => 'wilsonLnK',
        'rm_cubiceos_wilson_ln_k_f32' => 'wilsonLnKF32',
        'rm_cubiceos_wilson_pressure' => 'wilsonPressure',
        'rm_cubiceos_wilson_pressure_f32' => 'wilsonPressureF32',
        'rm_cubiceos_translated_volume' => 'translatedVolume',
        'rm_cubiceos_translated_volume_f32' => 'translatedVolumeF32',
        'rm_cubiceos_ln_phi_shift' => 'lnPhiShift',
        'rm_cubiceos_ln_phi_shift_f32' => 'lnPhiShiftF32',
        'rm_cubiceos_mixture_d2a_dt2' => 'mixtureD2aDt2',
        'rm_cubiceos_mixture_d2a_dt2_f32' => 'mixtureD2aDt2F32',
        'rm_cubiceos_wilson_bubble_pressure' => 'wilsonBubblePressure',
        'rm_cubiceos_wilson_bubble_pressure_f32' => 'wilsonBubblePressureF32',
        'rm_cubiceos_wilson_dew_pressure' => 'wilsonDewPressure',
        'rm_cubiceos_wilson_dew_pressure_f32' => 'wilsonDewPressureF32',
        'rm_cubiceos_wilson_bubble_temperature' => 'wilsonBubbleTemperature',
        'rm_cubiceos_wilson_bubble_temperature_f32' => 'wilsonBubbleTemperatureF32',
        'rm_cubiceos_wilson_dew_temperature' => 'wilsonDewTemperature',
        'rm_cubiceos_wilson_dew_temperature_f32' => 'wilsonDewTemperatureF32',
        'rm_cubiceos_wilson_vapor_fraction' => 'wilsonVaporFraction',
        'rm_cubiceos_wilson_vapor_fraction_f32' => 'wilsonVaporFractionF32',
        'rm_cubiceos_wilson_flash' => 'wilsonFlash',
        'rm_cubiceos_wilson_flash_f32' => 'wilsonFlashF32',
        'rm_cubiceos_saturation_pressure' => 'saturationPressure',
        'rm_cubiceos_saturation_pressure_f32' => 'saturationPressureF32',
        'rm_cubiceos_saturation_z' => 'saturationZ',
        'rm_cubiceos_saturation_z_f32' => 'saturationZF32',
        'rm_cubiceos_saturation_temperature' => 'saturationTemperature',
        'rm_cubiceos_saturation_temperature_f32' => 'saturationTemperatureF32',
        'rm_cubiceos_bubble_pressure' => 'bubblePressure',
        'rm_cubiceos_bubble_pressure_f32' => 'bubblePressureF32',
        'rm_cubiceos_dew_pressure' => 'dewPressure',
        'rm_cubiceos_dew_pressure_f32' => 'dewPressureF32',
        'rm_cubiceos_critical_point' => 'criticalPoint',
        'rm_cubiceos_critical_point_f32' => 'criticalPointF32',
        'rm_cubiceos_critical_point_from' => 'criticalPointFrom',
        'rm_cubiceos_critical_point_from_f32' => 'criticalPointFromF32',
        'rm_cubiceos_version' => 'version',
        'rm_cubiceos_m_factor_propagate' => 'mFactorPropagate',
        'rm_cubiceos_m_factor_propagate_f32' => 'mFactorPropagateF32',
        'rm_cubiceos_alpha_propagate' => 'alphaPropagate',
        'rm_cubiceos_alpha_propagate_f32' => 'alphaPropagateF32',
        'rm_cubiceos_pure_a_propagate' => 'pureAPropagate',
        'rm_cubiceos_pure_a_propagate_f32' => 'pureAPropagateF32',
        'rm_cubiceos_pure_da_dt_propagate' => 'pureDaDtPropagate',
        'rm_cubiceos_pure_da_dt_propagate_f32' => 'pureDaDtPropagateF32',
        'rm_cubiceos_pure_b_propagate' => 'pureBPropagate',
        'rm_cubiceos_pure_b_propagate_f32' => 'pureBPropagateF32',
        'rm_cubiceos_wilson_k_propagate' => 'wilsonKPropagate',
        'rm_cubiceos_wilson_k_propagate_f32' => 'wilsonKPropagateF32',
        'rm_cubiceos_wilson_ln_k_propagate' => 'wilsonLnKPropagate',
        'rm_cubiceos_wilson_ln_k_propagate_f32' => 'wilsonLnKPropagateF32',
        'rm_cubiceos_wilson_pressure_propagate' => 'wilsonPressurePropagate',
        'rm_cubiceos_wilson_pressure_propagate_f32' => 'wilsonPressurePropagateF32',
        'rm_cubiceos_ln_phi_shift_propagate' => 'lnPhiShiftPropagate',
        'rm_cubiceos_ln_phi_shift_propagate_f32' => 'lnPhiShiftPropagateF32',
        'rm_cubiceos_z_roots_propagate' => 'zRootsPropagate',
        'rm_cubiceos_z_roots_propagate_f32' => 'zRootsPropagateF32',
        'rm_cubiceos_z_phase_propagate' => 'zPhasePropagate',
        'rm_cubiceos_z_phase_propagate_f32' => 'zPhasePropagateF32',
        'rm_cubiceos_alpha_derivs_propagate' => 'alphaDerivsPropagate',
        'rm_cubiceos_alpha_derivs_propagate_f32' => 'alphaDerivsPropagateF32',
        'rm_cubiceos_pure_a_derivs_propagate' => 'pureADerivsPropagate',
        'rm_cubiceos_pure_a_derivs_propagate_f32' => 'pureADerivsPropagateF32',
        'rm_cubiceos_pressure_alpha_propagate' => 'pressureAlphaPropagate',
        'rm_cubiceos_pressure_alpha_propagate_f32' => 'pressureAlphaPropagateF32',
        'rm_cubiceos_z_alpha_propagate' => 'zAlphaPropagate',
        'rm_cubiceos_z_alpha_propagate_f32' => 'zAlphaPropagateF32',
        'rm_cubiceos_ln_phi_alpha_propagate' => 'lnPhiAlphaPropagate',
        'rm_cubiceos_ln_phi_alpha_propagate_f32' => 'lnPhiAlphaPropagateF32',
        'rm_cubiceos_saturation_pressure_propagate' => 'saturationPressurePropagate',
        'rm_cubiceos_saturation_pressure_propagate_f32' => 'saturationPressurePropagateF32',
        'rm_cubiceos_saturation_z_propagate' => 'saturationZPropagate',
        'rm_cubiceos_saturation_z_propagate_f32' => 'saturationZPropagateF32',
        'rm_cubiceos_saturation_temperature_propagate' => 'saturationTemperaturePropagate',
        'rm_cubiceos_saturation_temperature_propagate_f32' => 'saturationTemperaturePropagateF32',
        'rm_cubiceos_m_factor_u' => 'mFactorMeasured',
        'rm_cubiceos_m_factor_f32_u' => 'mFactorF32Measured',
        'rm_cubiceos_alpha_u' => 'alphaMeasured',
        'rm_cubiceos_alpha_f32_u' => 'alphaF32Measured',
        'rm_cubiceos_pure_a_u' => 'pureAMeasured',
        'rm_cubiceos_pure_a_f32_u' => 'pureAF32Measured',
        'rm_cubiceos_pure_da_dt_u' => 'pureDaDtMeasured',
        'rm_cubiceos_pure_da_dt_f32_u' => 'pureDaDtF32Measured',
        'rm_cubiceos_pure_b_u' => 'pureBMeasured',
        'rm_cubiceos_pure_b_f32_u' => 'pureBF32Measured',
        'rm_cubiceos_wilson_k_u' => 'wilsonKMeasured',
        'rm_cubiceos_wilson_k_f32_u' => 'wilsonKF32Measured',
        'rm_cubiceos_wilson_ln_k_u' => 'wilsonLnKMeasured',
        'rm_cubiceos_wilson_ln_k_f32_u' => 'wilsonLnKF32Measured',
        'rm_cubiceos_wilson_pressure_u' => 'wilsonPressureMeasured',
        'rm_cubiceos_wilson_pressure_f32_u' => 'wilsonPressureF32Measured',
        'rm_cubiceos_ln_phi_shift_u' => 'lnPhiShiftMeasured',
        'rm_cubiceos_ln_phi_shift_f32_u' => 'lnPhiShiftF32Measured',
        'rm_cubiceos_z_roots_u' => 'zRootsMeasured',
        'rm_cubiceos_z_roots_f32_u' => 'zRootsF32Measured',
        'rm_cubiceos_z_phase_u' => 'zPhaseMeasured',
        'rm_cubiceos_z_phase_f32_u' => 'zPhaseF32Measured',
        'rm_cubiceos_alpha_derivs_u' => 'alphaDerivsMeasured',
        'rm_cubiceos_alpha_derivs_f32_u' => 'alphaDerivsF32Measured',
        'rm_cubiceos_pure_a_derivs_u' => 'pureADerivsMeasured',
        'rm_cubiceos_pure_a_derivs_f32_u' => 'pureADerivsF32Measured',
        'rm_cubiceos_pressure_alpha_u' => 'pressureAlphaMeasured',
        'rm_cubiceos_pressure_alpha_f32_u' => 'pressureAlphaF32Measured',
        'rm_cubiceos_z_alpha_u' => 'zAlphaMeasured',
        'rm_cubiceos_z_alpha_f32_u' => 'zAlphaF32Measured',
        'rm_cubiceos_ln_phi_alpha_u' => 'lnPhiAlphaMeasured',
        'rm_cubiceos_ln_phi_alpha_f32_u' => 'lnPhiAlphaF32Measured',
        'rm_cubiceos_saturation_pressure_u' => 'saturationPressureMeasured',
        'rm_cubiceos_saturation_pressure_f32_u' => 'saturationPressureF32Measured',
        'rm_cubiceos_saturation_z_u' => 'saturationZMeasured',
        'rm_cubiceos_saturation_z_f32_u' => 'saturationZF32Measured',
        'rm_cubiceos_saturation_temperature_u' => 'saturationTemperatureMeasured',
        'rm_cubiceos_saturation_temperature_f32_u' => 'saturationTemperatureF32Measured',
        'rm_cubiceos_note_text' => 'noteText',
    ];

    /** The call description of each wrapped function. */
    private const SPECS = [
        'rm_cubiceos_ln_phi' => ['fn' => 'rm_cubiceos_ln_phi', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['reals', 'double', 'x'], ['len'], ['real'], ['real'], ['real'], ['outr', 'double', 'out', 'n'], ['len'], ['detail']]],
        'rm_cubiceos_ln_phi_f32' => ['fn' => 'rm_cubiceos_ln_phi_f32', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['reals', 'float', 'x'], ['len'], ['real'], ['real'], ['real'], ['outr', 'float', 'out', 'n'], ['len'], ['detail']]],
        'rm_cubiceos_residual_enthalpy' => ['fn' => 'rm_cubiceos_residual_enthalpy', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['reals', 'double', 'x'], ['len'], ['real'], ['real'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_residual_enthalpy_f32' => ['fn' => 'rm_cubiceos_residual_enthalpy_f32', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['reals', 'float', 'x'], ['len'], ['real'], ['real'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_residual_entropy' => ['fn' => 'rm_cubiceos_residual_entropy', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['reals', 'double', 'x'], ['len'], ['real'], ['real'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_residual_entropy_f32' => ['fn' => 'rm_cubiceos_residual_entropy_f32', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['reals', 'float', 'x'], ['len'], ['real'], ['real'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_residual_gibbs' => ['fn' => 'rm_cubiceos_residual_gibbs', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['reals', 'double', 'x'], ['len'], ['real'], ['real'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_residual_gibbs_f32' => ['fn' => 'rm_cubiceos_residual_gibbs_f32', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['reals', 'float', 'x'], ['len'], ['real'], ['real'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_pressure' => ['fn' => 'rm_cubiceos_pressure', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['reals', 'double', 'x'], ['len'], ['real'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_pressure_f32' => ['fn' => 'rm_cubiceos_pressure_f32', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['reals', 'float', 'x'], ['len'], ['real'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_phase_compositions' => ['fn' => 'rm_cubiceos_phase_compositions', 'ret' => 'code', 'k' => 1, 'args' => [['reals', 'double', 'z'], ['len'], ['reals', 'double', 'k'], ['len'], ['real'], ['outr', 'double', 'x', 'n'], ['outr', 'double', 'y', 'n'], ['len'], ['detail']]],
        'rm_cubiceos_phase_compositions_f32' => ['fn' => 'rm_cubiceos_phase_compositions_f32', 'ret' => 'code', 'k' => 1, 'args' => [['reals', 'float', 'z'], ['len'], ['reals', 'float', 'k'], ['len'], ['real'], ['outr', 'float', 'x', 'n'], ['outr', 'float', 'y', 'n'], ['len'], ['detail']]],
        'rm_cubiceos_tangent_plane_distance' => ['fn' => 'rm_cubiceos_tangent_plane_distance', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['reals', 'double', 'z'], ['len'], ['reals', 'double', 'w'], ['len'], ['real'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_tangent_plane_distance_f32' => ['fn' => 'rm_cubiceos_tangent_plane_distance_f32', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['reals', 'float', 'z'], ['len'], ['reals', 'float', 'w'], ['len'], ['real'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_stability_test' => ['fn' => 'rm_cubiceos_stability_test', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['reals', 'double', 'z'], ['len'], ['real'], ['real'], ['outr', 'double', 'out', 'n'], ['len'], ['out1', 'double', 'tm', 1], ['detail']]],
        'rm_cubiceos_stability_test_f32' => ['fn' => 'rm_cubiceos_stability_test_f32', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['reals', 'float', 'z'], ['len'], ['real'], ['real'], ['outr', 'float', 'out', 'n'], ['len'], ['out1', 'float', 'tm', 1], ['detail']]],
        'rm_cubiceos_pt_flash' => ['fn' => 'rm_cubiceos_pt_flash', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['reals', 'double', 'z'], ['len'], ['real'], ['real'], ['outr', 'double', 'x', 'n'], ['outr', 'double', 'y', 'n'], ['len'], ['outs', 'rm_cubiceos_flash', 'out', [['v', 'real'], ['z_liquid', 'real'], ['z_vapor', 'real'], ['phase', 'int'], ['iterations', 'int']]], ['detail']]],
        'rm_cubiceos_pt_flash_f32' => ['fn' => 'rm_cubiceos_pt_flash_f32', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['reals', 'float', 'z'], ['len'], ['real'], ['real'], ['outr', 'float', 'x', 'n'], ['outr', 'float', 'y', 'n'], ['len'], ['outs', 'rm_cubiceos_flash_f32', 'out', [['v', 'real'], ['z_liquid', 'real'], ['z_vapor', 'real'], ['phase', 'int'], ['iterations', 'int']]], ['detail']]],
        'rm_cubiceos_pt_flash_stable' => ['fn' => 'rm_cubiceos_pt_flash_stable', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['reals', 'double', 'z'], ['len'], ['real'], ['real'], ['outr', 'double', 'x', 'n'], ['outr', 'double', 'y', 'n'], ['len'], ['outs', 'rm_cubiceos_flash', 'out', [['v', 'real'], ['z_liquid', 'real'], ['z_vapor', 'real'], ['phase', 'int'], ['iterations', 'int']]], ['detail']]],
        'rm_cubiceos_pt_flash_stable_f32' => ['fn' => 'rm_cubiceos_pt_flash_stable_f32', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['reals', 'float', 'z'], ['len'], ['real'], ['real'], ['outr', 'float', 'x', 'n'], ['outr', 'float', 'y', 'n'], ['len'], ['outs', 'rm_cubiceos_flash_f32', 'out', [['v', 'real'], ['z_liquid', 'real'], ['z_vapor', 'real'], ['phase', 'int'], ['iterations', 'int']]], ['detail']]],
        'rm_cubiceos_alpha_derivs' => ['fn' => 'rm_cubiceos_alpha_derivs', 'ret' => 'code', 'k' => 3, 'args' => [['int'], ['real'], ['real'], ['real'], ['real'], ['real'], ['out1', 'double', 'out', 3], ['detail']]],
        'rm_cubiceos_alpha_derivs_f32' => ['fn' => 'rm_cubiceos_alpha_derivs_f32', 'ret' => 'code', 'k' => 3, 'args' => [['int'], ['real'], ['real'], ['real'], ['real'], ['real'], ['out1', 'float', 'out', 3], ['detail']]],
        'rm_cubiceos_pure_a_derivs' => ['fn' => 'rm_cubiceos_pure_a_derivs', 'ret' => 'code', 'k' => 3, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['comp', 'rm_cubiceos_component'], ['real'], ['out1', 'double', 'out', 3], ['detail']]],
        'rm_cubiceos_pure_a_derivs_f32' => ['fn' => 'rm_cubiceos_pure_a_derivs_f32', 'ret' => 'code', 'k' => 3, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['comp', 'rm_cubiceos_component_f32'], ['real'], ['out1', 'float', 'out', 3], ['detail']]],
        'rm_cubiceos_pressure_alpha' => ['fn' => 'rm_cubiceos_pressure_alpha', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['comp', 'rm_cubiceos_component'], ['real'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_pressure_alpha_f32' => ['fn' => 'rm_cubiceos_pressure_alpha_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['comp', 'rm_cubiceos_component_f32'], ['real'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_z_alpha' => ['fn' => 'rm_cubiceos_z_alpha', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['comp', 'rm_cubiceos_component'], ['real'], ['real'], ['int'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_z_alpha_f32' => ['fn' => 'rm_cubiceos_z_alpha_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['comp', 'rm_cubiceos_component_f32'], ['real'], ['real'], ['int'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_ln_phi_alpha' => ['fn' => 'rm_cubiceos_ln_phi_alpha', 'ret' => 'code', 'k' => 2, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['comp', 'rm_cubiceos_component'], ['real'], ['real'], ['int'], ['out1', 'double', 'out', 2], ['detail']]],
        'rm_cubiceos_ln_phi_alpha_f32' => ['fn' => 'rm_cubiceos_ln_phi_alpha_f32', 'ret' => 'code', 'k' => 2, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['comp', 'rm_cubiceos_component_f32'], ['real'], ['real'], ['int'], ['out1', 'float', 'out', 2], ['detail']]],
        'rm_cubiceos_mixture_pressure_alpha' => ['fn' => 'rm_cubiceos_mixture_pressure_alpha', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['reals', 'double', 'forms'], ['len'], ['reals', 'double', 'x'], ['len'], ['real'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_mixture_pressure_alpha_f32' => ['fn' => 'rm_cubiceos_mixture_pressure_alpha_f32', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['reals', 'float', 'forms'], ['len'], ['reals', 'float', 'x'], ['len'], ['real'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_mixture_z_alpha' => ['fn' => 'rm_cubiceos_mixture_z_alpha', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['reals', 'double', 'forms'], ['len'], ['reals', 'double', 'x'], ['len'], ['real'], ['real'], ['int'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_mixture_z_alpha_f32' => ['fn' => 'rm_cubiceos_mixture_z_alpha_f32', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['reals', 'float', 'forms'], ['len'], ['reals', 'float', 'x'], ['len'], ['real'], ['real'], ['int'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_mixture_ln_phi_alpha' => ['fn' => 'rm_cubiceos_mixture_ln_phi_alpha', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['reals', 'double', 'forms'], ['len'], ['reals', 'double', 'x'], ['len'], ['real'], ['real'], ['int'], ['outr', 'double', 'out', 'n+1'], ['len'], ['detail']]],
        'rm_cubiceos_mixture_ln_phi_alpha_f32' => ['fn' => 'rm_cubiceos_mixture_ln_phi_alpha_f32', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['reals', 'float', 'forms'], ['len'], ['reals', 'float', 'x'], ['len'], ['real'], ['real'], ['int'], ['outr', 'float', 'out', 'n+1'], ['len'], ['detail']]],
        'rm_cubiceos_ge_ln_phi' => ['fn' => 'rm_cubiceos_ge_ln_phi', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['int'], ['comps', 'rm_cubiceos_component', 'comps'], ['len'], ['reals', 'double', 'ka'], ['reals', 'double', 'kb'], ['reals', 'double', 'kc'], ['len'], ['reals', 'double', 'x'], ['len'], ['real'], ['real'], ['int'], ['real'], ['reals', 'double', 'ln_gamma'], ['len'], ['outr', 'double', 'out', 'n+1'], ['len'], ['detail']]],
        'rm_cubiceos_ge_ln_phi_f32' => ['fn' => 'rm_cubiceos_ge_ln_phi_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['int'], ['comps', 'rm_cubiceos_component_f32', 'comps'], ['len'], ['reals', 'float', 'ka'], ['reals', 'float', 'kb'], ['reals', 'float', 'kc'], ['len'], ['reals', 'float', 'x'], ['len'], ['real'], ['real'], ['int'], ['real'], ['reals', 'float', 'ln_gamma'], ['len'], ['outr', 'float', 'out', 'n+1'], ['len'], ['detail']]],
        'rm_cubiceos_kij_value' => ['fn' => 'rm_cubiceos_kij_value', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['reals', 'double', 'ka'], ['reals', 'double', 'kb'], ['reals', 'double', 'kc'], ['len'], ['int'], ['int'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_kij_value_f32' => ['fn' => 'rm_cubiceos_kij_value_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['reals', 'float', 'ka'], ['reals', 'float', 'kb'], ['reals', 'float', 'kc'], ['len'], ['int'], ['int'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_mixture_check' => ['fn' => 'rm_cubiceos_mixture_check', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['detail']]],
        'rm_cubiceos_mixture_check_f32' => ['fn' => 'rm_cubiceos_mixture_check_f32', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['detail']]],
        'rm_cubiceos_mixture_params' => ['fn' => 'rm_cubiceos_mixture_params', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['reals', 'double', 'x'], ['len'], ['real'], ['outr', 'double', 'work', '3n'], ['len'], ['outs', 'rm_cubiceos_mix_params', 'out', [['a', 'real'], ['b', 'real'], ['da_dt', 'real']]], ['detail']]],
        'rm_cubiceos_mixture_params_f32' => ['fn' => 'rm_cubiceos_mixture_params_f32', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['reals', 'float', 'x'], ['len'], ['real'], ['outr', 'float', 'work', '3n'], ['len'], ['outs', 'rm_cubiceos_mix_params_f32', 'out', [['a', 'real'], ['b', 'real'], ['da_dt', 'real']]], ['detail']]],
        'rm_cubiceos_reduced' => ['fn' => 'rm_cubiceos_reduced', 'ret' => 'code', 'k' => 1, 'args' => [['sin', 'rm_cubiceos_mix_params', 'params', [['a', 'real'], ['b', 'real'], ['da_dt', 'real']]], ['real'], ['real'], ['outs', 'rm_cubiceos_reduced_values', 'out', [['a', 'real'], ['b', 'real']]], ['detail']]],
        'rm_cubiceos_reduced_f32' => ['fn' => 'rm_cubiceos_reduced_f32', 'ret' => 'code', 'k' => 1, 'args' => [['sin', 'rm_cubiceos_mix_params_f32', 'params', [['a', 'real'], ['b', 'real'], ['da_dt', 'real']]], ['real'], ['real'], ['outs', 'rm_cubiceos_reduced_values_f32', 'out', [['a', 'real'], ['b', 'real']]], ['detail']]],
        'rm_cubiceos_z_roots' => ['fn' => 'rm_cubiceos_z_roots', 'ret' => 'code', 'k' => 3, 'args' => [['int'], ['real'], ['real'], ['outs', 'rm_cubiceos_roots', 'out', [['count', 'int'], ['z', 'real:3']]], ['detail']]],
        'rm_cubiceos_z_roots_f32' => ['fn' => 'rm_cubiceos_z_roots_f32', 'ret' => 'code', 'k' => 3, 'args' => [['int'], ['real'], ['real'], ['outs', 'rm_cubiceos_roots_f32', 'out', [['count', 'int'], ['z', 'real:3']]], ['detail']]],
        'rm_cubiceos_z_phase' => ['fn' => 'rm_cubiceos_z_phase', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['real'], ['real'], ['int'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_z_phase_f32' => ['fn' => 'rm_cubiceos_z_phase_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['real'], ['real'], ['int'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_rachford_rice' => ['fn' => 'rm_cubiceos_rachford_rice', 'ret' => 'code', 'k' => 1, 'args' => [['reals', 'double', 'z'], ['len'], ['reals', 'double', 'k'], ['len'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_rachford_rice_f32' => ['fn' => 'rm_cubiceos_rachford_rice_f32', 'ret' => 'code', 'k' => 1, 'args' => [['reals', 'float', 'z'], ['len'], ['reals', 'float', 'k'], ['len'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_omega_a' => ['fn' => 'rm_cubiceos_omega_a', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_omega_a_f32' => ['fn' => 'rm_cubiceos_omega_a_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_omega_b' => ['fn' => 'rm_cubiceos_omega_b', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_omega_b_f32' => ['fn' => 'rm_cubiceos_omega_b_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_m_factor' => ['fn' => 'rm_cubiceos_m_factor', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_m_factor_f32' => ['fn' => 'rm_cubiceos_m_factor_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_alpha' => ['fn' => 'rm_cubiceos_alpha', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['real'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_alpha_f32' => ['fn' => 'rm_cubiceos_alpha_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['real'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_pure_a' => ['fn' => 'rm_cubiceos_pure_a', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['comp', 'rm_cubiceos_component'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_pure_a_f32' => ['fn' => 'rm_cubiceos_pure_a_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['comp', 'rm_cubiceos_component_f32'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_pure_da_dt' => ['fn' => 'rm_cubiceos_pure_da_dt', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['comp', 'rm_cubiceos_component'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_pure_da_dt_f32' => ['fn' => 'rm_cubiceos_pure_da_dt_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['comp', 'rm_cubiceos_component_f32'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_pure_b' => ['fn' => 'rm_cubiceos_pure_b', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['comp', 'rm_cubiceos_component'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_pure_b_f32' => ['fn' => 'rm_cubiceos_pure_b_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['comp', 'rm_cubiceos_component_f32'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_k' => ['fn' => 'rm_cubiceos_wilson_k', 'ret' => 'code', 'k' => 1, 'args' => [['comp', 'rm_cubiceos_component'], ['real'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_k_f32' => ['fn' => 'rm_cubiceos_wilson_k_f32', 'ret' => 'code', 'k' => 1, 'args' => [['comp', 'rm_cubiceos_component_f32'], ['real'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_ln_k' => ['fn' => 'rm_cubiceos_wilson_ln_k', 'ret' => 'code', 'k' => 1, 'args' => [['comp', 'rm_cubiceos_component'], ['real'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_ln_k_f32' => ['fn' => 'rm_cubiceos_wilson_ln_k_f32', 'ret' => 'code', 'k' => 1, 'args' => [['comp', 'rm_cubiceos_component_f32'], ['real'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_pressure' => ['fn' => 'rm_cubiceos_wilson_pressure', 'ret' => 'code', 'k' => 1, 'args' => [['comp', 'rm_cubiceos_component'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_pressure_f32' => ['fn' => 'rm_cubiceos_wilson_pressure_f32', 'ret' => 'code', 'k' => 1, 'args' => [['comp', 'rm_cubiceos_component_f32'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_translated_volume' => ['fn' => 'rm_cubiceos_translated_volume', 'ret' => 'code', 'k' => 1, 'args' => [['reals', 'double', 'x'], ['len'], ['reals', 'double', 'c'], ['len'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_translated_volume_f32' => ['fn' => 'rm_cubiceos_translated_volume_f32', 'ret' => 'code', 'k' => 1, 'args' => [['reals', 'float', 'x'], ['len'], ['reals', 'float', 'c'], ['len'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_ln_phi_shift' => ['fn' => 'rm_cubiceos_ln_phi_shift', 'ret' => 'code', 'k' => 1, 'args' => [['real'], ['real'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_ln_phi_shift_f32' => ['fn' => 'rm_cubiceos_ln_phi_shift_f32', 'ret' => 'code', 'k' => 1, 'args' => [['real'], ['real'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_mixture_d2a_dt2' => ['fn' => 'rm_cubiceos_mixture_d2a_dt2', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['reals', 'double', 'x'], ['len'], ['real'], ['outr', 'double', 'work', '3n'], ['len'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_mixture_d2a_dt2_f32' => ['fn' => 'rm_cubiceos_mixture_d2a_dt2_f32', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['reals', 'float', 'x'], ['len'], ['real'], ['outr', 'float', 'work', '3n'], ['len'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_bubble_pressure' => ['fn' => 'rm_cubiceos_wilson_bubble_pressure', 'ret' => 'code', 'k' => 1, 'args' => [['comps', 'rm_cubiceos_component', 'comps'], ['len'], ['reals', 'double', 'x'], ['len'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_bubble_pressure_f32' => ['fn' => 'rm_cubiceos_wilson_bubble_pressure_f32', 'ret' => 'code', 'k' => 1, 'args' => [['comps', 'rm_cubiceos_component_f32', 'comps'], ['len'], ['reals', 'float', 'x'], ['len'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_dew_pressure' => ['fn' => 'rm_cubiceos_wilson_dew_pressure', 'ret' => 'code', 'k' => 1, 'args' => [['comps', 'rm_cubiceos_component', 'comps'], ['len'], ['reals', 'double', 'y'], ['len'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_dew_pressure_f32' => ['fn' => 'rm_cubiceos_wilson_dew_pressure_f32', 'ret' => 'code', 'k' => 1, 'args' => [['comps', 'rm_cubiceos_component_f32', 'comps'], ['len'], ['reals', 'float', 'y'], ['len'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_bubble_temperature' => ['fn' => 'rm_cubiceos_wilson_bubble_temperature', 'ret' => 'code', 'k' => 1, 'args' => [['comps', 'rm_cubiceos_component', 'comps'], ['len'], ['reals', 'double', 'x'], ['len'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_bubble_temperature_f32' => ['fn' => 'rm_cubiceos_wilson_bubble_temperature_f32', 'ret' => 'code', 'k' => 1, 'args' => [['comps', 'rm_cubiceos_component_f32', 'comps'], ['len'], ['reals', 'float', 'x'], ['len'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_dew_temperature' => ['fn' => 'rm_cubiceos_wilson_dew_temperature', 'ret' => 'code', 'k' => 1, 'args' => [['comps', 'rm_cubiceos_component', 'comps'], ['len'], ['reals', 'double', 'y'], ['len'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_dew_temperature_f32' => ['fn' => 'rm_cubiceos_wilson_dew_temperature_f32', 'ret' => 'code', 'k' => 1, 'args' => [['comps', 'rm_cubiceos_component_f32', 'comps'], ['len'], ['reals', 'float', 'y'], ['len'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_vapor_fraction' => ['fn' => 'rm_cubiceos_wilson_vapor_fraction', 'ret' => 'code', 'k' => 1, 'args' => [['comps', 'rm_cubiceos_component', 'comps'], ['len'], ['reals', 'double', 'z'], ['len'], ['real'], ['real'], ['outr', 'double', 'k', 'n'], ['len'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_vapor_fraction_f32' => ['fn' => 'rm_cubiceos_wilson_vapor_fraction_f32', 'ret' => 'code', 'k' => 1, 'args' => [['comps', 'rm_cubiceos_component_f32', 'comps'], ['len'], ['reals', 'float', 'z'], ['len'], ['real'], ['real'], ['outr', 'float', 'k', 'n'], ['len'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_flash' => ['fn' => 'rm_cubiceos_wilson_flash', 'ret' => 'code', 'k' => 1, 'args' => [['comps', 'rm_cubiceos_component', 'comps'], ['len'], ['reals', 'double', 'z'], ['len'], ['real'], ['real'], ['outr', 'double', 'k', 'n'], ['outr', 'double', 'x', 'n'], ['outr', 'double', 'y', 'n'], ['len'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_flash_f32' => ['fn' => 'rm_cubiceos_wilson_flash_f32', 'ret' => 'code', 'k' => 1, 'args' => [['comps', 'rm_cubiceos_component_f32', 'comps'], ['len'], ['reals', 'float', 'z'], ['len'], ['real'], ['real'], ['outr', 'float', 'k', 'n'], ['outr', 'float', 'x', 'n'], ['outr', 'float', 'y', 'n'], ['len'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_saturation_pressure' => ['fn' => 'rm_cubiceos_saturation_pressure', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['comp', 'rm_cubiceos_component'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_saturation_pressure_f32' => ['fn' => 'rm_cubiceos_saturation_pressure_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['comp', 'rm_cubiceos_component_f32'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_saturation_z' => ['fn' => 'rm_cubiceos_saturation_z', 'ret' => 'code', 'k' => 2, 'args' => [['int'], ['comp', 'rm_cubiceos_component'], ['real'], ['out1', 'double', 'out', 2], ['detail']]],
        'rm_cubiceos_saturation_z_f32' => ['fn' => 'rm_cubiceos_saturation_z_f32', 'ret' => 'code', 'k' => 2, 'args' => [['int'], ['comp', 'rm_cubiceos_component_f32'], ['real'], ['out1', 'float', 'out', 2], ['detail']]],
        'rm_cubiceos_saturation_temperature' => ['fn' => 'rm_cubiceos_saturation_temperature', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['comp', 'rm_cubiceos_component'], ['real'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_saturation_temperature_f32' => ['fn' => 'rm_cubiceos_saturation_temperature_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['comp', 'rm_cubiceos_component_f32'], ['real'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_bubble_pressure' => ['fn' => 'rm_cubiceos_bubble_pressure', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['reals', 'double', 'x'], ['len'], ['real'], ['outr', 'double', 'y', 'n'], ['len'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_bubble_pressure_f32' => ['fn' => 'rm_cubiceos_bubble_pressure_f32', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['reals', 'float', 'x'], ['len'], ['real'], ['outr', 'float', 'y', 'n'], ['len'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_dew_pressure' => ['fn' => 'rm_cubiceos_dew_pressure', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['reals', 'double', 'y'], ['len'], ['real'], ['outr', 'double', 'x', 'n'], ['len'], ['out1', 'double', 'out', 1], ['detail']]],
        'rm_cubiceos_dew_pressure_f32' => ['fn' => 'rm_cubiceos_dew_pressure_f32', 'ret' => 'code', 'k' => 1, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['reals', 'float', 'y'], ['len'], ['real'], ['outr', 'float', 'x', 'n'], ['len'], ['out1', 'float', 'out', 1], ['detail']]],
        'rm_cubiceos_critical_point' => ['fn' => 'rm_cubiceos_critical_point', 'ret' => 'code', 'k' => 3, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['reals', 'double', 'z'], ['len'], ['out1', 'double', 'out', 3], ['detail']]],
        'rm_cubiceos_critical_point_f32' => ['fn' => 'rm_cubiceos_critical_point_f32', 'ret' => 'code', 'k' => 3, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['reals', 'float', 'z'], ['len'], ['out1', 'float', 'out', 3], ['detail']]],
        'rm_cubiceos_critical_point_from' => ['fn' => 'rm_cubiceos_critical_point_from', 'ret' => 'code', 'k' => 3, 'args' => [['mixture', 'rm_cubiceos_mixture', 'rm_cubiceos_component', 'double'], ['reals', 'double', 'z'], ['len'], ['real'], ['real'], ['out1', 'double', 'out', 3], ['detail']]],
        'rm_cubiceos_critical_point_from_f32' => ['fn' => 'rm_cubiceos_critical_point_from_f32', 'ret' => 'code', 'k' => 3, 'args' => [['mixture', 'rm_cubiceos_mixture_f32', 'rm_cubiceos_component_f32', 'float'], ['reals', 'float', 'z'], ['len'], ['real'], ['real'], ['out1', 'float', 'out', 3], ['detail']]],
        'rm_cubiceos_version' => ['fn' => 'rm_cubiceos_version', 'ret' => 'string', 'k' => 1, 'args' => []],
        'rm_cubiceos_m_factor_propagate' => ['fn' => 'rm_cubiceos_m_factor_propagate', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_m_factor_propagate_f32' => ['fn' => 'rm_cubiceos_m_factor_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_alpha_propagate' => ['fn' => 'rm_cubiceos_alpha_propagate', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_alpha_propagate_f32' => ['fn' => 'rm_cubiceos_alpha_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_pure_a_propagate' => ['fn' => 'rm_cubiceos_pure_a_propagate', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_pure_a_propagate_f32' => ['fn' => 'rm_cubiceos_pure_a_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_pure_da_dt_propagate' => ['fn' => 'rm_cubiceos_pure_da_dt_propagate', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_pure_da_dt_propagate_f32' => ['fn' => 'rm_cubiceos_pure_da_dt_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_pure_b_propagate' => ['fn' => 'rm_cubiceos_pure_b_propagate', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_pure_b_propagate_f32' => ['fn' => 'rm_cubiceos_pure_b_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_wilson_k_propagate' => ['fn' => 'rm_cubiceos_wilson_k_propagate', 'ret' => 'code', 'k' => 1, 'args' => [['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_wilson_k_propagate_f32' => ['fn' => 'rm_cubiceos_wilson_k_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_wilson_ln_k_propagate' => ['fn' => 'rm_cubiceos_wilson_ln_k_propagate', 'ret' => 'code', 'k' => 1, 'args' => [['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_wilson_ln_k_propagate_f32' => ['fn' => 'rm_cubiceos_wilson_ln_k_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_wilson_pressure_propagate' => ['fn' => 'rm_cubiceos_wilson_pressure_propagate', 'ret' => 'code', 'k' => 1, 'args' => [['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_wilson_pressure_propagate_f32' => ['fn' => 'rm_cubiceos_wilson_pressure_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_ln_phi_shift_propagate' => ['fn' => 'rm_cubiceos_ln_phi_shift_propagate', 'ret' => 'code', 'k' => 1, 'args' => [['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_ln_phi_shift_propagate_f32' => ['fn' => 'rm_cubiceos_ln_phi_shift_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_z_roots_propagate' => ['fn' => 'rm_cubiceos_z_roots_propagate', 'ret' => 'code', 'k' => 3, 'args' => [['int'], ['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_z_roots_propagate_f32' => ['fn' => 'rm_cubiceos_z_roots_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_z_phase_propagate' => ['fn' => 'rm_cubiceos_z_phase_propagate', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['int'], ['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_z_phase_propagate_f32' => ['fn' => 'rm_cubiceos_z_phase_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['int'], ['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_alpha_derivs_propagate' => ['fn' => 'rm_cubiceos_alpha_derivs_propagate', 'ret' => 'code', 'k' => 3, 'args' => [['int'], ['real'], ['real'], ['real'], ['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_alpha_derivs_propagate_f32' => ['fn' => 'rm_cubiceos_alpha_derivs_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['real'], ['real'], ['real'], ['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_pure_a_derivs_propagate' => ['fn' => 'rm_cubiceos_pure_a_derivs_propagate', 'ret' => 'code', 'k' => 3, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_pure_a_derivs_propagate_f32' => ['fn' => 'rm_cubiceos_pure_a_derivs_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_pressure_alpha_propagate' => ['fn' => 'rm_cubiceos_pressure_alpha_propagate', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_pressure_alpha_propagate_f32' => ['fn' => 'rm_cubiceos_pressure_alpha_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_z_alpha_propagate' => ['fn' => 'rm_cubiceos_z_alpha_propagate', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['int'], ['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_z_alpha_propagate_f32' => ['fn' => 'rm_cubiceos_z_alpha_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['int'], ['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_ln_phi_alpha_propagate' => ['fn' => 'rm_cubiceos_ln_phi_alpha_propagate', 'ret' => 'code', 'k' => 2, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['int'], ['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_ln_phi_alpha_propagate_f32' => ['fn' => 'rm_cubiceos_ln_phi_alpha_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['int'], ['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_saturation_pressure_propagate' => ['fn' => 'rm_cubiceos_saturation_pressure_propagate', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_saturation_pressure_propagate_f32' => ['fn' => 'rm_cubiceos_saturation_pressure_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_saturation_z_propagate' => ['fn' => 'rm_cubiceos_saturation_z_propagate', 'ret' => 'code', 'k' => 2, 'args' => [['int'], ['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_saturation_z_propagate_f32' => ['fn' => 'rm_cubiceos_saturation_z_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_saturation_temperature_propagate' => ['fn' => 'rm_cubiceos_saturation_temperature_propagate', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['pvalue', 'double'], ['pstd', 'double'], ['pcorr', 'double'], ['pout', 'double', 'value'], ['pout', 'double', 'std'], ['pout', 'double', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_saturation_temperature_propagate_f32' => ['fn' => 'rm_cubiceos_saturation_temperature_propagate_f32', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['pvalue', 'float'], ['pstd', 'float'], ['pcorr', 'float'], ['pout', 'float', 'value'], ['pout', 'float', 'std'], ['pout', 'float', 'grad'], ['pnote'], ['detail']]],
        'rm_cubiceos_m_factor_u' => ['fn' => 'rm_cubiceos_m_factor_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['meas', 'rm_measured'], ['mout', 'rm_measured_out', 'out', 1], ['detail']]],
        'rm_cubiceos_m_factor_f32_u' => ['fn' => 'rm_cubiceos_m_factor_f32_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['meas', 'rm_measured_f32'], ['mout', 'rm_measured_out_f32', 'out', 1], ['detail']]],
        'rm_cubiceos_alpha_u' => ['fn' => 'rm_cubiceos_alpha_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['meas', 'rm_measured'], ['meas', 'rm_measured'], ['mout', 'rm_measured_out', 'out', 1], ['detail']]],
        'rm_cubiceos_alpha_f32_u' => ['fn' => 'rm_cubiceos_alpha_f32_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['meas', 'rm_measured_f32'], ['meas', 'rm_measured_f32'], ['mout', 'rm_measured_out_f32', 'out', 1], ['detail']]],
        'rm_cubiceos_pure_a_u' => ['fn' => 'rm_cubiceos_pure_a_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['mcomp', 'rm_cubiceos_component_u'], ['meas', 'rm_measured'], ['mout', 'rm_measured_out', 'out', 1], ['detail']]],
        'rm_cubiceos_pure_a_f32_u' => ['fn' => 'rm_cubiceos_pure_a_f32_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['mcomp', 'rm_cubiceos_component_f32_u'], ['meas', 'rm_measured_f32'], ['mout', 'rm_measured_out_f32', 'out', 1], ['detail']]],
        'rm_cubiceos_pure_da_dt_u' => ['fn' => 'rm_cubiceos_pure_da_dt_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['mcomp', 'rm_cubiceos_component_u'], ['meas', 'rm_measured'], ['mout', 'rm_measured_out', 'out', 1], ['detail']]],
        'rm_cubiceos_pure_da_dt_f32_u' => ['fn' => 'rm_cubiceos_pure_da_dt_f32_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['mcomp', 'rm_cubiceos_component_f32_u'], ['meas', 'rm_measured_f32'], ['mout', 'rm_measured_out_f32', 'out', 1], ['detail']]],
        'rm_cubiceos_pure_b_u' => ['fn' => 'rm_cubiceos_pure_b_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['mcomp', 'rm_cubiceos_component_u'], ['mout', 'rm_measured_out', 'out', 1], ['detail']]],
        'rm_cubiceos_pure_b_f32_u' => ['fn' => 'rm_cubiceos_pure_b_f32_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['mcomp', 'rm_cubiceos_component_f32_u'], ['mout', 'rm_measured_out_f32', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_k_u' => ['fn' => 'rm_cubiceos_wilson_k_u', 'ret' => 'code', 'k' => 1, 'args' => [['mcomp', 'rm_cubiceos_component_u'], ['meas', 'rm_measured'], ['meas', 'rm_measured'], ['mout', 'rm_measured_out', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_k_f32_u' => ['fn' => 'rm_cubiceos_wilson_k_f32_u', 'ret' => 'code', 'k' => 1, 'args' => [['mcomp', 'rm_cubiceos_component_f32_u'], ['meas', 'rm_measured_f32'], ['meas', 'rm_measured_f32'], ['mout', 'rm_measured_out_f32', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_ln_k_u' => ['fn' => 'rm_cubiceos_wilson_ln_k_u', 'ret' => 'code', 'k' => 1, 'args' => [['mcomp', 'rm_cubiceos_component_u'], ['meas', 'rm_measured'], ['meas', 'rm_measured'], ['mout', 'rm_measured_out', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_ln_k_f32_u' => ['fn' => 'rm_cubiceos_wilson_ln_k_f32_u', 'ret' => 'code', 'k' => 1, 'args' => [['mcomp', 'rm_cubiceos_component_f32_u'], ['meas', 'rm_measured_f32'], ['meas', 'rm_measured_f32'], ['mout', 'rm_measured_out_f32', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_pressure_u' => ['fn' => 'rm_cubiceos_wilson_pressure_u', 'ret' => 'code', 'k' => 1, 'args' => [['mcomp', 'rm_cubiceos_component_u'], ['meas', 'rm_measured'], ['mout', 'rm_measured_out', 'out', 1], ['detail']]],
        'rm_cubiceos_wilson_pressure_f32_u' => ['fn' => 'rm_cubiceos_wilson_pressure_f32_u', 'ret' => 'code', 'k' => 1, 'args' => [['mcomp', 'rm_cubiceos_component_f32_u'], ['meas', 'rm_measured_f32'], ['mout', 'rm_measured_out_f32', 'out', 1], ['detail']]],
        'rm_cubiceos_ln_phi_shift_u' => ['fn' => 'rm_cubiceos_ln_phi_shift_u', 'ret' => 'code', 'k' => 1, 'args' => [['meas', 'rm_measured'], ['meas', 'rm_measured'], ['meas', 'rm_measured'], ['mout', 'rm_measured_out', 'out', 1], ['detail']]],
        'rm_cubiceos_ln_phi_shift_f32_u' => ['fn' => 'rm_cubiceos_ln_phi_shift_f32_u', 'ret' => 'code', 'k' => 1, 'args' => [['meas', 'rm_measured_f32'], ['meas', 'rm_measured_f32'], ['meas', 'rm_measured_f32'], ['mout', 'rm_measured_out_f32', 'out', 1], ['detail']]],
        'rm_cubiceos_z_roots_u' => ['fn' => 'rm_cubiceos_z_roots_u', 'ret' => 'code', 'k' => 3, 'args' => [['int'], ['meas', 'rm_measured'], ['meas', 'rm_measured'], ['mout', 'rm_measured_out', 'out', 3], ['detail']]],
        'rm_cubiceos_z_roots_f32_u' => ['fn' => 'rm_cubiceos_z_roots_f32_u', 'ret' => 'code', 'k' => 3, 'args' => [['int'], ['meas', 'rm_measured_f32'], ['meas', 'rm_measured_f32'], ['mout', 'rm_measured_out_f32', 'out', 3], ['detail']]],
        'rm_cubiceos_z_phase_u' => ['fn' => 'rm_cubiceos_z_phase_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['meas', 'rm_measured'], ['meas', 'rm_measured'], ['int'], ['mout', 'rm_measured_out', 'out', 1], ['detail']]],
        'rm_cubiceos_z_phase_f32_u' => ['fn' => 'rm_cubiceos_z_phase_f32_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['meas', 'rm_measured_f32'], ['meas', 'rm_measured_f32'], ['int'], ['mout', 'rm_measured_out_f32', 'out', 1], ['detail']]],
        'rm_cubiceos_alpha_derivs_u' => ['fn' => 'rm_cubiceos_alpha_derivs_u', 'ret' => 'code', 'k' => 3, 'args' => [['int'], ['real'], ['real'], ['real'], ['meas', 'rm_measured'], ['meas', 'rm_measured'], ['mout', 'rm_measured_out', 'out', 3], ['detail']]],
        'rm_cubiceos_alpha_derivs_f32_u' => ['fn' => 'rm_cubiceos_alpha_derivs_f32_u', 'ret' => 'code', 'k' => 3, 'args' => [['int'], ['real'], ['real'], ['real'], ['meas', 'rm_measured_f32'], ['meas', 'rm_measured_f32'], ['mout', 'rm_measured_out_f32', 'out', 3], ['detail']]],
        'rm_cubiceos_pure_a_derivs_u' => ['fn' => 'rm_cubiceos_pure_a_derivs_u', 'ret' => 'code', 'k' => 3, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['mcomp', 'rm_cubiceos_component_u'], ['meas', 'rm_measured'], ['mout', 'rm_measured_out', 'out', 3], ['detail']]],
        'rm_cubiceos_pure_a_derivs_f32_u' => ['fn' => 'rm_cubiceos_pure_a_derivs_f32_u', 'ret' => 'code', 'k' => 3, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['mcomp', 'rm_cubiceos_component_f32_u'], ['meas', 'rm_measured_f32'], ['mout', 'rm_measured_out_f32', 'out', 3], ['detail']]],
        'rm_cubiceos_pressure_alpha_u' => ['fn' => 'rm_cubiceos_pressure_alpha_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['mcomp', 'rm_cubiceos_component_u'], ['meas', 'rm_measured'], ['meas', 'rm_measured'], ['mout', 'rm_measured_out', 'out', 1], ['detail']]],
        'rm_cubiceos_pressure_alpha_f32_u' => ['fn' => 'rm_cubiceos_pressure_alpha_f32_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['mcomp', 'rm_cubiceos_component_f32_u'], ['meas', 'rm_measured_f32'], ['meas', 'rm_measured_f32'], ['mout', 'rm_measured_out_f32', 'out', 1], ['detail']]],
        'rm_cubiceos_z_alpha_u' => ['fn' => 'rm_cubiceos_z_alpha_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['mcomp', 'rm_cubiceos_component_u'], ['meas', 'rm_measured'], ['meas', 'rm_measured'], ['int'], ['mout', 'rm_measured_out', 'out', 1], ['detail']]],
        'rm_cubiceos_z_alpha_f32_u' => ['fn' => 'rm_cubiceos_z_alpha_f32_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['mcomp', 'rm_cubiceos_component_f32_u'], ['meas', 'rm_measured_f32'], ['meas', 'rm_measured_f32'], ['int'], ['mout', 'rm_measured_out_f32', 'out', 1], ['detail']]],
        'rm_cubiceos_ln_phi_alpha_u' => ['fn' => 'rm_cubiceos_ln_phi_alpha_u', 'ret' => 'code', 'k' => 2, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['mcomp', 'rm_cubiceos_component_u'], ['meas', 'rm_measured'], ['meas', 'rm_measured'], ['int'], ['mout', 'rm_measured_out', 'out', 2], ['detail']]],
        'rm_cubiceos_ln_phi_alpha_f32_u' => ['fn' => 'rm_cubiceos_ln_phi_alpha_f32_u', 'ret' => 'code', 'k' => 2, 'args' => [['int'], ['int'], ['real'], ['real'], ['real'], ['mcomp', 'rm_cubiceos_component_f32_u'], ['meas', 'rm_measured_f32'], ['meas', 'rm_measured_f32'], ['int'], ['mout', 'rm_measured_out_f32', 'out', 2], ['detail']]],
        'rm_cubiceos_saturation_pressure_u' => ['fn' => 'rm_cubiceos_saturation_pressure_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['mcomp', 'rm_cubiceos_component_u'], ['meas', 'rm_measured'], ['mout', 'rm_measured_out', 'out', 1], ['detail']]],
        'rm_cubiceos_saturation_pressure_f32_u' => ['fn' => 'rm_cubiceos_saturation_pressure_f32_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['mcomp', 'rm_cubiceos_component_f32_u'], ['meas', 'rm_measured_f32'], ['mout', 'rm_measured_out_f32', 'out', 1], ['detail']]],
        'rm_cubiceos_saturation_z_u' => ['fn' => 'rm_cubiceos_saturation_z_u', 'ret' => 'code', 'k' => 2, 'args' => [['int'], ['mcomp', 'rm_cubiceos_component_u'], ['meas', 'rm_measured'], ['mout', 'rm_measured_out', 'out', 2], ['detail']]],
        'rm_cubiceos_saturation_z_f32_u' => ['fn' => 'rm_cubiceos_saturation_z_f32_u', 'ret' => 'code', 'k' => 2, 'args' => [['int'], ['mcomp', 'rm_cubiceos_component_f32_u'], ['meas', 'rm_measured_f32'], ['mout', 'rm_measured_out_f32', 'out', 2], ['detail']]],
        'rm_cubiceos_saturation_temperature_u' => ['fn' => 'rm_cubiceos_saturation_temperature_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['mcomp', 'rm_cubiceos_component_u'], ['meas', 'rm_measured'], ['mout', 'rm_measured_out', 'out', 1], ['detail']]],
        'rm_cubiceos_saturation_temperature_f32_u' => ['fn' => 'rm_cubiceos_saturation_temperature_f32_u', 'ret' => 'code', 'k' => 1, 'args' => [['int'], ['mcomp', 'rm_cubiceos_component_f32_u'], ['meas', 'rm_measured_f32'], ['mout', 'rm_measured_out_f32', 'out', 1], ['detail']]],
        'rm_cubiceos_note_text' => ['fn' => 'rm_cubiceos_note_text', 'ret' => 'string', 'k' => 1, 'args' => [['int']]],
    ];

    /** Call `rm_cubiceos_ln_phi` of the C library. */
    public static function lnPhi(Mixture $mixture, array $x, float $t, float $p, float $z): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_ln_phi'], [$mixture, $x, $t, $p, $z]);
    }

    /** Call `rm_cubiceos_ln_phi_f32` of the C library. */
    public static function lnPhiF32(Mixture $mixture, array $x, float $t, float $p, float $z): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_ln_phi_f32'], [$mixture, $x, $t, $p, $z]);
    }

    /** Call `rm_cubiceos_residual_enthalpy` of the C library. */
    public static function residualEnthalpy(Mixture $mixture, array $x, float $t, float $p, float $z): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_residual_enthalpy'], [$mixture, $x, $t, $p, $z]);
    }

    /** Call `rm_cubiceos_residual_enthalpy_f32` of the C library. */
    public static function residualEnthalpyF32(Mixture $mixture, array $x, float $t, float $p, float $z): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_residual_enthalpy_f32'], [$mixture, $x, $t, $p, $z]);
    }

    /** Call `rm_cubiceos_residual_entropy` of the C library. */
    public static function residualEntropy(Mixture $mixture, array $x, float $t, float $p, float $z): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_residual_entropy'], [$mixture, $x, $t, $p, $z]);
    }

    /** Call `rm_cubiceos_residual_entropy_f32` of the C library. */
    public static function residualEntropyF32(Mixture $mixture, array $x, float $t, float $p, float $z): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_residual_entropy_f32'], [$mixture, $x, $t, $p, $z]);
    }

    /** Call `rm_cubiceos_residual_gibbs` of the C library. */
    public static function residualGibbs(Mixture $mixture, array $x, float $t, float $p, float $z): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_residual_gibbs'], [$mixture, $x, $t, $p, $z]);
    }

    /** Call `rm_cubiceos_residual_gibbs_f32` of the C library. */
    public static function residualGibbsF32(Mixture $mixture, array $x, float $t, float $p, float $z): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_residual_gibbs_f32'], [$mixture, $x, $t, $p, $z]);
    }

    /** Call `rm_cubiceos_pressure` of the C library. */
    public static function pressure(Mixture $mixture, array $x, float $t, float $v): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pressure'], [$mixture, $x, $t, $v]);
    }

    /** Call `rm_cubiceos_pressure_f32` of the C library. */
    public static function pressureF32(Mixture $mixture, array $x, float $t, float $v): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pressure_f32'], [$mixture, $x, $t, $v]);
    }

    /** Call `rm_cubiceos_phase_compositions` of the C library. */
    public static function phaseCompositions(array $z, array $k, float $v): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_phase_compositions'], [$z, $k, $v]);
    }

    /** Call `rm_cubiceos_phase_compositions_f32` of the C library. */
    public static function phaseCompositionsF32(array $z, array $k, float $v): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_phase_compositions_f32'], [$z, $k, $v]);
    }

    /** Call `rm_cubiceos_tangent_plane_distance` of the C library. */
    public static function tangentPlaneDistance(Mixture $mixture, array $z, array $w, float $t, float $p): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_tangent_plane_distance'], [$mixture, $z, $w, $t, $p]);
    }

    /** Call `rm_cubiceos_tangent_plane_distance_f32` of the C library. */
    public static function tangentPlaneDistanceF32(Mixture $mixture, array $z, array $w, float $t, float $p): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_tangent_plane_distance_f32'], [$mixture, $z, $w, $t, $p]);
    }

    /** Call `rm_cubiceos_stability_test` of the C library. */
    public static function stabilityTest(Mixture $mixture, array $z, float $t, float $p): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_stability_test'], [$mixture, $z, $t, $p]);
    }

    /** Call `rm_cubiceos_stability_test_f32` of the C library. */
    public static function stabilityTestF32(Mixture $mixture, array $z, float $t, float $p): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_stability_test_f32'], [$mixture, $z, $t, $p]);
    }

    /** Call `rm_cubiceos_pt_flash` of the C library. */
    public static function ptFlash(Mixture $mixture, array $z, float $t, float $p): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pt_flash'], [$mixture, $z, $t, $p]);
    }

    /** Call `rm_cubiceos_pt_flash_f32` of the C library. */
    public static function ptFlashF32(Mixture $mixture, array $z, float $t, float $p): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pt_flash_f32'], [$mixture, $z, $t, $p]);
    }

    /** Call `rm_cubiceos_pt_flash_stable` of the C library. */
    public static function ptFlashStable(Mixture $mixture, array $z, float $t, float $p): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pt_flash_stable'], [$mixture, $z, $t, $p]);
    }

    /** Call `rm_cubiceos_pt_flash_stable_f32` of the C library. */
    public static function ptFlashStableF32(Mixture $mixture, array $z, float $t, float $p): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pt_flash_stable_f32'], [$mixture, $z, $t, $p]);
    }

    /** Call `rm_cubiceos_alpha_derivs` of the C library. */
    public static function alphaDerivs(int $form, float $f1, float $f2, float $f3, float $tc, float $t): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_alpha_derivs'], [$form, $f1, $f2, $f3, $tc, $t]);
    }

    /** Call `rm_cubiceos_alpha_derivs_f32` of the C library. */
    public static function alphaDerivsF32(int $form, float $f1, float $f2, float $f3, float $tc, float $t): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_alpha_derivs_f32'], [$form, $f1, $f2, $f3, $tc, $t]);
    }

    /** Call `rm_cubiceos_pure_a_derivs` of the C library. */
    public static function pureADerivs(int $family, int $form, float $f1, float $f2, float $f3, Component $comp, float $t): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_a_derivs'], [$family, $form, $f1, $f2, $f3, $comp, $t]);
    }

    /** Call `rm_cubiceos_pure_a_derivs_f32` of the C library. */
    public static function pureADerivsF32(int $family, int $form, float $f1, float $f2, float $f3, Component $comp, float $t): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_a_derivs_f32'], [$family, $form, $f1, $f2, $f3, $comp, $t]);
    }

    /** Call `rm_cubiceos_pressure_alpha` of the C library. */
    public static function pressureAlpha(int $family, int $form, float $f1, float $f2, float $f3, Component $comp, float $t, float $v): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pressure_alpha'], [$family, $form, $f1, $f2, $f3, $comp, $t, $v]);
    }

    /** Call `rm_cubiceos_pressure_alpha_f32` of the C library. */
    public static function pressureAlphaF32(int $family, int $form, float $f1, float $f2, float $f3, Component $comp, float $t, float $v): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pressure_alpha_f32'], [$family, $form, $f1, $f2, $f3, $comp, $t, $v]);
    }

    /** Call `rm_cubiceos_z_alpha` of the C library. */
    public static function zAlpha(int $family, int $form, float $f1, float $f2, float $f3, Component $comp, float $t, float $p, int $phase): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_z_alpha'], [$family, $form, $f1, $f2, $f3, $comp, $t, $p, $phase]);
    }

    /** Call `rm_cubiceos_z_alpha_f32` of the C library. */
    public static function zAlphaF32(int $family, int $form, float $f1, float $f2, float $f3, Component $comp, float $t, float $p, int $phase): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_z_alpha_f32'], [$family, $form, $f1, $f2, $f3, $comp, $t, $p, $phase]);
    }

    /** Call `rm_cubiceos_ln_phi_alpha` of the C library. */
    public static function lnPhiAlpha(int $family, int $form, float $f1, float $f2, float $f3, Component $comp, float $t, float $p, int $phase): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_ln_phi_alpha'], [$family, $form, $f1, $f2, $f3, $comp, $t, $p, $phase]);
    }

    /** Call `rm_cubiceos_ln_phi_alpha_f32` of the C library. */
    public static function lnPhiAlphaF32(int $family, int $form, float $f1, float $f2, float $f3, Component $comp, float $t, float $p, int $phase): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_ln_phi_alpha_f32'], [$family, $form, $f1, $f2, $f3, $comp, $t, $p, $phase]);
    }

    /** Call `rm_cubiceos_mixture_pressure_alpha` of the C library. */
    public static function mixturePressureAlpha(Mixture $mixture, array $forms, array $x, float $t, float $v): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_mixture_pressure_alpha'], [$mixture, $forms, $x, $t, $v]);
    }

    /** Call `rm_cubiceos_mixture_pressure_alpha_f32` of the C library. */
    public static function mixturePressureAlphaF32(Mixture $mixture, array $forms, array $x, float $t, float $v): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_mixture_pressure_alpha_f32'], [$mixture, $forms, $x, $t, $v]);
    }

    /** Call `rm_cubiceos_mixture_z_alpha` of the C library. */
    public static function mixtureZAlpha(Mixture $mixture, array $forms, array $x, float $t, float $p, int $phase): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_mixture_z_alpha'], [$mixture, $forms, $x, $t, $p, $phase]);
    }

    /** Call `rm_cubiceos_mixture_z_alpha_f32` of the C library. */
    public static function mixtureZAlphaF32(Mixture $mixture, array $forms, array $x, float $t, float $p, int $phase): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_mixture_z_alpha_f32'], [$mixture, $forms, $x, $t, $p, $phase]);
    }

    /** Call `rm_cubiceos_mixture_ln_phi_alpha` of the C library. */
    public static function mixtureLnPhiAlpha(Mixture $mixture, array $forms, array $x, float $t, float $p, int $phase): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_mixture_ln_phi_alpha'], [$mixture, $forms, $x, $t, $p, $phase]);
    }

    /** Call `rm_cubiceos_mixture_ln_phi_alpha_f32` of the C library. */
    public static function mixtureLnPhiAlphaF32(Mixture $mixture, array $forms, array $x, float $t, float $p, int $phase): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_mixture_ln_phi_alpha_f32'], [$mixture, $forms, $x, $t, $p, $phase]);
    }

    /** Call `rm_cubiceos_ge_ln_phi` of the C library. */
    public static function geLnPhi(int $method, int $family, array $comps, array $ka, array $kb, array $kc, array $x, float $t, float $p, int $phase, float $ge, array $lnGamma): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_ge_ln_phi'], [$method, $family, $comps, $ka, $kb, $kc, $x, $t, $p, $phase, $ge, $lnGamma]);
    }

    /** Call `rm_cubiceos_ge_ln_phi_f32` of the C library. */
    public static function geLnPhiF32(int $method, int $family, array $comps, array $ka, array $kb, array $kc, array $x, float $t, float $p, int $phase, float $ge, array $lnGamma): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_ge_ln_phi_f32'], [$method, $family, $comps, $ka, $kb, $kc, $x, $t, $p, $phase, $ge, $lnGamma]);
    }

    /** Call `rm_cubiceos_kij_value` of the C library. */
    public static function kijValue(int $n, array $ka, array $kb, array $kc, int $i, int $j, float $t): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_kij_value'], [$n, $ka, $kb, $kc, $i, $j, $t]);
    }

    /** Call `rm_cubiceos_kij_value_f32` of the C library. */
    public static function kijValueF32(int $n, array $ka, array $kb, array $kc, int $i, int $j, float $t): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_kij_value_f32'], [$n, $ka, $kb, $kc, $i, $j, $t]);
    }

    /** Call `rm_cubiceos_mixture_check` of the C library. */
    public static function mixtureCheck(Mixture $mixture): void
    {
        Invoker::call(self::SPECS['rm_cubiceos_mixture_check'], [$mixture]);
    }

    /** Call `rm_cubiceos_mixture_check_f32` of the C library. */
    public static function mixtureCheckF32(Mixture $mixture): void
    {
        Invoker::call(self::SPECS['rm_cubiceos_mixture_check_f32'], [$mixture]);
    }

    /** Call `rm_cubiceos_mixture_params` of the C library. */
    public static function mixtureParams(Mixture $mixture, array $x, float $t): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_mixture_params'], [$mixture, $x, $t]);
    }

    /** Call `rm_cubiceos_mixture_params_f32` of the C library. */
    public static function mixtureParamsF32(Mixture $mixture, array $x, float $t): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_mixture_params_f32'], [$mixture, $x, $t]);
    }

    /** Call `rm_cubiceos_reduced` of the C library. */
    public static function reduced(Result $params, float $t, float $p): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_reduced'], [$params, $t, $p]);
    }

    /** Call `rm_cubiceos_reduced_f32` of the C library. */
    public static function reducedF32(Result $params, float $t, float $p): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_reduced_f32'], [$params, $t, $p]);
    }

    /** Call `rm_cubiceos_z_roots` of the C library. */
    public static function zRoots(int $family, float $a, float $b): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_z_roots'], [$family, $a, $b]);
    }

    /** Call `rm_cubiceos_z_roots_f32` of the C library. */
    public static function zRootsF32(int $family, float $a, float $b): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_z_roots_f32'], [$family, $a, $b]);
    }

    /** Call `rm_cubiceos_z_phase` of the C library. */
    public static function zPhase(int $family, float $a, float $b, int $phase): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_z_phase'], [$family, $a, $b, $phase]);
    }

    /** Call `rm_cubiceos_z_phase_f32` of the C library. */
    public static function zPhaseF32(int $family, float $a, float $b, int $phase): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_z_phase_f32'], [$family, $a, $b, $phase]);
    }

    /** Call `rm_cubiceos_rachford_rice` of the C library. */
    public static function rachfordRice(array $z, array $k): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_rachford_rice'], [$z, $k]);
    }

    /** Call `rm_cubiceos_rachford_rice_f32` of the C library. */
    public static function rachfordRiceF32(array $z, array $k): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_rachford_rice_f32'], [$z, $k]);
    }

    /** Call `rm_cubiceos_omega_a` of the C library. */
    public static function omegaA(int $family): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_omega_a'], [$family]);
    }

    /** Call `rm_cubiceos_omega_a_f32` of the C library. */
    public static function omegaAF32(int $family): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_omega_a_f32'], [$family]);
    }

    /** Call `rm_cubiceos_omega_b` of the C library. */
    public static function omegaB(int $family): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_omega_b'], [$family]);
    }

    /** Call `rm_cubiceos_omega_b_f32` of the C library. */
    public static function omegaBF32(int $family): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_omega_b_f32'], [$family]);
    }

    /** Call `rm_cubiceos_m_factor` of the C library. */
    public static function mFactor(int $family, float $omega): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_m_factor'], [$family, $omega]);
    }

    /** Call `rm_cubiceos_m_factor_f32` of the C library. */
    public static function mFactorF32(int $family, float $omega): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_m_factor_f32'], [$family, $omega]);
    }

    /** Call `rm_cubiceos_alpha` of the C library. */
    public static function alpha(int $family, float $omega, float $tr): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_alpha'], [$family, $omega, $tr]);
    }

    /** Call `rm_cubiceos_alpha_f32` of the C library. */
    public static function alphaF32(int $family, float $omega, float $tr): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_alpha_f32'], [$family, $omega, $tr]);
    }

    /** Call `rm_cubiceos_pure_a` of the C library. */
    public static function pureA(int $family, Component $comp, float $t): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_a'], [$family, $comp, $t]);
    }

    /** Call `rm_cubiceos_pure_a_f32` of the C library. */
    public static function pureAF32(int $family, Component $comp, float $t): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_a_f32'], [$family, $comp, $t]);
    }

    /** Call `rm_cubiceos_pure_da_dt` of the C library. */
    public static function pureDaDt(int $family, Component $comp, float $t): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_da_dt'], [$family, $comp, $t]);
    }

    /** Call `rm_cubiceos_pure_da_dt_f32` of the C library. */
    public static function pureDaDtF32(int $family, Component $comp, float $t): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_da_dt_f32'], [$family, $comp, $t]);
    }

    /** Call `rm_cubiceos_pure_b` of the C library. */
    public static function pureB(int $family, Component $comp): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_b'], [$family, $comp]);
    }

    /** Call `rm_cubiceos_pure_b_f32` of the C library. */
    public static function pureBF32(int $family, Component $comp): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_b_f32'], [$family, $comp]);
    }

    /** Call `rm_cubiceos_wilson_k` of the C library. */
    public static function wilsonK(Component $comp, float $t, float $p): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_k'], [$comp, $t, $p]);
    }

    /** Call `rm_cubiceos_wilson_k_f32` of the C library. */
    public static function wilsonKF32(Component $comp, float $t, float $p): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_k_f32'], [$comp, $t, $p]);
    }

    /** Call `rm_cubiceos_wilson_ln_k` of the C library. */
    public static function wilsonLnK(Component $comp, float $t, float $p): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_ln_k'], [$comp, $t, $p]);
    }

    /** Call `rm_cubiceos_wilson_ln_k_f32` of the C library. */
    public static function wilsonLnKF32(Component $comp, float $t, float $p): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_ln_k_f32'], [$comp, $t, $p]);
    }

    /** Call `rm_cubiceos_wilson_pressure` of the C library. */
    public static function wilsonPressure(Component $comp, float $t): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_pressure'], [$comp, $t]);
    }

    /** Call `rm_cubiceos_wilson_pressure_f32` of the C library. */
    public static function wilsonPressureF32(Component $comp, float $t): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_pressure_f32'], [$comp, $t]);
    }

    /** Call `rm_cubiceos_translated_volume` of the C library. */
    public static function translatedVolume(array $x, array $c, float $v): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_translated_volume'], [$x, $c, $v]);
    }

    /** Call `rm_cubiceos_translated_volume_f32` of the C library. */
    public static function translatedVolumeF32(array $x, array $c, float $v): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_translated_volume_f32'], [$x, $c, $v]);
    }

    /** Call `rm_cubiceos_ln_phi_shift` of the C library. */
    public static function lnPhiShift(float $c, float $t, float $p): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_ln_phi_shift'], [$c, $t, $p]);
    }

    /** Call `rm_cubiceos_ln_phi_shift_f32` of the C library. */
    public static function lnPhiShiftF32(float $c, float $t, float $p): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_ln_phi_shift_f32'], [$c, $t, $p]);
    }

    /** Call `rm_cubiceos_mixture_d2a_dt2` of the C library. */
    public static function mixtureD2aDt2(Mixture $mixture, array $x, float $t): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_mixture_d2a_dt2'], [$mixture, $x, $t]);
    }

    /** Call `rm_cubiceos_mixture_d2a_dt2_f32` of the C library. */
    public static function mixtureD2aDt2F32(Mixture $mixture, array $x, float $t): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_mixture_d2a_dt2_f32'], [$mixture, $x, $t]);
    }

    /** Call `rm_cubiceos_wilson_bubble_pressure` of the C library. */
    public static function wilsonBubblePressure(array $comps, array $x, float $t): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_bubble_pressure'], [$comps, $x, $t]);
    }

    /** Call `rm_cubiceos_wilson_bubble_pressure_f32` of the C library. */
    public static function wilsonBubblePressureF32(array $comps, array $x, float $t): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_bubble_pressure_f32'], [$comps, $x, $t]);
    }

    /** Call `rm_cubiceos_wilson_dew_pressure` of the C library. */
    public static function wilsonDewPressure(array $comps, array $y, float $t): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_dew_pressure'], [$comps, $y, $t]);
    }

    /** Call `rm_cubiceos_wilson_dew_pressure_f32` of the C library. */
    public static function wilsonDewPressureF32(array $comps, array $y, float $t): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_dew_pressure_f32'], [$comps, $y, $t]);
    }

    /** Call `rm_cubiceos_wilson_bubble_temperature` of the C library. */
    public static function wilsonBubbleTemperature(array $comps, array $x, float $p): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_bubble_temperature'], [$comps, $x, $p]);
    }

    /** Call `rm_cubiceos_wilson_bubble_temperature_f32` of the C library. */
    public static function wilsonBubbleTemperatureF32(array $comps, array $x, float $p): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_bubble_temperature_f32'], [$comps, $x, $p]);
    }

    /** Call `rm_cubiceos_wilson_dew_temperature` of the C library. */
    public static function wilsonDewTemperature(array $comps, array $y, float $p): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_dew_temperature'], [$comps, $y, $p]);
    }

    /** Call `rm_cubiceos_wilson_dew_temperature_f32` of the C library. */
    public static function wilsonDewTemperatureF32(array $comps, array $y, float $p): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_dew_temperature_f32'], [$comps, $y, $p]);
    }

    /** Call `rm_cubiceos_wilson_vapor_fraction` of the C library. */
    public static function wilsonVaporFraction(array $comps, array $z, float $t, float $p): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_vapor_fraction'], [$comps, $z, $t, $p]);
    }

    /** Call `rm_cubiceos_wilson_vapor_fraction_f32` of the C library. */
    public static function wilsonVaporFractionF32(array $comps, array $z, float $t, float $p): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_vapor_fraction_f32'], [$comps, $z, $t, $p]);
    }

    /** Call `rm_cubiceos_wilson_flash` of the C library. */
    public static function wilsonFlash(array $comps, array $z, float $t, float $p): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_flash'], [$comps, $z, $t, $p]);
    }

    /** Call `rm_cubiceos_wilson_flash_f32` of the C library. */
    public static function wilsonFlashF32(array $comps, array $z, float $t, float $p): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_flash_f32'], [$comps, $z, $t, $p]);
    }

    /** Call `rm_cubiceos_saturation_pressure` of the C library. */
    public static function saturationPressure(int $family, Component $comp, float $t): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_saturation_pressure'], [$family, $comp, $t]);
    }

    /** Call `rm_cubiceos_saturation_pressure_f32` of the C library. */
    public static function saturationPressureF32(int $family, Component $comp, float $t): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_saturation_pressure_f32'], [$family, $comp, $t]);
    }

    /** Call `rm_cubiceos_saturation_z` of the C library. */
    public static function saturationZ(int $family, Component $comp, float $t): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_saturation_z'], [$family, $comp, $t]);
    }

    /** Call `rm_cubiceos_saturation_z_f32` of the C library. */
    public static function saturationZF32(int $family, Component $comp, float $t): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_saturation_z_f32'], [$family, $comp, $t]);
    }

    /** Call `rm_cubiceos_saturation_temperature` of the C library. */
    public static function saturationTemperature(int $family, Component $comp, float $p): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_saturation_temperature'], [$family, $comp, $p]);
    }

    /** Call `rm_cubiceos_saturation_temperature_f32` of the C library. */
    public static function saturationTemperatureF32(int $family, Component $comp, float $p): float
    {
        return Invoker::call(self::SPECS['rm_cubiceos_saturation_temperature_f32'], [$family, $comp, $p]);
    }

    /** Call `rm_cubiceos_bubble_pressure` of the C library. */
    public static function bubblePressure(Mixture $mixture, array $x, float $t): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_bubble_pressure'], [$mixture, $x, $t]);
    }

    /** Call `rm_cubiceos_bubble_pressure_f32` of the C library. */
    public static function bubblePressureF32(Mixture $mixture, array $x, float $t): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_bubble_pressure_f32'], [$mixture, $x, $t]);
    }

    /** Call `rm_cubiceos_dew_pressure` of the C library. */
    public static function dewPressure(Mixture $mixture, array $y, float $t): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_dew_pressure'], [$mixture, $y, $t]);
    }

    /** Call `rm_cubiceos_dew_pressure_f32` of the C library. */
    public static function dewPressureF32(Mixture $mixture, array $y, float $t): Result
    {
        return Invoker::call(self::SPECS['rm_cubiceos_dew_pressure_f32'], [$mixture, $y, $t]);
    }

    /** Call `rm_cubiceos_critical_point` of the C library. */
    public static function criticalPoint(Mixture $mixture, array $z): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_critical_point'], [$mixture, $z]);
    }

    /** Call `rm_cubiceos_critical_point_f32` of the C library. */
    public static function criticalPointF32(Mixture $mixture, array $z): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_critical_point_f32'], [$mixture, $z]);
    }

    /** Call `rm_cubiceos_critical_point_from` of the C library. */
    public static function criticalPointFrom(Mixture $mixture, array $z, float $tGuess, float $vGuess): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_critical_point_from'], [$mixture, $z, $tGuess, $vGuess]);
    }

    /** Call `rm_cubiceos_critical_point_from_f32` of the C library. */
    public static function criticalPointFromF32(Mixture $mixture, array $z, float $tGuess, float $vGuess): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_critical_point_from_f32'], [$mixture, $z, $tGuess, $vGuess]);
    }

    /** Call `rm_cubiceos_version` of the C library. */
    public static function version(): string
    {
        return Invoker::call(self::SPECS['rm_cubiceos_version'], []);
    }

    /** Call `rm_cubiceos_m_factor_propagate` of the C library. */
    public static function mFactorPropagate(int $family, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_m_factor_propagate'], [$family, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_m_factor_propagate_f32` of the C library. */
    public static function mFactorPropagateF32(int $family, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_m_factor_propagate_f32'], [$family, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_alpha_propagate` of the C library. */
    public static function alphaPropagate(int $family, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_alpha_propagate'], [$family, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_alpha_propagate_f32` of the C library. */
    public static function alphaPropagateF32(int $family, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_alpha_propagate_f32'], [$family, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_pure_a_propagate` of the C library. */
    public static function pureAPropagate(int $family, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_a_propagate'], [$family, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_pure_a_propagate_f32` of the C library. */
    public static function pureAPropagateF32(int $family, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_a_propagate_f32'], [$family, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_pure_da_dt_propagate` of the C library. */
    public static function pureDaDtPropagate(int $family, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_da_dt_propagate'], [$family, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_pure_da_dt_propagate_f32` of the C library. */
    public static function pureDaDtPropagateF32(int $family, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_da_dt_propagate_f32'], [$family, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_pure_b_propagate` of the C library. */
    public static function pureBPropagate(int $family, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_b_propagate'], [$family, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_pure_b_propagate_f32` of the C library. */
    public static function pureBPropagateF32(int $family, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_b_propagate_f32'], [$family, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_wilson_k_propagate` of the C library. */
    public static function wilsonKPropagate(array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_k_propagate'], [$value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_wilson_k_propagate_f32` of the C library. */
    public static function wilsonKPropagateF32(array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_k_propagate_f32'], [$value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_wilson_ln_k_propagate` of the C library. */
    public static function wilsonLnKPropagate(array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_ln_k_propagate'], [$value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_wilson_ln_k_propagate_f32` of the C library. */
    public static function wilsonLnKPropagateF32(array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_ln_k_propagate_f32'], [$value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_wilson_pressure_propagate` of the C library. */
    public static function wilsonPressurePropagate(array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_pressure_propagate'], [$value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_wilson_pressure_propagate_f32` of the C library. */
    public static function wilsonPressurePropagateF32(array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_pressure_propagate_f32'], [$value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_ln_phi_shift_propagate` of the C library. */
    public static function lnPhiShiftPropagate(array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_ln_phi_shift_propagate'], [$value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_ln_phi_shift_propagate_f32` of the C library. */
    public static function lnPhiShiftPropagateF32(array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_ln_phi_shift_propagate_f32'], [$value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_z_roots_propagate` of the C library. */
    public static function zRootsPropagate(int $family, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_z_roots_propagate'], [$family, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_z_roots_propagate_f32` of the C library. */
    public static function zRootsPropagateF32(int $family, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_z_roots_propagate_f32'], [$family, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_z_phase_propagate` of the C library. */
    public static function zPhasePropagate(int $family, int $phase, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_z_phase_propagate'], [$family, $phase, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_z_phase_propagate_f32` of the C library. */
    public static function zPhasePropagateF32(int $family, int $phase, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_z_phase_propagate_f32'], [$family, $phase, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_alpha_derivs_propagate` of the C library. */
    public static function alphaDerivsPropagate(int $form, float $f1, float $f2, float $f3, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_alpha_derivs_propagate'], [$form, $f1, $f2, $f3, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_alpha_derivs_propagate_f32` of the C library. */
    public static function alphaDerivsPropagateF32(int $form, float $f1, float $f2, float $f3, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_alpha_derivs_propagate_f32'], [$form, $f1, $f2, $f3, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_pure_a_derivs_propagate` of the C library. */
    public static function pureADerivsPropagate(int $family, int $form, float $f1, float $f2, float $f3, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_a_derivs_propagate'], [$family, $form, $f1, $f2, $f3, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_pure_a_derivs_propagate_f32` of the C library. */
    public static function pureADerivsPropagateF32(int $family, int $form, float $f1, float $f2, float $f3, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_a_derivs_propagate_f32'], [$family, $form, $f1, $f2, $f3, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_pressure_alpha_propagate` of the C library. */
    public static function pressureAlphaPropagate(int $family, int $form, float $f1, float $f2, float $f3, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pressure_alpha_propagate'], [$family, $form, $f1, $f2, $f3, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_pressure_alpha_propagate_f32` of the C library. */
    public static function pressureAlphaPropagateF32(int $family, int $form, float $f1, float $f2, float $f3, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pressure_alpha_propagate_f32'], [$family, $form, $f1, $f2, $f3, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_z_alpha_propagate` of the C library. */
    public static function zAlphaPropagate(int $family, int $form, float $f1, float $f2, float $f3, int $phase, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_z_alpha_propagate'], [$family, $form, $f1, $f2, $f3, $phase, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_z_alpha_propagate_f32` of the C library. */
    public static function zAlphaPropagateF32(int $family, int $form, float $f1, float $f2, float $f3, int $phase, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_z_alpha_propagate_f32'], [$family, $form, $f1, $f2, $f3, $phase, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_ln_phi_alpha_propagate` of the C library. */
    public static function lnPhiAlphaPropagate(int $family, int $form, float $f1, float $f2, float $f3, int $phase, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_ln_phi_alpha_propagate'], [$family, $form, $f1, $f2, $f3, $phase, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_ln_phi_alpha_propagate_f32` of the C library. */
    public static function lnPhiAlphaPropagateF32(int $family, int $form, float $f1, float $f2, float $f3, int $phase, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_ln_phi_alpha_propagate_f32'], [$family, $form, $f1, $f2, $f3, $phase, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_saturation_pressure_propagate` of the C library. */
    public static function saturationPressurePropagate(int $family, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_saturation_pressure_propagate'], [$family, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_saturation_pressure_propagate_f32` of the C library. */
    public static function saturationPressurePropagateF32(int $family, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_saturation_pressure_propagate_f32'], [$family, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_saturation_z_propagate` of the C library. */
    public static function saturationZPropagate(int $family, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_saturation_z_propagate'], [$family, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_saturation_z_propagate_f32` of the C library. */
    public static function saturationZPropagateF32(int $family, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_saturation_z_propagate_f32'], [$family, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_saturation_temperature_propagate` of the C library. */
    public static function saturationTemperaturePropagate(int $family, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_saturation_temperature_propagate'], [$family, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_saturation_temperature_propagate_f32` of the C library. */
    public static function saturationTemperaturePropagateF32(int $family, array $value, array $stdDev, ?array $corr): Propagated
    {
        return Invoker::call(self::SPECS['rm_cubiceos_saturation_temperature_propagate_f32'], [$family, $value, $stdDev, $corr]);
    }

    /** Call `rm_cubiceos_m_factor_u` of the C library. */
    public static function mFactorMeasured(int $family, Measured $omega): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_m_factor_u'], [$family, $omega]);
    }

    /** Call `rm_cubiceos_m_factor_f32_u` of the C library. */
    public static function mFactorF32Measured(int $family, Measured $omega): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_m_factor_f32_u'], [$family, $omega]);
    }

    /** Call `rm_cubiceos_alpha_u` of the C library. */
    public static function alphaMeasured(int $family, Measured $omega, Measured $tr): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_alpha_u'], [$family, $omega, $tr]);
    }

    /** Call `rm_cubiceos_alpha_f32_u` of the C library. */
    public static function alphaF32Measured(int $family, Measured $omega, Measured $tr): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_alpha_f32_u'], [$family, $omega, $tr]);
    }

    /** Call `rm_cubiceos_pure_a_u` of the C library. */
    public static function pureAMeasured(int $family, MeasuredComponent $comp, Measured $t): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_a_u'], [$family, $comp, $t]);
    }

    /** Call `rm_cubiceos_pure_a_f32_u` of the C library. */
    public static function pureAF32Measured(int $family, MeasuredComponent $comp, Measured $t): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_a_f32_u'], [$family, $comp, $t]);
    }

    /** Call `rm_cubiceos_pure_da_dt_u` of the C library. */
    public static function pureDaDtMeasured(int $family, MeasuredComponent $comp, Measured $t): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_da_dt_u'], [$family, $comp, $t]);
    }

    /** Call `rm_cubiceos_pure_da_dt_f32_u` of the C library. */
    public static function pureDaDtF32Measured(int $family, MeasuredComponent $comp, Measured $t): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_da_dt_f32_u'], [$family, $comp, $t]);
    }

    /** Call `rm_cubiceos_pure_b_u` of the C library. */
    public static function pureBMeasured(int $family, MeasuredComponent $comp): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_b_u'], [$family, $comp]);
    }

    /** Call `rm_cubiceos_pure_b_f32_u` of the C library. */
    public static function pureBF32Measured(int $family, MeasuredComponent $comp): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_b_f32_u'], [$family, $comp]);
    }

    /** Call `rm_cubiceos_wilson_k_u` of the C library. */
    public static function wilsonKMeasured(MeasuredComponent $comp, Measured $t, Measured $p): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_k_u'], [$comp, $t, $p]);
    }

    /** Call `rm_cubiceos_wilson_k_f32_u` of the C library. */
    public static function wilsonKF32Measured(MeasuredComponent $comp, Measured $t, Measured $p): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_k_f32_u'], [$comp, $t, $p]);
    }

    /** Call `rm_cubiceos_wilson_ln_k_u` of the C library. */
    public static function wilsonLnKMeasured(MeasuredComponent $comp, Measured $t, Measured $p): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_ln_k_u'], [$comp, $t, $p]);
    }

    /** Call `rm_cubiceos_wilson_ln_k_f32_u` of the C library. */
    public static function wilsonLnKF32Measured(MeasuredComponent $comp, Measured $t, Measured $p): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_ln_k_f32_u'], [$comp, $t, $p]);
    }

    /** Call `rm_cubiceos_wilson_pressure_u` of the C library. */
    public static function wilsonPressureMeasured(MeasuredComponent $comp, Measured $t): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_pressure_u'], [$comp, $t]);
    }

    /** Call `rm_cubiceos_wilson_pressure_f32_u` of the C library. */
    public static function wilsonPressureF32Measured(MeasuredComponent $comp, Measured $t): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_wilson_pressure_f32_u'], [$comp, $t]);
    }

    /** Call `rm_cubiceos_ln_phi_shift_u` of the C library. */
    public static function lnPhiShiftMeasured(Measured $c, Measured $t, Measured $p): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_ln_phi_shift_u'], [$c, $t, $p]);
    }

    /** Call `rm_cubiceos_ln_phi_shift_f32_u` of the C library. */
    public static function lnPhiShiftF32Measured(Measured $c, Measured $t, Measured $p): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_ln_phi_shift_f32_u'], [$c, $t, $p]);
    }

    /** Call `rm_cubiceos_z_roots_u` of the C library. */
    public static function zRootsMeasured(int $family, Measured $a, Measured $b): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_z_roots_u'], [$family, $a, $b]);
    }

    /** Call `rm_cubiceos_z_roots_f32_u` of the C library. */
    public static function zRootsF32Measured(int $family, Measured $a, Measured $b): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_z_roots_f32_u'], [$family, $a, $b]);
    }

    /** Call `rm_cubiceos_z_phase_u` of the C library. */
    public static function zPhaseMeasured(int $family, Measured $a, Measured $b, int $phase): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_z_phase_u'], [$family, $a, $b, $phase]);
    }

    /** Call `rm_cubiceos_z_phase_f32_u` of the C library. */
    public static function zPhaseF32Measured(int $family, Measured $a, Measured $b, int $phase): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_z_phase_f32_u'], [$family, $a, $b, $phase]);
    }

    /** Call `rm_cubiceos_alpha_derivs_u` of the C library. */
    public static function alphaDerivsMeasured(int $form, float $f1, float $f2, float $f3, Measured $tc, Measured $t): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_alpha_derivs_u'], [$form, $f1, $f2, $f3, $tc, $t]);
    }

    /** Call `rm_cubiceos_alpha_derivs_f32_u` of the C library. */
    public static function alphaDerivsF32Measured(int $form, float $f1, float $f2, float $f3, Measured $tc, Measured $t): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_alpha_derivs_f32_u'], [$form, $f1, $f2, $f3, $tc, $t]);
    }

    /** Call `rm_cubiceos_pure_a_derivs_u` of the C library. */
    public static function pureADerivsMeasured(int $family, int $form, float $f1, float $f2, float $f3, MeasuredComponent $comp, Measured $t): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_a_derivs_u'], [$family, $form, $f1, $f2, $f3, $comp, $t]);
    }

    /** Call `rm_cubiceos_pure_a_derivs_f32_u` of the C library. */
    public static function pureADerivsF32Measured(int $family, int $form, float $f1, float $f2, float $f3, MeasuredComponent $comp, Measured $t): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pure_a_derivs_f32_u'], [$family, $form, $f1, $f2, $f3, $comp, $t]);
    }

    /** Call `rm_cubiceos_pressure_alpha_u` of the C library. */
    public static function pressureAlphaMeasured(int $family, int $form, float $f1, float $f2, float $f3, MeasuredComponent $comp, Measured $t, Measured $v): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pressure_alpha_u'], [$family, $form, $f1, $f2, $f3, $comp, $t, $v]);
    }

    /** Call `rm_cubiceos_pressure_alpha_f32_u` of the C library. */
    public static function pressureAlphaF32Measured(int $family, int $form, float $f1, float $f2, float $f3, MeasuredComponent $comp, Measured $t, Measured $v): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_pressure_alpha_f32_u'], [$family, $form, $f1, $f2, $f3, $comp, $t, $v]);
    }

    /** Call `rm_cubiceos_z_alpha_u` of the C library. */
    public static function zAlphaMeasured(int $family, int $form, float $f1, float $f2, float $f3, MeasuredComponent $comp, Measured $t, Measured $p, int $phase): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_z_alpha_u'], [$family, $form, $f1, $f2, $f3, $comp, $t, $p, $phase]);
    }

    /** Call `rm_cubiceos_z_alpha_f32_u` of the C library. */
    public static function zAlphaF32Measured(int $family, int $form, float $f1, float $f2, float $f3, MeasuredComponent $comp, Measured $t, Measured $p, int $phase): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_z_alpha_f32_u'], [$family, $form, $f1, $f2, $f3, $comp, $t, $p, $phase]);
    }

    /** Call `rm_cubiceos_ln_phi_alpha_u` of the C library. */
    public static function lnPhiAlphaMeasured(int $family, int $form, float $f1, float $f2, float $f3, MeasuredComponent $comp, Measured $t, Measured $p, int $phase): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_ln_phi_alpha_u'], [$family, $form, $f1, $f2, $f3, $comp, $t, $p, $phase]);
    }

    /** Call `rm_cubiceos_ln_phi_alpha_f32_u` of the C library. */
    public static function lnPhiAlphaF32Measured(int $family, int $form, float $f1, float $f2, float $f3, MeasuredComponent $comp, Measured $t, Measured $p, int $phase): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_ln_phi_alpha_f32_u'], [$family, $form, $f1, $f2, $f3, $comp, $t, $p, $phase]);
    }

    /** Call `rm_cubiceos_saturation_pressure_u` of the C library. */
    public static function saturationPressureMeasured(int $family, MeasuredComponent $comp, Measured $t): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_saturation_pressure_u'], [$family, $comp, $t]);
    }

    /** Call `rm_cubiceos_saturation_pressure_f32_u` of the C library. */
    public static function saturationPressureF32Measured(int $family, MeasuredComponent $comp, Measured $t): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_saturation_pressure_f32_u'], [$family, $comp, $t]);
    }

    /** Call `rm_cubiceos_saturation_z_u` of the C library. */
    public static function saturationZMeasured(int $family, MeasuredComponent $comp, Measured $t): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_saturation_z_u'], [$family, $comp, $t]);
    }

    /** Call `rm_cubiceos_saturation_z_f32_u` of the C library. */
    public static function saturationZF32Measured(int $family, MeasuredComponent $comp, Measured $t): array
    {
        return Invoker::call(self::SPECS['rm_cubiceos_saturation_z_f32_u'], [$family, $comp, $t]);
    }

    /** Call `rm_cubiceos_saturation_temperature_u` of the C library. */
    public static function saturationTemperatureMeasured(int $family, MeasuredComponent $comp, Measured $p): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_saturation_temperature_u'], [$family, $comp, $p]);
    }

    /** Call `rm_cubiceos_saturation_temperature_f32_u` of the C library. */
    public static function saturationTemperatureF32Measured(int $family, MeasuredComponent $comp, Measured $p): UncertainResult
    {
        return Invoker::call(self::SPECS['rm_cubiceos_saturation_temperature_f32_u'], [$family, $comp, $p]);
    }

    /** Call `rm_cubiceos_note_text` of the C library. */
    public static function noteText(int $note): string
    {
        return Invoker::call(self::SPECS['rm_cubiceos_note_text'], [$note]);
    }
}
