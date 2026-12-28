// DO NOT EDIT. This file is written by tools/gen_kotlin.py from the Java sources.
// Change the Java package or the tool, then run the tool again.
// It is a thin layer: no calculation and no native call of its own.

package com.ricemath.cubiceos.kotlin

import com.ricemath.cubiceos.Cubiceos as JavaCubiceos

/** The largest number of components of a mixture. */
public const val MAX_COMPONENTS: Int = JavaCubiceos.MAX_COMPONENTS

/** The gas constant in J/(mol K). */
public const val GAS_CONSTANT: Double = JavaCubiceos.GAS_CONSTANT

/**
 * Returns the version of the C library.
 * @return the version text
 */
public fun version(): String =
    JavaCubiceos.version()

/**
 * Calls rm_cubiceos_ln_phi.
 * @param mixture the mixture
 * @param x input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @param z value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun lnPhi(mixture: Mixture, x: DoubleArray, t: Double, p: Double, z: Double): DoubleArray =
    JavaCubiceos.lnPhi(mixture, x, t, p, z)

/**
 * Calls rm_cubiceos_ln_phi_f32.
 * @param mixture the mixture
 * @param x input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @param z value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun lnPhi(mixture: MixtureF32, x: FloatArray, t: Float, p: Float, z: Float): FloatArray =
    JavaCubiceos.lnPhi(mixture, x, t, p, z)

/**
 * Calls rm_cubiceos_residual_enthalpy.
 * @param mixture the mixture
 * @param x input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @param z value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun residualEnthalpy(
    mixture: Mixture,
    x: DoubleArray,
    t: Double,
    p: Double,
    z: Double,
): Double =
    JavaCubiceos.residualEnthalpy(mixture, x, t, p, z)

/**
 * Calls rm_cubiceos_residual_enthalpy_f32.
 * @param mixture the mixture
 * @param x input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @param z value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun residualEnthalpy(
    mixture: MixtureF32,
    x: FloatArray,
    t: Float,
    p: Float,
    z: Float,
): Float =
    JavaCubiceos.residualEnthalpy(mixture, x, t, p, z)

/**
 * Calls rm_cubiceos_residual_entropy.
 * @param mixture the mixture
 * @param x input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @param z value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun residualEntropy(
    mixture: Mixture,
    x: DoubleArray,
    t: Double,
    p: Double,
    z: Double,
): Double =
    JavaCubiceos.residualEntropy(mixture, x, t, p, z)

/**
 * Calls rm_cubiceos_residual_entropy_f32.
 * @param mixture the mixture
 * @param x input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @param z value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun residualEntropy(
    mixture: MixtureF32,
    x: FloatArray,
    t: Float,
    p: Float,
    z: Float,
): Float =
    JavaCubiceos.residualEntropy(mixture, x, t, p, z)

/**
 * Calls rm_cubiceos_residual_gibbs.
 * @param mixture the mixture
 * @param x input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @param z value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun residualGibbs(
    mixture: Mixture,
    x: DoubleArray,
    t: Double,
    p: Double,
    z: Double,
): Double =
    JavaCubiceos.residualGibbs(mixture, x, t, p, z)

/**
 * Calls rm_cubiceos_residual_gibbs_f32.
 * @param mixture the mixture
 * @param x input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @param z value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun residualGibbs(mixture: MixtureF32, x: FloatArray, t: Float, p: Float, z: Float): Float =
    JavaCubiceos.residualGibbs(mixture, x, t, p, z)

/**
 * Calls rm_cubiceos_pressure.
 * @param mixture the mixture
 * @param x input values
 * @param t value in the unit of the function
 * @param v value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun pressure(mixture: Mixture, x: DoubleArray, t: Double, v: Double): Double =
    JavaCubiceos.pressure(mixture, x, t, v)

/**
 * Calls rm_cubiceos_pressure_f32.
 * @param mixture the mixture
 * @param x input values
 * @param t value in the unit of the function
 * @param v value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun pressure(mixture: MixtureF32, x: FloatArray, t: Float, v: Float): Float =
    JavaCubiceos.pressure(mixture, x, t, v)

/**
 * Calls rm_cubiceos_phase_compositions.
 * @param z input values
 * @param k input values
 * @param v value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun phaseCompositions(z: DoubleArray, k: DoubleArray, v: Double): PhaseCompositions =
    JavaCubiceos.phaseCompositions(z, k, v)

/**
 * Calls rm_cubiceos_phase_compositions_f32.
 * @param z input values
 * @param k input values
 * @param v value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun phaseCompositions(z: FloatArray, k: FloatArray, v: Float): PhaseCompositionsF32 =
    JavaCubiceos.phaseCompositions(z, k, v)

/**
 * Calls rm_cubiceos_tangent_plane_distance.
 * @param mixture the mixture
 * @param z input values
 * @param w input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun tangentPlaneDistance(
    mixture: Mixture,
    z: DoubleArray,
    w: DoubleArray,
    t: Double,
    p: Double,
): Double =
    JavaCubiceos.tangentPlaneDistance(mixture, z, w, t, p)

/**
 * Calls rm_cubiceos_tangent_plane_distance_f32.
 * @param mixture the mixture
 * @param z input values
 * @param w input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun tangentPlaneDistance(
    mixture: MixtureF32,
    z: FloatArray,
    w: FloatArray,
    t: Float,
    p: Float,
): Float =
    JavaCubiceos.tangentPlaneDistance(mixture, z, w, t, p)

/**
 * Calls rm_cubiceos_stability_test.
 * @param mixture the mixture
 * @param z input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun stabilityTest(mixture: Mixture, z: DoubleArray, t: Double, p: Double): Stability =
    JavaCubiceos.stabilityTest(mixture, z, t, p)

/**
 * Calls rm_cubiceos_stability_test_f32.
 * @param mixture the mixture
 * @param z input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun stabilityTest(mixture: MixtureF32, z: FloatArray, t: Float, p: Float): StabilityF32 =
    JavaCubiceos.stabilityTest(mixture, z, t, p)

/**
 * Calls rm_cubiceos_pt_flash.
 * @param mixture the mixture
 * @param z input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun ptFlash(mixture: Mixture, z: DoubleArray, t: Double, p: Double): Flash =
    JavaCubiceos.ptFlash(mixture, z, t, p)

/**
 * Calls rm_cubiceos_pt_flash_f32.
 * @param mixture the mixture
 * @param z input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun ptFlash(mixture: MixtureF32, z: FloatArray, t: Float, p: Float): FlashF32 =
    JavaCubiceos.ptFlash(mixture, z, t, p)

/**
 * Calls rm_cubiceos_pt_flash_stable.
 * @param mixture the mixture
 * @param z input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun ptFlashStable(mixture: Mixture, z: DoubleArray, t: Double, p: Double): Flash =
    JavaCubiceos.ptFlashStable(mixture, z, t, p)

/**
 * Calls rm_cubiceos_pt_flash_stable_f32.
 * @param mixture the mixture
 * @param z input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun ptFlashStable(mixture: MixtureF32, z: FloatArray, t: Float, p: Float): FlashF32 =
    JavaCubiceos.ptFlashStable(mixture, z, t, p)

/**
 * Calls rm_cubiceos_mixture_check.
 * @param mixture the mixture
 * @throws CubicEosException when the library rejects the input
 */
public fun mixtureCheck(mixture: Mixture): Unit =
    JavaCubiceos.mixtureCheck(mixture)

