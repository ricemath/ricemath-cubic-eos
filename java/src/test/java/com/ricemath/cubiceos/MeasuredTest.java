package com.ricemath.cubiceos;

import java.util.List;

/** Measured inputs and uncertainty result records. */
public final class MeasuredTest {
    private MeasuredTest() {}

    static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    static CubicEosException thrown(Runnable r) {
        try {
            r.run();
        } catch (CubicEosException e) {
            return e;
        }
        return null;
    }

    public static void main(String[] args) {
        Measured m = new Measured(3.5, 0.25);
        check(m.value() == 3.5 && m.stdDev() == 0.25, "construct");
        Measured x = Measured.exact(7.0);
        check(x.value() == 7.0 && x.stdDev() == 0.0, "exact");
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            CubicEosException e = thrown(() -> new Measured(1.0, bad));
            check(e != null && e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("std_dev"),
                    "bad std_dev " + bad);
            check(e.hasFoundValue(), "found value");
        }
        UncertainResult r = UncertainResult.available("z", 0.9, 0.01, new double[] {1.0, 2.0},
                List.of("near critical"));
        check(r.isAvailable() && r.value() == 0.9 && r.stdDev() == 0.01, "available");
        check(r.gradient().length == 2 && r.warnings().equals(List.of("near critical")), "gradient, warnings");
        check(r.toString().contains("near critical"), "toString " + r);
        UncertainResult u = UncertainResult.unavailable("fugacity", "no vapor root");
        check(!u.isAvailable(), "unavailable");
        CubicEosException e = thrown(u::value);
        check(e != null && e.kind() == ErrorKind.NO_VALUE && e.field().equals("fugacity")
                && e.reason().equals("no vapor root") && e.getMessage().contains("no vapor root"),
                "unavailable read");
        System.out.println("MeasuredTest: passed");
    }
}
