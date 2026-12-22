package com.ricemath.cubiceos;

import java.util.ArrayList;
import java.util.List;

/** Rejected input throws, the version is readable, and four threads get the same answers. */
public final class ErrorTest {
    private ErrorTest() {}

    static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    public static void main(String[] args) throws Exception {
        check(!Cubiceos.version().isEmpty(), "version");
        CubicEosException e = null;
        try {
            Cubiceos.pureB(Family.PR, new Cubiceos.Component(-1.0, 5e6, 0.1));
        } catch (CubicEosException caught) {
            e = caught;
        }
        check(e != null, "a negative critical temperature must throw");
        check(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
        check(e.argumentPosition() == 1, "position " + e.argumentPosition());
        check(!e.field().isEmpty() && !e.reason().isEmpty(), "field and reason");
        System.out.println("error: " + e.getMessage());
        e = null;
        try {
            Cubiceos.rachfordRice(new double[] {0.5, 0.5}, new double[] {1.0});
        } catch (CubicEosException caught) {
            e = caught;
        }
        check(e != null && e.kind() == ErrorKind.INVALID_INPUT, "length mismatch must throw");
        check(!e.field().isEmpty(), "field in the detail");
        e = null;
        try {
            Cubiceos.rachfordRice((float[]) null, (float[]) null);
        } catch (NullPointerException caught) {
            e = null;
        } catch (CubicEosException caught) {
            e = caught;
        }
        check(e == null, "null array is a NullPointerException");
        Cubiceos.Component c1 = new Cubiceos.Component(190.6, 4.599e6, 0.011);
        Cubiceos.Component c2 = new Cubiceos.Component(305.3, 4.872e6, 0.099);
        Cubiceos.Mixture mix = new Cubiceos.Mixture(Family.PR, new Cubiceos.Component[] {c1, c2}, null);
        double[] z = {0.5, 0.5};
        Cubiceos.Flash expected = Cubiceos.ptFlash(mix, z, 250.0, 2e6);
        double expectedA = Cubiceos.pureA(Family.PR, c1, 250.0);
        List<Thread> threads = new ArrayList<>();
        List<Throwable> failures = new ArrayList<>();
        for (int i = 0; i < 4; i++) {
            Thread t = new Thread(() -> {
                try {
                    for (int k = 0; k < 500; k++) {
                        Cubiceos.Flash got = Cubiceos.ptFlash(mix, z, 250.0, 2e6);
                        check(got.equals(expectedFlash(expected, got)), "flash differs");
                        check(Cubiceos.pureA(Family.PR, c1, 250.0) == expectedA, "pureA differs");
                    }
                } catch (Throwable ex) {
                    synchronized (failures) {
                        failures.add(ex);
                    }
                }
            });
            threads.add(t);
            t.start();
        }
        for (Thread t : threads) {
            t.join();
        }
        check(failures.isEmpty(), "threads: " + failures);
        System.out.println("ErrorTest: passed (4 threads)");
    }

    private static Cubiceos.Flash expectedFlash(Cubiceos.Flash e, Cubiceos.Flash got) {
        boolean same = e.v() == got.v() && e.zLiquid() == got.zLiquid() && e.zVapor() == got.zVapor()
                && e.phase() == got.phase() && e.iterations() == got.iterations()
                && java.util.Arrays.equals(e.x(), got.x()) && java.util.Arrays.equals(e.y(), got.y());
        return same ? got : e;
    }
}