/**
 * Calls rm_cubiceos_mixture_check_f32.
 * @param mixture the mixture
 * @throws CubicEosException when the library rejects the input
 */
public fun mixtureCheck(mixture: MixtureF32): Unit =
    JavaCubiceos.mixtureCheck(mixture)

/**
 * Calls rm_cubiceos_alpha_derivs.
 * @param form alpha form code
 * @param f1 first form parameter
 * @param f2 second form parameter
 * @param f3 third form parameter
 * @param tc critical temperature, K
 * @param t temperature, K
 * @return alpha, d alpha/dT and d2 alpha/dT2
 * @throws CubicEosException when the library rejects the input
 */
public fun alphaDerivs(
    form: Int = 0,
    f1: Double = 0.0,
    f2: Double = 0.0,
    f3: Double = 0.0,
    tc: Double,
    t: Double,
): DoubleArray =
    JavaCubiceos.alphaDerivs(form, f1, f2, f3, tc, t)

/**
 * Calls rm_cubiceos_alpha_derivs_f32.
 * @param form alpha form code
 * @param f1 first form parameter
 * @param f2 second form parameter
 * @param f3 third form parameter
 * @param tc critical temperature, K
 * @param t temperature, K
 * @return alpha, d alpha/dT and d2 alpha/dT2
 * @throws CubicEosException when the library rejects the input
 */
public fun alphaDerivs(
    form: Int = 0,
    f1: Float = 0.0f,
    f2: Float = 0.0f,
    f3: Float = 0.0f,
    tc: Float,
    t: Float,
): FloatArray =
    JavaCubiceos.alphaDerivs(form, f1, f2, f3, tc, t)

/**
 * Calls rm_cubiceos_pure_a_derivs.
 * @param family model family
 * @param form alpha form code
 * @param f1 first form parameter
 * @param f2 second form parameter
 * @param f3 third form parameter
 * @param comp the component
 * @param t temperature, K
 * @return a(T), da/dT and d2a/dT2
 * @throws CubicEosException when the library rejects the input
 */
public fun pureADerivs(
    family: Family,
    form: Int = 0,
    f1: Double = 0.0,
    f2: Double = 0.0,
    f3: Double = 0.0,
    comp: Component,
    t: Double,
): DoubleArray =
    JavaCubiceos.pureADerivs(family, form, f1, f2, f3, comp, t)

/**
 * Calls rm_cubiceos_pure_a_derivs_f32.
 * @param family model family
 * @param form alpha form code
 * @param f1 first form parameter
 * @param f2 second form parameter
 * @param f3 third form parameter
 * @param comp the component
 * @param t temperature, K
 * @return a(T), da/dT and d2a/dT2
 * @throws CubicEosException when the library rejects the input
 */
public fun pureADerivs(
    family: Family,
    form: Int = 0,
    f1: Float = 0.0f,
    f2: Float = 0.0f,
    f3: Float = 0.0f,
    comp: ComponentF32,
    t: Float,
): FloatArray =
    JavaCubiceos.pureADerivs(family, form, f1, f2, f3, comp, t)

/**
 * Calls rm_cubiceos_pressure_alpha.
 * @param family model family
 * @param form alpha form code
 * @param f1 first form parameter
 * @param f2 second form parameter
 * @param f3 third form parameter
 * @param comp the component
 * @param t temperature, K
 * @param v molar volume, m3/mol
 * @return the pressure, Pa
 * @throws CubicEosException when the library rejects the input
 */
public fun pressureAlpha(
    family: Family,
    form: Int = 0,
    f1: Double = 0.0,
    f2: Double = 0.0,
    f3: Double = 0.0,
    comp: Component,
    t: Double,
    v: Double,
): Double =
    JavaCubiceos.pressureAlpha(family, form, f1, f2, f3, comp, t, v)

/**
 * Calls rm_cubiceos_pressure_alpha_f32.
 * @param family model family
 * @param form alpha form code
 * @param f1 first form parameter
 * @param f2 second form parameter
 * @param f3 third form parameter
 * @param comp the component
 * @param t temperature, K
 * @param v molar volume, m3/mol
 * @return the pressure, Pa
 * @throws CubicEosException when the library rejects the input
 */
public fun pressureAlpha(
    family: Family,
    form: Int = 0,
    f1: Float = 0.0f,
    f2: Float = 0.0f,
    f3: Float = 0.0f,
    comp: ComponentF32,
    t: Float,
    v: Float,
): Float =
    JavaCubiceos.pressureAlpha(family, form, f1, f2, f3, comp, t, v)

/**
 * Calls rm_cubiceos_z_alpha.
 * @param family model family
 * @param form alpha form code
 * @param f1 first form parameter
 * @param f2 second form parameter
 * @param f3 third form parameter
 * @param comp the component
 * @param t temperature, K
 * @param p pressure, Pa
 * @param phase the phase
 * @return the compressibility factor
 * @throws CubicEosException when the library rejects the input
 */
public fun zAlpha(
    family: Family,
    form: Int = 0,
    f1: Double = 0.0,
    f2: Double = 0.0,
    f3: Double = 0.0,
    comp: Component,
    t: Double,
    p: Double,
    phase: Phase,
): Double =
    JavaCubiceos.zAlpha(family, form, f1, f2, f3, comp, t, p, phase)

/**
 * Calls rm_cubiceos_z_alpha_f32.
 * @param family model family
 * @param form alpha form code
 * @param f1 first form parameter
 * @param f2 second form parameter
 * @param f3 third form parameter
 * @param comp the component
 * @param t temperature, K
 * @param p pressure, Pa
 * @param phase the phase
 * @return the compressibility factor
 * @throws CubicEosException when the library rejects the input
 */
public fun zAlpha(
    family: Family,
    form: Int = 0,
    f1: Float = 0.0f,
    f2: Float = 0.0f,
    f3: Float = 0.0f,
    comp: ComponentF32,
    t: Float,
    p: Float,
    phase: Phase,
): Float =
    JavaCubiceos.zAlpha(family, form, f1, f2, f3, comp, t, p, phase)

/**
 * Calls rm_cubiceos_ln_phi_alpha.
 * @param family model family
 * @param form alpha form code
 * @param f1 first form parameter
 * @param f2 second form parameter
 * @param f3 third form parameter
 * @param comp the component
 * @param t temperature, K
 * @param p pressure, Pa
 * @param phase the phase
 * @return ln phi and Z
 * @throws CubicEosException when the library rejects the input
 */
public fun lnPhiAlpha(
    family: Family,
    form: Int = 0,
    f1: Double = 0.0,
    f2: Double = 0.0,
    f3: Double = 0.0,
    comp: Component,
    t: Double,
    p: Double,
    phase: Phase,
): DoubleArray =
    JavaCubiceos.lnPhiAlpha(family, form, f1, f2, f3, comp, t, p, phase)

/**
 * Calls rm_cubiceos_ln_phi_alpha_f32.
 * @param family model family
 * @param form alpha form code
 * @param f1 first form parameter
 * @param f2 second form parameter
 * @param f3 third form parameter
 * @param comp the component
 * @param t temperature, K
 * @param p pressure, Pa
 * @param phase the phase
 * @return ln phi and Z
 * @throws CubicEosException when the library rejects the input
 */
public fun lnPhiAlpha(
    family: Family,
    form: Int = 0,
    f1: Float = 0.0f,
    f2: Float = 0.0f,
    f3: Float = 0.0f,
    comp: ComponentF32,
    t: Float,
    p: Float,
    phase: Phase,
): FloatArray =
    JavaCubiceos.lnPhiAlpha(family, form, f1, f2, f3, comp, t, p, phase)

