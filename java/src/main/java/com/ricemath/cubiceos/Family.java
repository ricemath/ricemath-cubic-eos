package com.ricemath.cubiceos;

/** The family of a cubic equation of state. */
public enum Family {
    /** van der Waals. */
    VAN_DER_WAALS(0),
    /** Soave-Redlich-Kwong. */
    SRK(1),
    /** Peng-Robinson. */
    PR(2),
    /** Peng-Robinson, 1978 form. */
    PR78(3);

    private final int code;

    Family(int code) {
        this.code = code;
    }

    /**
     * The code of the family in the C library.
     * @return the code
     */
    int code() {
        return code;
    }
}
