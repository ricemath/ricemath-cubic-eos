package com.ricemath.cubiceos;

/**
 * A measured input: a value and its standard deviation.
 * @param value the measured value
 * @param stdDev the standard deviation, finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Checks the standard deviation. */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new CubicEosException(ErrorKind.INVALID_INPUT, -1, 16, new long[] {0, 0, 0},
                    new double[] {0.0, stdDev}, "std_dev", "must be finite and not negative");
        }
    }

    /**
     * An input with no uncertainty.
     * @param x the value
     * @return the value with a zero standard deviation
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