/**
 * Calls rm_cubiceos_mixture_pressure_alpha.
 * @param mixture the mixture
 * @param forms four values per component: form, f1, f2, f3
 * @param x mole fractions
 * @param t temperature, K
 * @param v molar volume, m3/mol
 * @return the pressure, Pa
 * @throws CubicEosException when the library rejects the input
 */
public fun mixturePressureAlpha(
    mixture: Mixture,
    forms: DoubleArray,
    x: DoubleArray,
    t: Double,
    v: Double,
): Double =
    JavaCubiceos.mixturePressureAlpha(mixture, forms, x, t, v)

/**
 * Calls rm_cubiceos_mixture_pressure_alpha_f32.
 * @param mixture the mixture
 * @param forms four values per component: form, f1, f2, f3
 * @param x mole fractions
 * @param t temperature, K
 * @param v molar volume, m3/mol
 * @return the pressure, Pa
 * @throws CubicEosException when the library rejects the input
 */
public fun mixturePressureAlpha(
    mixture: MixtureF32,
    forms: FloatArray,
    x: FloatArray,
    t: Float,
    v: Float,
): Float =
    JavaCubiceos.mixturePressureAlpha(mixture, forms, x, t, v)

/**
 * Calls rm_cubiceos_mixture_z_alpha.
 * @param mixture the mixture
 * @param forms four values per component: form, f1, f2, f3
 * @param x mole fractions
 * @param t temperature, K
 * @param p pressure, Pa
 * @param phase the phase
 * @return the compressibility factor
 * @throws CubicEosException when the library rejects the input
 */
public fun mixtureZAlpha(
    mixture: Mixture,
    forms: DoubleArray,
    x: DoubleArray,
    t: Double,
    p: Double,
    phase: Phase,
): Double =
    JavaCubiceos.mixtureZAlpha(mixture, forms, x, t, p, phase)

/**
 * Calls rm_cubiceos_mixture_z_alpha_f32.
 * @param mixture the mixture
 * @param forms four values per component: form, f1, f2, f3
 * @param x mole fractions
 * @param t temperature, K
 * @param p pressure, Pa
 * @param phase the phase
 * @return the compressibility factor
 * @throws CubicEosException when the library rejects the input
 */
public fun mixtureZAlpha(
    mixture: MixtureF32,
    forms: FloatArray,
    x: FloatArray,
    t: Float,
    p: Float,
    phase: Phase,
): Float =
    JavaCubiceos.mixtureZAlpha(mixture, forms, x, t, p, phase)

/**
 * Calls rm_cubiceos_mixture_ln_phi_alpha.
 * @param mixture the mixture
 * @param forms four values per component: form, f1, f2, f3
 * @param x mole fractions
 * @param t temperature, K
 * @param p pressure, Pa
 * @param phase the phase
 * @return one ln phi per component, then Z
 * @throws CubicEosException when the library rejects the input
 */
public fun mixtureLnPhiAlpha(
    mixture: Mixture,
    forms: DoubleArray,
    x: DoubleArray,
    t: Double,
    p: Double,
    phase: Phase,
): DoubleArray =
    JavaCubiceos.mixtureLnPhiAlpha(mixture, forms, x, t, p, phase)

/**
 * Calls rm_cubiceos_mixture_ln_phi_alpha_f32.
 * @param mixture the mixture
 * @param forms four values per component: form, f1, f2, f3
 * @param x mole fractions
 * @param t temperature, K
 * @param p pressure, Pa
 * @param phase the phase
 * @return one ln phi per component, then Z
 * @throws CubicEosException when the library rejects the input
 */
public fun mixtureLnPhiAlpha(
    mixture: MixtureF32,
    forms: FloatArray,
    x: FloatArray,
    t: Float,
    p: Float,
    phase: Phase,
): FloatArray =
    JavaCubiceos.mixtureLnPhiAlpha(mixture, forms, x, t, p, phase)

/**
 * Calls rm_cubiceos_ge_params.
 * @param method 0 van der Waals asymmetric, 1 Huron-Vidal, 2 Wong-Sandler
 * @param family model family
 * @param comps the components
 * @param ka kij constant term, n*n values
 * @param kb kij term in T, n*n values
 * @param kc kij term in 1/T, n*n values
 * @param x mole fractions
 * @param t temperature, K
 * @param ge excess Gibbs energy per mole, J/mol
 * @param lnGamma ln activity coefficients
 * @return a and b of the mixture
 * @throws CubicEosException when the library rejects the input
 */
public fun geParams(
    method: Int,
    family: Family,
    comps: Array<Component>,
    ka: DoubleArray,
    kb: DoubleArray,
    kc: DoubleArray,
    x: DoubleArray,
    t: Double,
    ge: Double,
    lnGamma: DoubleArray,
): DoubleArray =
    JavaCubiceos.geParams(method, family, comps, ka, kb, kc, x, t, ge, lnGamma)

/**
 * Calls rm_cubiceos_ge_params_f32.
 * @param method 0 van der Waals asymmetric, 1 Huron-Vidal, 2 Wong-Sandler
 * @param family model family
 * @param comps the components
 * @param ka kij constant term, n*n values
 * @param kb kij term in T, n*n values
 * @param kc kij term in 1/T, n*n values
 * @param x mole fractions
 * @param t temperature, K
 * @param ge excess Gibbs energy per mole, J/mol
 * @param lnGamma ln activity coefficients
 * @return a and b of the mixture
 * @throws CubicEosException when the library rejects the input
 */
public fun geParams(
    method: Int,
    family: Family,
    comps: Array<ComponentF32>,
    ka: FloatArray,
    kb: FloatArray,
    kc: FloatArray,
    x: FloatArray,
    t: Float,
    ge: Float,
    lnGamma: FloatArray,
): FloatArray =
    JavaCubiceos.geParams(method, family, comps, ka, kb, kc, x, t, ge, lnGamma)

/**
 * Calls rm_cubiceos_ge_ln_phi.
 * @param method 0 van der Waals asymmetric, 1 Huron-Vidal, 2 Wong-Sandler
 * @param family model family
 * @param comps the components
 * @param ka kij constant term, n*n values
 * @param kb kij term in T, n*n values
 * @param kc kij term in 1/T, n*n values
 * @param x mole fractions
 * @param t temperature, K
 * @param p pressure, Pa
 * @param phase the phase
 * @param ge excess Gibbs energy per mole, J/mol
 * @param lnGamma ln activity coefficients
 * @return one ln phi per component
 * @throws CubicEosException when the library rejects the input
 */
public fun geLnPhi(
    method: Int,
    family: Family,
    comps: Array<Component>,
    ka: DoubleArray,
    kb: DoubleArray,
    kc: DoubleArray,
    x: DoubleArray,
    t: Double,
    p: Double,
    phase: Phase,
    ge: Double,
    lnGamma: DoubleArray,
): DoubleArray =
    JavaCubiceos.geLnPhi(method, family, comps, ka, kb, kc, x, t, p, phase, ge, lnGamma)

