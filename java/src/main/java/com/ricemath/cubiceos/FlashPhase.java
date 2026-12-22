package com.ricemath.cubiceos;

/** The phase outcome of a flash. */
public enum FlashPhase {
    /** One liquid phase. */
    LIQUID,
    /** One vapor phase. */
    VAPOR,
    /** Liquid and vapor. */
    TWO_PHASE,
    /** A single phase, trivial solution. */
    SINGLE,
    /** The library gave a code that this binding does not know. */
    UNKNOWN
}
