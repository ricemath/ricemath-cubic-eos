package com.ricemath.cubiceos;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.System.Logger;
import java.util.List;

/** Calls the _propagate functions of the C library. Not part of the public interface. */
final class Propagation {
    private static final Logger LOG = System.getLogger("com.ricemath.cubiceos");

    private Propagation() {}

    static double[] values(Measured... in) {
        double[] v = new double[in.length];
        for (int i = 0; i < in.length; i++) {
            v[i] = java.util.Objects.requireNonNull(in[i], "measured input").value();
        }
        return v;
    }

    static double[] deviations(Measured... in) {
        double[] v = new double[in.length];
        for (int i = 0; i < in.length; i++) {
            v[i] = in[i].stdDev();
        }
        return v;
    }

    private static CubicEosException bad(ErrorKind kind, String field, String reason) {
        return new CubicEosException(kind, -1, 0, new long[] {0, 0, 0}, new double[] {0.0, 0.0}, field, reason);
    }

    /** Calls one C function. sig describes the leading plain arguments (i int, d double). */
    static UncertainResult[] run(String fn, String sig, Object[] lead, String[] outputs, String[] names,
            double[] value, double[] stdDev, double[][] corr) {
        int n = names.length;
        if (value == null || stdDev == null || value.length != n || stdDev.length != n) {
            throw bad(ErrorKind.INVALID_INPUT, "value", "needs " + n + " values and " + n + " standard deviations");
        }
        double[] flat = null;
        if (corr != null) {
            flat = new double[n * n];
            if (corr.length != n) {
                throw bad(ErrorKind.BAD_CORRELATION, "corr", "needs " + n + " rows");
            }
            for (int i = 0; i < n; i++) {
                if (corr[i] == null || corr[i].length != n) {
                    throw bad(ErrorKind.BAD_CORRELATION, "corr", "row " + i + " needs " + n + " entries");
                }
                System.arraycopy(corr[i], 0, flat, i * n, n);
            }
        }
        int m = outputs.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment v = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, value);
            MemorySegment s = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, stdDev);
            MemorySegment c = flat == null ? MemorySegment.NULL : arena.allocateFrom(ValueLayout.JAVA_DOUBLE, flat);
            MemorySegment ov = arena.allocate(8L * m, 8);
            MemorySegment os = arena.allocate(8L * m, 8);
            MemorySegment og = arena.allocate(8L * m * n, 8);
            MemorySegment note = arena.allocate(4, 4);
            Object[] all = new Object[lead.length + 8];
            System.arraycopy(lead, 0, all, 0, lead.length);
            int k = lead.length;
            all[k++] = v;
            all[k++] = s;
            all[k++] = c;
            all[k++] = ov;
            all[k++] = os;
            all[k++] = og;
            all[k++] = note;
            all[k] = detail;
            int rc = Native.call(fn, sig + "pppppppp", all);
            Native.check(rc, detail);
            int code = note.get(ValueLayout.JAVA_INT, 0);
            int kind = code & 255;
            int pos = (code >> 8) - 1;
            String where = pos >= 0 && pos < n ? names[pos] : "input";
            List<String> warnings = kind == 1 ? List.of("near_limit: " + where) : List.of();
            UncertainResult[] out = new UncertainResult[m];
            for (int i = 0; i < m; i++) {
                double val = ov.getAtIndex(ValueLayout.JAVA_DOUBLE, i);
                if (Double.isNaN(val)) {
                    out[i] = UncertainResult.unavailable(outputs[i], kind == 2
                            ? "unavailable near input " + where : "no value for this output");
                    continue;
                }
                double[] g = new double[n];
                for (int j = 0; j < n; j++) {
                    g[j] = og.getAtIndex(ValueLayout.JAVA_DOUBLE, (long) i * n + j);
                }
                out[i] = UncertainResult.available(outputs[i], val, os.getAtIndex(ValueLayout.JAVA_DOUBLE, i), g,
                        warnings);
            }
            if (kind == 1) {
                LOG.log(Logger.Level.WARNING, "{0}: near_limit at input {1}", fn, where);
            }
            return out;
        }
    }
}