/**
 * Calls rm_cubiceos_ge_ln_phi_f32.
 * @param method 0 van der Waals asymmetric, 1 Huron-Vidal, 2 Wong-Sandler
 * @param family model family
 * @param comps the components
 * @param ka kij constant term, n*n values
 * @param kb kij term in T, n*n values
 * @param kc kij term in 1/T, n*n values
 * @param x mole fractions
 * @param t temperature, K
 * @param p pressure, Pa
 * @param phase the phase
 * @param ge excess Gibbs energy per mole, J/mol
 * @param lnGamma ln activity coefficients
 * @return one ln phi per component
 * @throws CubicEosException when the library rejects the input
 */
public fun geLnPhi(
    method: Int,
    family: Family,
    comps: Array<ComponentF32>,
    ka: FloatArray,
    kb: FloatArray,
    kc: FloatArray,
    x: FloatArray,
    t: Float,
    p: Float,
    phase: Phase,
    ge: Float,
    lnGamma: FloatArray,
): FloatArray =
    JavaCubiceos.geLnPhi(method, family, comps, ka, kb, kc, x, t, p, phase, ge, lnGamma)

/**
 * Calls rm_cubiceos_kij_value.
 * @param n component count
 * @param ka kij constant term, n*n values
 * @param kb kij term in T, n*n values
 * @param kc kij term in 1/T, n*n values
 * @param i row index
 * @param j column index
 * @param t temperature, K
 * @return kij of the pair at t
 * @throws CubicEosException when the library rejects the input
 */
public fun kijValue(
    n: Int,
    ka: DoubleArray,
    kb: DoubleArray,
    kc: DoubleArray,
    i: Int,
    j: Int,
    t: Double,
): Double =
    JavaCubiceos.kijValue(n, ka, kb, kc, i, j, t)

/**
 * Calls rm_cubiceos_kij_value_f32.
 * @param n component count
 * @param ka kij constant term, n*n values
 * @param kb kij term in T, n*n values
 * @param kc kij term in 1/T, n*n values
 * @param i row index
 * @param j column index
 * @param t temperature, K
 * @return kij of the pair at t
 * @throws CubicEosException when the library rejects the input
 */
public fun kijValue(
    n: Int,
    ka: FloatArray,
    kb: FloatArray,
    kc: FloatArray,
    i: Int,
    j: Int,
    t: Float,
): Float =
    JavaCubiceos.kijValue(n, ka, kb, kc, i, j, t)

