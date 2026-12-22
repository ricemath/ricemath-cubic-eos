package com.ricemath.cubiceos;

/** The C library rejected a call. It carries the error kind and the fields of the error detail. */
public final class CubicEosException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    private final ErrorKind kind;
    private final int position;
    private final int mask;
    private final long expected;
    private final long found;
    private final long index;
    private final double expectedValue;
    private final double foundValue;
    private final String field;
    private final String reason;

    CubicEosException(ErrorKind kind, int position, int mask, long[] counts, double[] values,
            String field, String reason) {
        super(kind + " at argument " + position + ": " + field + ": " + reason);
        this.kind = kind;
        this.position = position;
        this.mask = mask;
        this.expected = counts[0];
        this.found = counts[1];
        this.index = counts[2];
        this.expectedValue = values[0];
        this.foundValue = values[1];
        this.field = field;
        this.reason = reason;
    }

    /**
     * The kind of the error.
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * The zero-based position of the C argument that the error names.
     * @return the position, or -1 when the library names none
     */
    public int argumentPosition() {
        return position;
    }

    /**
     * The name of the input that the error names.
     * @return the name, empty when none
     */
    public String field() {
        return field;
    }

    /**
     * The reason in plain words.
     * @return the reason, empty when none
     */
    public String reason() {
        return reason;
    }

    /**
     * Whether the expected count is set.
     * @return true when {@link #expected()} is valid
     */
    public boolean hasExpected() {
        return (mask & 1) != 0;
    }

    /**
     * Whether the found count is set.
     * @return true when {@link #found()} is valid
     */
    public boolean hasFound() {
        return (mask & 2) != 0;
    }

    /**
     * Whether the index is set.
     * @return true when {@link #index()} is valid
     */
    public boolean hasIndex() {
        return (mask & 4) != 0;
    }

    /**
     * Whether the expected value is set.
     * @return true when {@link #expectedValue()} is valid
     */
    public boolean hasExpectedValue() {
        return (mask & 8) != 0;
    }

    /**
     * Whether the found value is set.
     * @return true when {@link #foundValue()} is valid
     */
    public boolean hasFoundValue() {
        return (mask & 16) != 0;
    }

    /**
     * The expected count, for example a length.
     * @return the count; valid when {@link #hasExpected()}
     */
    public long expected() {
        return expected;
    }

    /**
     * The count that was found.
     * @return the count; valid when {@link #hasFound()}
     */
    public long found() {
        return found;
    }

    /**
     * The position of the bad value in its array.
     * @return the index; valid when {@link #hasIndex()}
     */
    public long index() {
        return index;
    }

    /**
     * The value that was expected.
     * @return the value; valid when {@link #hasExpectedValue()}
     */
    public double expectedValue() {
        return expectedValue;
    }

    /**
     * The value that was found.
     * @return the value; valid when {@link #hasFoundValue()}
     */
    public double foundValue() {
        return foundValue;
    }
}
