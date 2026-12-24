package com.ricemath.cubiceos;

import java.util.Arrays;
import java.util.List;
import java.util.Objects;

/**
 * One output of an uncertainty calculation: an available value or an unavailable output with a reason.
 * @param output the name of the output
 * @param rawValue the value; NaN when the output is unavailable
 * @param stdDev the standard deviation of the value
 * @param gradient the partial derivatives with respect to the inputs
 * @param warnings the warnings of the calculation
 * @param unavailableReason the reason when the output is unavailable, else null
 */
public record UncertainResult(String output, double rawValue, double stdDev, double[] gradient,
        List<String> warnings, String unavailableReason) {
    /** Copies the arrays and lists, so the record cannot change. */
    public UncertainResult {
        gradient = gradient == null ? new double[0] : gradient.clone();
        warnings = warnings == null ? List.of() : List.copyOf(warnings);
    }

    /**
     * An available output.
     * @param output the name
     * @param value the value
     * @param stdDev the standard deviation
     * @param gradient the gradient
     * @param warnings the warnings
     * @return the result
     */
    public static UncertainResult available(String output, double value, double stdDev, double[] gradient,
            List<String> warnings) {
        return new UncertainResult(output, value, stdDev, gradient, warnings, null);
    }

    /**
     * An output that has no value.
     * @param output the name
     * @param reason the reason in plain words
     * @return the result
     */
    public static UncertainResult unavailable(String output, String reason) {
        return new UncertainResult(output, Double.NaN, Double.NaN, null, null, reason);
    }

    /**
     * Whether the output has a value.
     * @return true when available
     */
    public boolean isAvailable() {
        return unavailableReason == null;
    }

    /**
     * The value.
     * @return the value
     * @throws CubicEosException with kind NO_VALUE when the output is unavailable
     */
    public double value() {
        if (!isAvailable()) {
            throw new CubicEosException(ErrorKind.NO_VALUE, -1, 0, new long[] {0, 0, 0},
                    new double[] {0.0, 0.0}, output, unavailableReason);
        }
        return rawValue;
    }

    /**
     * The gradient.
     * @return a copy of the gradient
     */
    @Override
    public double[] gradient() {
        return gradient.clone();
    }

    @Override
    public boolean equals(Object o) {
        return o instanceof UncertainResult r && output.equals(r.output)
                && Double.compare(rawValue, r.rawValue) == 0 && Double.compare(stdDev, r.stdDev) == 0
                && Arrays.equals(gradient, r.gradient) && warnings.equals(r.warnings)
                && Objects.equals(unavailableReason, r.unavailableReason);
    }

    @Override
    public int hashCode() {
        return Objects.hash(output, rawValue, stdDev, Arrays.hashCode(gradient), warnings, unavailableReason);
    }

    @Override
    public String toString() {
        if (!isAvailable()) {
            return output + ": unavailable (" + unavailableReason + ")";
        }
        return output + ": " + rawValue + " +- " + stdDev + ", gradient " + Arrays.toString(gradient)
                + ", warnings " + warnings;
    }
}