/**
 * Calls rm_cubiceos_mixture_params.
 * @param mixture the mixture
 * @param x input values
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun mixtureParams(mixture: Mixture, x: DoubleArray, t: Double): MixParams =
    JavaCubiceos.mixtureParams(mixture, x, t)

/**
 * Calls rm_cubiceos_mixture_params_f32.
 * @param mixture the mixture
 * @param x input values
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun mixtureParams(mixture: MixtureF32, x: FloatArray, t: Float): MixParamsF32 =
    JavaCubiceos.mixtureParams(mixture, x, t)

/**
 * Calls rm_cubiceos_reduced.
 * @param params scaled parameters
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun reduced(params: MixParams, t: Double, p: Double): Reduced =
    JavaCubiceos.reduced(params, t, p)

/**
 * Calls rm_cubiceos_reduced_f32.
 * @param params scaled parameters
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun reduced(params: MixParamsF32, t: Float, p: Float): ReducedF32 =
    JavaCubiceos.reduced(params, t, p)

/**
 * Calls rm_cubiceos_z_roots.
 * @param family model family
 * @param a value in the unit of the function
 * @param b value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun zRoots(family: Family, a: Double, b: Double): Roots =
    JavaCubiceos.zRoots(family, a, b)

/**
 * Calls rm_cubiceos_z_roots_f32.
 * @param family model family
 * @param a value in the unit of the function
 * @param b value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun zRoots(family: Family, a: Float, b: Float): RootsF32 =
    JavaCubiceos.zRoots(family, a, b)

/**
 * Calls rm_cubiceos_z_phase.
 * @param family model family
 * @param a value in the unit of the function
 * @param b value in the unit of the function
 * @param phase requested phase
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun zPhase(family: Family, a: Double, b: Double, phase: Phase): Double =
    JavaCubiceos.zPhase(family, a, b, phase)

/**
 * Calls rm_cubiceos_z_phase_f32.
 * @param family model family
 * @param a value in the unit of the function
 * @param b value in the unit of the function
 * @param phase requested phase
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun zPhase(family: Family, a: Float, b: Float, phase: Phase): Float =
    JavaCubiceos.zPhase(family, a, b, phase)

/**
 * Calls rm_cubiceos_rachford_rice.
 * @param z input values
 * @param k input values
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun rachfordRice(z: DoubleArray, k: DoubleArray): Double =
    JavaCubiceos.rachfordRice(z, k)

/**
 * Calls rm_cubiceos_rachford_rice_f32.
 * @param z input values
 * @param k input values
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun rachfordRice(z: FloatArray, k: FloatArray): Float =
    JavaCubiceos.rachfordRice(z, k)

/**
 * Calls rm_cubiceos_omega_a.
 * @param family model family
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun omegaA(family: Family): Double =
    JavaCubiceos.omegaA(family)

/**
 * Calls rm_cubiceos_omega_a_f32.
 * @param family model family
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun omegaAF32(family: Family): Float =
    JavaCubiceos.omegaAF32(family)

/**
 * Calls rm_cubiceos_omega_b.
 * @param family model family
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun omegaB(family: Family): Double =
    JavaCubiceos.omegaB(family)

/**
 * Calls rm_cubiceos_omega_b_f32.
 * @param family model family
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun omegaBF32(family: Family): Float =
    JavaCubiceos.omegaBF32(family)

/**
 * Calls rm_cubiceos_m_factor.
 * @param family model family
 * @param omega value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun mFactor(family: Family, omega: Double): Double =
    JavaCubiceos.mFactor(family, omega)

/**
 * Calls rm_cubiceos_m_factor_f32.
 * @param family model family
 * @param omega value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun mFactor(family: Family, omega: Float): Float =
    JavaCubiceos.mFactor(family, omega)

/**
 * Calls rm_cubiceos_alpha.
 * @param family model family
 * @param omega value in the unit of the function
 * @param tr value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun alpha(family: Family, omega: Double, tr: Double): Double =
    JavaCubiceos.alpha(family, omega, tr)

/**
 * Calls rm_cubiceos_alpha_f32.
 * @param family model family
 * @param omega value in the unit of the function
 * @param tr value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun alpha(family: Family, omega: Float, tr: Float): Float =
    JavaCubiceos.alpha(family, omega, tr)

/**
 * Calls rm_cubiceos_pure_a.
 * @param family model family
 * @param comp the component
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun pureA(family: Family, comp: Component, t: Double): Double =
    JavaCubiceos.pureA(family, comp, t)

/**
 * Calls rm_cubiceos_pure_a_f32.
 * @param family model family
 * @param comp the component
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun pureA(family: Family, comp: ComponentF32, t: Float): Float =
    JavaCubiceos.pureA(family, comp, t)

/**
 * Calls rm_cubiceos_pure_da_dt.
 * @param family model family
 * @param comp the component
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun pureDaDt(family: Family, comp: Component, t: Double): Double =
    JavaCubiceos.pureDaDt(family, comp, t)

/**
 * Calls rm_cubiceos_pure_da_dt_f32.
 * @param family model family
 * @param comp the component
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun pureDaDt(family: Family, comp: ComponentF32, t: Float): Float =
    JavaCubiceos.pureDaDt(family, comp, t)

/**
 * Calls rm_cubiceos_pure_b.
 * @param family model family
 * @param comp the component
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun pureB(family: Family, comp: Component): Double =
    JavaCubiceos.pureB(family, comp)

/**
 * Calls rm_cubiceos_pure_b_f32.
 * @param family model family
 * @param comp the component
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun pureB(family: Family, comp: ComponentF32): Float =
    JavaCubiceos.pureB(family, comp)

/**
 * Calls rm_cubiceos_wilson_k.
 * @param comp the component
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonK(comp: Component, t: Double, p: Double): Double =
    JavaCubiceos.wilsonK(comp, t, p)

/**
 * Calls rm_cubiceos_wilson_k_f32.
 * @param comp the component
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonK(comp: ComponentF32, t: Float, p: Float): Float =
    JavaCubiceos.wilsonK(comp, t, p)

/**
 * Calls rm_cubiceos_wilson_ln_k.
 * @param comp the component
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonLnK(comp: Component, t: Double, p: Double): Double =
    JavaCubiceos.wilsonLnK(comp, t, p)

/**
 * Calls rm_cubiceos_wilson_ln_k_f32.
 * @param comp the component
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonLnK(comp: ComponentF32, t: Float, p: Float): Float =
    JavaCubiceos.wilsonLnK(comp, t, p)

/**
 * Calls rm_cubiceos_wilson_pressure.
 * @param comp the component
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonPressure(comp: Component, t: Double): Double =
    JavaCubiceos.wilsonPressure(comp, t)

/**
 * Calls rm_cubiceos_wilson_pressure_f32.
 * @param comp the component
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonPressure(comp: ComponentF32, t: Float): Float =
    JavaCubiceos.wilsonPressure(comp, t)

/**
 * Calls rm_cubiceos_translated_volume.
 * @param x input values
 * @param c input values
 * @param v value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun translatedVolume(x: DoubleArray, c: DoubleArray, v: Double): Double =
    JavaCubiceos.translatedVolume(x, c, v)

/**
 * Calls rm_cubiceos_translated_volume_f32.
 * @param x input values
 * @param c input values
 * @param v value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun translatedVolume(x: FloatArray, c: FloatArray, v: Float): Float =
    JavaCubiceos.translatedVolume(x, c, v)

/**
 * Calls rm_cubiceos_ln_phi_shift.
 * @param c value in the unit of the function
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun lnPhiShift(c: Double, t: Double, p: Double): Double =
    JavaCubiceos.lnPhiShift(c, t, p)

/**
 * Calls rm_cubiceos_ln_phi_shift_f32.
 * @param c value in the unit of the function
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun lnPhiShift(c: Float, t: Float, p: Float): Float =
    JavaCubiceos.lnPhiShift(c, t, p)

/**
 * Calls rm_cubiceos_mixture_d2a_dt2.
 * @param mixture the mixture
 * @param x input values
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun mixtureD2aDt2(mixture: Mixture, x: DoubleArray, t: Double): Double =
    JavaCubiceos.mixtureD2aDt2(mixture, x, t)

/**
 * Calls rm_cubiceos_mixture_d2a_dt2_f32.
 * @param mixture the mixture
 * @param x input values
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun mixtureD2aDt2(mixture: MixtureF32, x: FloatArray, t: Float): Float =
    JavaCubiceos.mixtureD2aDt2(mixture, x, t)

/**
 * Calls rm_cubiceos_wilson_bubble_pressure.
 * @param comps the components
 * @param x input values
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonBubblePressure(comps: Array<Component>, x: DoubleArray, t: Double): Double =
    JavaCubiceos.wilsonBubblePressure(comps, x, t)

/**
 * Calls rm_cubiceos_wilson_bubble_pressure_f32.
 * @param comps the components
 * @param x input values
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonBubblePressure(comps: Array<ComponentF32>, x: FloatArray, t: Float): Float =
    JavaCubiceos.wilsonBubblePressure(comps, x, t)

/**
 * Calls rm_cubiceos_wilson_dew_pressure.
 * @param comps the components
 * @param y input values
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonDewPressure(comps: Array<Component>, y: DoubleArray, t: Double): Double =
    JavaCubiceos.wilsonDewPressure(comps, y, t)

/**
 * Calls rm_cubiceos_wilson_dew_pressure_f32.
 * @param comps the components
 * @param y input values
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonDewPressure(comps: Array<ComponentF32>, y: FloatArray, t: Float): Float =
    JavaCubiceos.wilsonDewPressure(comps, y, t)

/**
 * Calls rm_cubiceos_wilson_bubble_temperature.
 * @param comps the components
 * @param x input values
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonBubbleTemperature(comps: Array<Component>, x: DoubleArray, p: Double): Double =
    JavaCubiceos.wilsonBubbleTemperature(comps, x, p)

/**
 * Calls rm_cubiceos_wilson_bubble_temperature_f32.
 * @param comps the components
 * @param x input values
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonBubbleTemperature(comps: Array<ComponentF32>, x: FloatArray, p: Float): Float =
    JavaCubiceos.wilsonBubbleTemperature(comps, x, p)

/**
 * Calls rm_cubiceos_wilson_dew_temperature.
 * @param comps the components
 * @param y input values
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonDewTemperature(comps: Array<Component>, y: DoubleArray, p: Double): Double =
    JavaCubiceos.wilsonDewTemperature(comps, y, p)

/**
 * Calls rm_cubiceos_wilson_dew_temperature_f32.
 * @param comps the components
 * @param y input values
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonDewTemperature(comps: Array<ComponentF32>, y: FloatArray, p: Float): Float =
    JavaCubiceos.wilsonDewTemperature(comps, y, p)

/**
 * Calls rm_cubiceos_wilson_vapor_fraction.
 * @param comps the components
 * @param z input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonVaporFraction(
    comps: Array<Component>,
    z: DoubleArray,
    t: Double,
    p: Double,
): VaporFraction =
    JavaCubiceos.wilsonVaporFraction(comps, z, t, p)

/**
 * Calls rm_cubiceos_wilson_vapor_fraction_f32.
 * @param comps the components
 * @param z input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonVaporFraction(
    comps: Array<ComponentF32>,
    z: FloatArray,
    t: Float,
    p: Float,
): VaporFractionF32 =
    JavaCubiceos.wilsonVaporFraction(comps, z, t, p)

/**
 * Calls rm_cubiceos_wilson_flash.
 * @param comps the components
 * @param z input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonFlash(comps: Array<Component>, z: DoubleArray, t: Double, p: Double): WilsonFlash =
    JavaCubiceos.wilsonFlash(comps, z, t, p)

/**
 * Calls rm_cubiceos_wilson_flash_f32.
 * @param comps the components
 * @param z input values
 * @param t value in the unit of the function
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonFlash(
    comps: Array<ComponentF32>,
    z: FloatArray,
    t: Float,
    p: Float,
): WilsonFlashF32 =
    JavaCubiceos.wilsonFlash(comps, z, t, p)

/**
 * Calls rm_cubiceos_saturation_pressure.
 * @param family model family
 * @param comp the component
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun saturationPressure(family: Family, comp: Component, t: Double): Double =
    JavaCubiceos.saturationPressure(family, comp, t)

/**
 * Calls rm_cubiceos_saturation_pressure_f32.
 * @param family model family
 * @param comp the component
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun saturationPressure(family: Family, comp: ComponentF32, t: Float): Float =
    JavaCubiceos.saturationPressure(family, comp, t)

/**
 * Calls rm_cubiceos_saturation_z.
 * @param family model family
 * @param comp the component
 * @param t value in the unit of the function
 * @return the liquid and the vapor compressibility factor, in this order
 * @throws CubicEosException when the library rejects the input
 */
