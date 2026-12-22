package com.ricemath.cubiceos;

/** The kind of an error of the C library. */
public enum ErrorKind {
    /** An input breaks a stated rule. */
    INVALID_INPUT,
    /** The input is valid but no value exists. */
    NO_VALUE,
    /** An iteration did not converge. */
    NO_CONVERGENCE,
    /** A pointer was null. */
    NULL_POINTER,
    /** The library caught a panic. */
    PANIC,
    /** An error that this binding does not know. */
    UNKNOWN_ERROR;

    /**
     * Maps a status code of the C library to its kind.
     * @param status the status code (not zero)
     * @return the kind
     */
    static ErrorKind of(int status) {
        return switch (status & 255) {
            case 1 -> INVALID_INPUT;
            case 2 -> NO_VALUE;
            case 3 -> NO_CONVERGENCE;
            case 4 -> NULL_POINTER;
            case 5 -> PANIC;
            default -> UNKNOWN_ERROR;
        };
    }
}
