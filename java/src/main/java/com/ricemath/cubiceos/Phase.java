package com.ricemath.cubiceos;

/** The phase that a root search asks for. */
public enum Phase {
    /** The liquid root. */
    LIQUID(0),
    /** The vapor root. */
    VAPOR(1),
    /** The stable root. */
    STABLE(2);

    private final int code;

    Phase(int code) {
        this.code = code;
    }

    /**
     * The code of the phase in the C library.
     * @return the code
     */
    int code() {
        return code;
    }
}