public fun saturationZ(family: Family, comp: Component, t: Double): DoubleArray =
    JavaCubiceos.saturationZ(family, comp, t)

/**
 * Calls rm_cubiceos_saturation_z_f32.
 * @param family model family
 * @param comp the component
 * @param t value in the unit of the function
 * @return the liquid and the vapor compressibility factor, in this order
 * @throws CubicEosException when the library rejects the input
 */
public fun saturationZ(family: Family, comp: ComponentF32, t: Float): FloatArray =
    JavaCubiceos.saturationZ(family, comp, t)

/**
 * Calls rm_cubiceos_saturation_temperature.
 * @param family model family
 * @param comp the component
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun saturationTemperature(family: Family, comp: Component, p: Double): Double =
    JavaCubiceos.saturationTemperature(family, comp, p)

/**
 * Calls rm_cubiceos_saturation_temperature_f32.
 * @param family model family
 * @param comp the component
 * @param p value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun saturationTemperature(family: Family, comp: ComponentF32, p: Float): Float =
    JavaCubiceos.saturationTemperature(family, comp, p)

/**
 * Calls rm_cubiceos_bubble_pressure.
 * @param mixture the mixture
 * @param x input values
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun bubblePressure(mixture: Mixture, x: DoubleArray, t: Double): BubblePressure =
    JavaCubiceos.bubblePressure(mixture, x, t)

/**
 * Calls rm_cubiceos_bubble_pressure_f32.
 * @param mixture the mixture
 * @param x input values
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun bubblePressure(mixture: MixtureF32, x: FloatArray, t: Float): BubblePressureF32 =
    JavaCubiceos.bubblePressure(mixture, x, t)

/**
 * Calls rm_cubiceos_dew_pressure.
 * @param mixture the mixture
 * @param y input values
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun dewPressure(mixture: Mixture, y: DoubleArray, t: Double): DewPressure =
    JavaCubiceos.dewPressure(mixture, y, t)

/**
 * Calls rm_cubiceos_dew_pressure_f32.
 * @param mixture the mixture
 * @param y input values
 * @param t value in the unit of the function
 * @return the result of the call
 * @throws CubicEosException when the library rejects the input
 */
public fun dewPressure(mixture: MixtureF32, y: FloatArray, t: Float): DewPressureF32 =
    JavaCubiceos.dewPressure(mixture, y, t)

