// DO NOT EDIT. This file is written by tools/gen_kotlin.py from the Java sources.
// Change the Java package or the tool, then run the tool again.
// It is a thin layer: no calculation and no native call of its own.

package com.ricemath.cubiceos.kotlin

import com.ricemath.cubiceos.Cubiceos as JavaCubiceos

/** The type `Family` of the Java package. */
public typealias Family = com.ricemath.cubiceos.Family

/** The type `Phase` of the Java package. */
public typealias Phase = com.ricemath.cubiceos.Phase

/** The type `FlashPhase` of the Java package. */
public typealias FlashPhase = com.ricemath.cubiceos.FlashPhase

/** The type `Measured` of the Java package. */
public typealias Measured = com.ricemath.cubiceos.Measured

/** The type `UncertainResult` of the Java package. */
public typealias UncertainResult = com.ricemath.cubiceos.UncertainResult

/** The type `CubicEosException` of the Java package. */
public typealias CubicEosException = com.ricemath.cubiceos.CubicEosException

/** The type `ErrorKind` of the Java package. */
public typealias ErrorKind = com.ricemath.cubiceos.ErrorKind

/** The type `Cubiceos` of the Java class `Cubiceos`. */
public typealias Cubiceos = JavaCubiceos.Cubiceos

/** The type `Component` of the Java class `Cubiceos`. */
public typealias Component = JavaCubiceos.Component

/** The type `ComponentF32` of the Java class `Cubiceos`. */
public typealias ComponentF32 = JavaCubiceos.ComponentF32

/** The type `Mixture` of the Java class `Cubiceos`. */
public typealias Mixture = JavaCubiceos.Mixture

/** The type `MixtureF32` of the Java class `Cubiceos`. */
public typealias MixtureF32 = JavaCubiceos.MixtureF32

/** The type `MixParams` of the Java class `Cubiceos`. */
public typealias MixParams = JavaCubiceos.MixParams

/** The type `MixParamsF32` of the Java class `Cubiceos`. */
public typealias MixParamsF32 = JavaCubiceos.MixParamsF32

/** The type `Reduced` of the Java class `Cubiceos`. */
public typealias Reduced = JavaCubiceos.Reduced

/** The type `ReducedF32` of the Java class `Cubiceos`. */
public typealias ReducedF32 = JavaCubiceos.ReducedF32

/** The type `Roots` of the Java class `Cubiceos`. */
public typealias Roots = JavaCubiceos.Roots

/** The type `RootsF32` of the Java class `Cubiceos`. */
public typealias RootsF32 = JavaCubiceos.RootsF32

/** The type `Flash` of the Java class `Cubiceos`. */
public typealias Flash = JavaCubiceos.Flash

/** The type `FlashF32` of the Java class `Cubiceos`. */
public typealias FlashF32 = JavaCubiceos.FlashF32

/** The type `PhaseCompositions` of the Java class `Cubiceos`. */
public typealias PhaseCompositions = JavaCubiceos.PhaseCompositions

/** The type `PhaseCompositionsF32` of the Java class `Cubiceos`. */
public typealias PhaseCompositionsF32 = JavaCubiceos.PhaseCompositionsF32

/** The type `Stability` of the Java class `Cubiceos`. */
public typealias Stability = JavaCubiceos.Stability

/** The type `StabilityF32` of the Java class `Cubiceos`. */
public typealias StabilityF32 = JavaCubiceos.StabilityF32

/** The type `VaporFraction` of the Java class `Cubiceos`. */
public typealias VaporFraction = JavaCubiceos.VaporFraction

/** The type `VaporFractionF32` of the Java class `Cubiceos`. */
public typealias VaporFractionF32 = JavaCubiceos.VaporFractionF32

/** The type `WilsonFlash` of the Java class `Cubiceos`. */
public typealias WilsonFlash = JavaCubiceos.WilsonFlash

/** The type `WilsonFlashF32` of the Java class `Cubiceos`. */
public typealias WilsonFlashF32 = JavaCubiceos.WilsonFlashF32

/** The type `BubblePressure` of the Java class `Cubiceos`. */
public typealias BubblePressure = JavaCubiceos.BubblePressure

/** The type `BubblePressureF32` of the Java class `Cubiceos`. */
public typealias BubblePressureF32 = JavaCubiceos.BubblePressureF32

/** The type `DewPressure` of the Java class `Cubiceos`. */
public typealias DewPressure = JavaCubiceos.DewPressure

/** The type `DewPressureF32` of the Java class `Cubiceos`. */
public typealias DewPressureF32 = JavaCubiceos.DewPressureF32

/** The type `EnergyFlash` of the Java class `Cubiceos`. */
public typealias EnergyFlash = JavaCubiceos.EnergyFlash

/** The type `CriticalPoint` of the Java class `Cubiceos`. */
public typealias CriticalPoint = JavaCubiceos.CriticalPoint

/** The type `EnvelopePoint` of the Java class `Cubiceos`. */
public typealias EnvelopePoint = JavaCubiceos.EnvelopePoint

/** The type `EnvelopeBranch` of the Java class `Cubiceos`. */
public typealias EnvelopeBranch = JavaCubiceos.EnvelopeBranch

/** The type `PhaseEnvelope` of the Java class `Cubiceos`. */
public typealias PhaseEnvelope = JavaCubiceos.PhaseEnvelope

/** The type `FullPhaseEnvelope` of the Java class `Cubiceos`. */
public typealias FullPhaseEnvelope = JavaCubiceos.FullPhaseEnvelope

/**
 * Make one component.
 * @param tc critical temperature, K
 * @param pc critical pressure, Pa
 * @param omega acentric factor
 */
public fun component(tc: Double, pc: Double, omega: Double): Component =
    Component(tc, pc, omega)

/**
 * Make a mixture.
 * @param family model family
 * @param comps the components
 * @param kij interaction parameters, n by n, row by row, or null for none
 */
public fun mixture(family: Family, comps: Array<Component>, kij: DoubleArray? = null): Mixture =
    Mixture(family, comps, kij)

/**
 * Make a measured number.
 * @param value the value
 * @param stdDev the standard deviation, zero for an exact number
 */
public fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)