/**
 * Calls the C function rm_cubiceos_m_factor_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param family the plain argument family
 * @param omega the input
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun mFactor(family: Family, omega: Measured): UncertainResult =
    JavaCubiceos.mFactor(family, omega)

/**
 * Calls the C function rm_cubiceos_m_factor_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param family the plain argument family
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun mFactorPropagate(
    family: Family,
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): UncertainResult =
    JavaCubiceos.mFactorPropagate(family, value, stdDev, corr)

/**
 * Calls the C function rm_cubiceos_alpha_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param family the plain argument family
 * @param omega the input
 * @param tr the input
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun alpha(family: Family, omega: Measured, tr: Measured): UncertainResult =
    JavaCubiceos.alpha(family, omega, tr)

/**
 * Calls the C function rm_cubiceos_alpha_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param family the plain argument family
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun alphaPropagate(
    family: Family,
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): UncertainResult =
    JavaCubiceos.alphaPropagate(family, value, stdDev, corr)

/**
 * Calls the C function rm_cubiceos_pure_a_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param family the plain argument family
 * @param tc the input
 * @param pc the input
 * @param omega the input
 * @param t the input
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun pureA(
    family: Family,
    tc: Measured,
    pc: Measured,
    omega: Measured,
    t: Measured,
): UncertainResult =
    JavaCubiceos.pureA(family, tc, pc, omega, t)

/**
 * Calls the C function rm_cubiceos_pure_a_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param family the plain argument family
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun pureAPropagate(
    family: Family,
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): UncertainResult =
    JavaCubiceos.pureAPropagate(family, value, stdDev, corr)

/**
 * Calls the C function rm_cubiceos_pure_da_dt_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param family the plain argument family
 * @param tc the input
 * @param pc the input
 * @param omega the input
 * @param t the input
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun pureDaDt(
    family: Family,
    tc: Measured,
    pc: Measured,
    omega: Measured,
    t: Measured,
): UncertainResult =
    JavaCubiceos.pureDaDt(family, tc, pc, omega, t)

/**
 * Calls the C function rm_cubiceos_pure_da_dt_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param family the plain argument family
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun pureDaDtPropagate(
    family: Family,
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): UncertainResult =
    JavaCubiceos.pureDaDtPropagate(family, value, stdDev, corr)

/**
 * Calls the C function rm_cubiceos_pure_b_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param family the plain argument family
 * @param tc the input
 * @param pc the input
 * @param omega the input
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun pureB(family: Family, tc: Measured, pc: Measured, omega: Measured): UncertainResult =
    JavaCubiceos.pureB(family, tc, pc, omega)

/**
 * Calls the C function rm_cubiceos_pure_b_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param family the plain argument family
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun pureBPropagate(
    family: Family,
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): UncertainResult =
    JavaCubiceos.pureBPropagate(family, value, stdDev, corr)

/**
 * Calls the C function rm_cubiceos_wilson_k_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param tc the input
 * @param pc the input
 * @param omega the input
 * @param t the input
 * @param p the input
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonK(
    tc: Measured,
    pc: Measured,
    omega: Measured,
    t: Measured,
    p: Measured,
): UncertainResult =
    JavaCubiceos.wilsonK(tc, pc, omega, t, p)

/**
 * Calls the C function rm_cubiceos_wilson_k_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonKPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): UncertainResult =
    JavaCubiceos.wilsonKPropagate(value, stdDev, corr)

/**
 * Calls the C function rm_cubiceos_wilson_ln_k_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param tc the input
 * @param pc the input
 * @param omega the input
 * @param t the input
 * @param p the input
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonLnK(
    tc: Measured,
    pc: Measured,
    omega: Measured,
    t: Measured,
    p: Measured,
): UncertainResult =
    JavaCubiceos.wilsonLnK(tc, pc, omega, t, p)

/**
 * Calls the C function rm_cubiceos_wilson_ln_k_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonLnKPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): UncertainResult =
    JavaCubiceos.wilsonLnKPropagate(value, stdDev, corr)

/**
 * Calls the C function rm_cubiceos_wilson_pressure_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param tc the input
 * @param pc the input
 * @param omega the input
 * @param t the input
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonPressure(
    tc: Measured,
    pc: Measured,
    omega: Measured,
    t: Measured,
): UncertainResult =
    JavaCubiceos.wilsonPressure(tc, pc, omega, t)

/**
 * Calls the C function rm_cubiceos_wilson_pressure_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun wilsonPressurePropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): UncertainResult =
    JavaCubiceos.wilsonPressurePropagate(value, stdDev, corr)

/**
 * Calls the C function rm_cubiceos_ln_phi_shift_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param c the input
 * @param t the input
 * @param p the input
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun lnPhiShift(c: Measured, t: Measured, p: Measured): UncertainResult =
    JavaCubiceos.lnPhiShift(c, t, p)

/**
 * Calls the C function rm_cubiceos_ln_phi_shift_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun lnPhiShiftPropagate(
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): UncertainResult =
    JavaCubiceos.lnPhiShiftPropagate(value, stdDev, corr)

/**
 * Calls the C function rm_cubiceos_z_roots_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param family the plain argument family
 * @param a the input
 * @param b the input
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun zRoots(family: Family, a: Measured, b: Measured): Array<UncertainResult> =
    JavaCubiceos.zRoots(family, a, b)

/**
 * Calls the C function rm_cubiceos_z_roots_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param family the plain argument family
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun zRootsPropagate(
    family: Family,
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Array<UncertainResult> =
    JavaCubiceos.zRootsPropagate(family, value, stdDev, corr)

/**
 * Calls the C function rm_cubiceos_z_phase_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param family the plain argument family
 * @param a the input
 * @param b the input
 * @param phase the plain argument phase
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun zPhase(family: Family, a: Measured, b: Measured, phase: Phase): UncertainResult =
    JavaCubiceos.zPhase(family, a, b, phase)

/**
 * Calls the C function rm_cubiceos_z_phase_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param family the plain argument family
 * @param phase the plain argument phase
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun zPhasePropagate(
    family: Family,
    phase: Phase,
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): UncertainResult =
    JavaCubiceos.zPhasePropagate(family, phase, value, stdDev, corr)

/**
 * Calls the C function rm_cubiceos_alpha_derivs_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param form the plain argument form
 * @param f1 the plain argument f1
 * @param f2 the plain argument f2
 * @param f3 the plain argument f3
 * @param tc the input
 * @param t the input
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun alphaDerivs(
    form: Int = 0,
    f1: Double = 0.0,
    f2: Double = 0.0,
    f3: Double = 0.0,
    tc: Measured,
    t: Measured,
): Array<UncertainResult> =
    JavaCubiceos.alphaDerivs(form, f1, f2, f3, tc, t)

/**
 * Calls the C function rm_cubiceos_alpha_derivs_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param form the plain argument form
 * @param f1 the plain argument f1
 * @param f2 the plain argument f2
 * @param f3 the plain argument f3
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun alphaDerivsPropagate(
    form: Int = 0,
    f1: Double = 0.0,
    f2: Double = 0.0,
    f3: Double = 0.0,
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Array<UncertainResult> =
    JavaCubiceos.alphaDerivsPropagate(form, f1, f2, f3, value, stdDev, corr)

/**
 * Calls the C function rm_cubiceos_pure_a_derivs_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param family the plain argument family
 * @param form the plain argument form
 * @param f1 the plain argument f1
 * @param f2 the plain argument f2
 * @param f3 the plain argument f3
 * @param tc the input
 * @param pc the input
 * @param omega the input
 * @param t the input
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun pureADerivs(
    family: Family,
    form: Int = 0,
    f1: Double = 0.0,
    f2: Double = 0.0,
    f3: Double = 0.0,
    tc: Measured,
    pc: Measured,
    omega: Measured,
    t: Measured,
): Array<UncertainResult> =
    JavaCubiceos.pureADerivs(family, form, f1, f2, f3, tc, pc, omega, t)

/**
 * Calls the C function rm_cubiceos_pure_a_derivs_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param family the plain argument family
 * @param form the plain argument form
 * @param f1 the plain argument f1
 * @param f2 the plain argument f2
 * @param f3 the plain argument f3
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun pureADerivsPropagate(
    family: Family,
    form: Int = 0,
    f1: Double = 0.0,
    f2: Double = 0.0,
    f3: Double = 0.0,
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Array<UncertainResult> =
    JavaCubiceos.pureADerivsPropagate(family, form, f1, f2, f3, value, stdDev, corr)

/**
 * Calls the C function rm_cubiceos_pressure_alpha_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param family the plain argument family
 * @param form the plain argument form
 * @param f1 the plain argument f1
 * @param f2 the plain argument f2
 * @param f3 the plain argument f3
 * @param tc the input
 * @param pc the input
 * @param omega the input
 * @param t the input
 * @param v the input
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun pressureAlpha(
    family: Family,
    form: Int = 0,
    f1: Double = 0.0,
    f2: Double = 0.0,
    f3: Double = 0.0,
    tc: Measured,
    pc: Measured,
    omega: Measured,
    t: Measured,
    v: Measured,
): UncertainResult =
    JavaCubiceos.pressureAlpha(family, form, f1, f2, f3, tc, pc, omega, t, v)

/**
 * Calls the C function rm_cubiceos_pressure_alpha_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param family the plain argument family
 * @param form the plain argument form
 * @param f1 the plain argument f1
 * @param f2 the plain argument f2
 * @param f3 the plain argument f3
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun pressureAlphaPropagate(
    family: Family,
    form: Int = 0,
    f1: Double = 0.0,
    f2: Double = 0.0,
    f3: Double = 0.0,
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): UncertainResult =
    JavaCubiceos.pressureAlphaPropagate(family, form, f1, f2, f3, value, stdDev, corr)

/**
 * Calls the C function rm_cubiceos_z_alpha_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param family the plain argument family
 * @param form the plain argument form
 * @param f1 the plain argument f1
 * @param f2 the plain argument f2
 * @param f3 the plain argument f3
 * @param tc the input
 * @param pc the input
 * @param omega the input
 * @param t the input
 * @param p the input
 * @param phase the plain argument phase
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun zAlpha(
    family: Family,
    form: Int = 0,
    f1: Double = 0.0,
    f2: Double = 0.0,
    f3: Double = 0.0,
    tc: Measured,
    pc: Measured,
    omega: Measured,
    t: Measured,
    p: Measured,
    phase: Phase,
): UncertainResult =
    JavaCubiceos.zAlpha(family, form, f1, f2, f3, tc, pc, omega, t, p, phase)

/**
 * Calls the C function rm_cubiceos_z_alpha_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param family the plain argument family
 * @param form the plain argument form
 * @param f1 the plain argument f1
 * @param f2 the plain argument f2
 * @param f3 the plain argument f3
 * @param phase the plain argument phase
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun zAlphaPropagate(
    family: Family,
    form: Int = 0,
    f1: Double = 0.0,
    f2: Double = 0.0,
    f3: Double = 0.0,
    phase: Phase,
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): UncertainResult =
    JavaCubiceos.zAlphaPropagate(family, form, f1, f2, f3, phase, value, stdDev, corr)

/**
 * Calls the C function rm_cubiceos_ln_phi_alpha_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param family the plain argument family
 * @param form the plain argument form
 * @param f1 the plain argument f1
 * @param f2 the plain argument f2
 * @param f3 the plain argument f3
 * @param tc the input
 * @param pc the input
 * @param omega the input
 * @param t the input
 * @param p the input
 * @param phase the plain argument phase
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun lnPhiAlpha(
    family: Family,
    form: Int = 0,
    f1: Double = 0.0,
    f2: Double = 0.0,
    f3: Double = 0.0,
    tc: Measured,
    pc: Measured,
    omega: Measured,
    t: Measured,
    p: Measured,
    phase: Phase,
): Array<UncertainResult> =
    JavaCubiceos.lnPhiAlpha(family, form, f1, f2, f3, tc, pc, omega, t, p, phase)

/**
 * Calls the C function rm_cubiceos_ln_phi_alpha_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param family the plain argument family
 * @param form the plain argument form
 * @param f1 the plain argument f1
 * @param f2 the plain argument f2
 * @param f3 the plain argument f3
 * @param phase the plain argument phase
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun lnPhiAlphaPropagate(
    family: Family,
    form: Int = 0,
    f1: Double = 0.0,
    f2: Double = 0.0,
    f3: Double = 0.0,
    phase: Phase,
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Array<UncertainResult> =
    JavaCubiceos.lnPhiAlphaPropagate(family, form, f1, f2, f3, phase, value, stdDev, corr)

/**
 * Calls the C function rm_cubiceos_saturation_pressure_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param family the plain argument family
 * @param tc the input
 * @param pc the input
 * @param omega the input
 * @param t the input
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun saturationPressure(
    family: Family,
    tc: Measured,
    pc: Measured,
    omega: Measured,
    t: Measured,
): UncertainResult =
    JavaCubiceos.saturationPressure(family, tc, pc, omega, t)

/**
 * Calls the C function rm_cubiceos_saturation_pressure_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param family the plain argument family
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun saturationPressurePropagate(
    family: Family,
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): UncertainResult =
    JavaCubiceos.saturationPressurePropagate(family, value, stdDev, corr)

/**
 * Calls the C function rm_cubiceos_saturation_temperature_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param family the plain argument family
 * @param tc the input
 * @param pc the input
 * @param omega the input
 * @param p the input
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun saturationTemperature(
    family: Family,
    tc: Measured,
    pc: Measured,
    omega: Measured,
    p: Measured,
): UncertainResult =
    JavaCubiceos.saturationTemperature(family, tc, pc, omega, p)

/**
 * Calls the C function rm_cubiceos_saturation_temperature_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param family the plain argument family
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun saturationTemperaturePropagate(
    family: Family,
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): UncertainResult =
    JavaCubiceos.saturationTemperaturePropagate(family, value, stdDev, corr)

/**
 * Calls the C function rm_cubiceos_saturation_z_propagate with measured inputs, in the order of the plain call.
 * One System.Logger WARNING is written when a result is near a limit.
 * @param family the plain argument family
 * @param tc the input
 * @param pc the input
 * @param omega the input
 * @param t the input
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun saturationZ(
    family: Family,
    tc: Measured,
    pc: Measured,
    omega: Measured,
    t: Measured,
): Array<UncertainResult> =
    JavaCubiceos.saturationZ(family, tc, pc, omega, t)

/**
 * Calls the C function rm_cubiceos_saturation_z_propagate with arrays of values and standard deviations.
 * The correlation matrix is square with one row per input; null means no correlation.
 * @param family the plain argument family
 * @param value values of the inputs
 * @param stdDev standard deviations of the inputs
 * @param corr correlation matrix, or null
 * @return the result with its uncertainty
 * @throws CubicEosException when the library rejects the input
 */
public fun saturationZPropagate(
    family: Family,
    value: DoubleArray,
    stdDev: DoubleArray,
    corr: Array<DoubleArray>? = null,
): Array<UncertainResult> =
    JavaCubiceos.saturationZPropagate(family, value, stdDev, corr)

/**
 * Calls rm_cubiceos_ph_flash: finds the temperature and split at a pressure and a molar enthalpy.
 * @param mixture the mixture
 * @param z feed amounts
 * @param coefficients ideal-gas Cp coefficients, n equal rows
 * @param reference t_ref, p_ref, h_ref and s_ref of each component
 * @param p pressure, Pa
 * @param target molar enthalpy, J/mol
 * @param tMin lower end of the search interval, K
 * @param tMax upper end of the search interval, K
 * @return the temperature and the flash
 * @throws CubicEosException when the library rejects the input
 */
public fun phFlash(
    mixture: Mixture,
    z: DoubleArray,
    coefficients: DoubleArray,
    reference: DoubleArray,
    p: Double,
    target: Double,
    tMin: Double,
    tMax: Double,
): EnergyFlash =
    JavaCubiceos.phFlash(mixture, z, coefficients, reference, p, target, tMin, tMax)

/**
 * Calls rm_cubiceos_ps_flash: finds the temperature and split at a pressure and a molar entropy.
 * @param mixture the mixture
 * @param z feed amounts
 * @param coefficients ideal-gas Cp coefficients, n equal rows
 * @param reference t_ref, p_ref, h_ref and s_ref of each component
 * @param p pressure, Pa
 * @param target molar entropy, J/(mol K)
 * @param tMin lower end of the search interval, K
 * @param tMax upper end of the search interval, K
 * @return the temperature and the flash
 * @throws CubicEosException when the library rejects the input
 */
public fun psFlash(
    mixture: Mixture,
    z: DoubleArray,
    coefficients: DoubleArray,
    reference: DoubleArray,
    p: Double,
    target: Double,
    tMin: Double,
    tMax: Double,
): EnergyFlash =
    JavaCubiceos.psFlash(mixture, z, coefficients, reference, p, target, tMin, tMax)

/**
 * Calls rm_cubiceos_critical_point.
 * @param mixture the mixture
 * @param z feed amounts
 * @return the critical temperature, pressure and volume
 * @throws CubicEosException when the library rejects the input
 */
public fun criticalPoint(mixture: Mixture, z: DoubleArray): CriticalPoint =
    JavaCubiceos.criticalPoint(mixture, z)

/**
 * Calls rm_cubiceos_critical_point_from.
 * @param mixture the mixture
 * @param z feed amounts
 * @param tGuess start temperature, K
 * @param vGuess start volume, m^3/mol
 * @return the critical temperature, pressure and volume
 * @throws CubicEosException when the library rejects the input
 */
public fun criticalPointFrom(
    mixture: Mixture,
    z: DoubleArray,
    tGuess: Double,
    vGuess: Double,
): CriticalPoint =
    JavaCubiceos.criticalPointFrom(mixture, z, tGuess, vGuess)

/**
 * Calls rm_cubiceos_phase_envelope: follows points of the bubble curve from a start temperature.
 * @param mixture the mixture
 * @param z feed amounts
 * @param t start temperature, K
 * @param points number of points to trace
 * @return the envelope
 * @throws CubicEosException when the library rejects the input
 */
public fun phaseEnvelope(mixture: Mixture, z: DoubleArray, t: Double, points: Int): PhaseEnvelope =
    JavaCubiceos.phaseEnvelope(mixture, z, t, points)

/**
 * Calls rm_cubiceos_phase_envelope_with_options: follows a chosen branch with a chosen step and number of points.
 * @param mixture the mixture
 * @param z feed amounts
 * @param t start temperature, K
 * @param branch the branch
 * @param step largest step in the log coordinates; negative starts with falling temperature
 * @param points number of points to trace
 * @return the envelope
 * @throws CubicEosException when the library rejects the input
 */
public fun phaseEnvelopeWithOptions(
    mixture: Mixture,
    z: DoubleArray,
    t: Double,
    branch: EnvelopeBranch,
    step: Double,
    points: Int,
): PhaseEnvelope =
    JavaCubiceos.phaseEnvelopeWithOptions(mixture, z, t, branch, step, points)

/**
 * Calls rm_cubiceos_full_phase_envelope: follows both branches to the critical point.
 * @param mixture the mixture
 * @param z feed amounts
 * @param t start temperature, K
 * @param step largest step in the log coordinates
 * @param npoints largest number of points of each branch
 * @return the joined envelope
 * @throws CubicEosException when the library rejects the input
 */
public fun fullPhaseEnvelope(
    mixture: Mixture,
    z: DoubleArray,
    t: Double,
    step: Double,
    npoints: Int,
): FullPhaseEnvelope =
    JavaCubiceos.fullPhaseEnvelope(mixture, z, t, step, npoints)
