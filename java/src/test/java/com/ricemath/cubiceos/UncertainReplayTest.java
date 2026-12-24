package com.ricemath.cubiceos;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Replays every row of the uncertainty reference table through the measured Java overloads. */
public final class UncertainReplayTest {
    private UncertainReplayTest() {}

    static boolean close(double a, double b, double rel) {
        return Math.abs(a - b) <= rel * Math.max(Math.abs(a), Math.abs(b)) + 1e-300;
    }

    static double[] numbers(String text) {
        String[] parts = text.split(",");
        double[] out = new double[parts.length];
        for (int i = 0; i < parts.length; i++) {
            out[i] = Double.parseDouble(parts[i]);
        }
        return out;
    }

    /** Pick the result that the row names. */
    static UncertainResult pick(String name, String output, UncertainResult[] rs, double value) {
        if (name.equals("z_roots")) {
            UncertainResult best = null;
            for (UncertainResult r : rs) {
                if (r.isAvailable() && (best == null || Math.abs(r.value() - value) < Math.abs(best.value() - value))) {
                    best = r;
                }
            }
            return best;
        }
        int index = 0;
        switch (output) {
            case "z_v", "d1", "z" -> index = rs.length > 1 ? 1 : 0;
            case "d2" -> index = 2;
            default -> index = 0;
        }
        return rs[index];
    }

    static UncertainResult[] call(String name, Family fam, String form, Phase ph, Measured[] m) {
        int code = 0;
        double f1 = 0.0;
        double f2 = 0.0;
        double f3 = 0.0;
        if (form.startsWith("twu") || form.startsWith("mc")) {
            code = form.startsWith("twu") ? 1 : 2;
            double[] c = numbers(form.substring(form.indexOf(':') + 1));
            f1 = c[0];
            f2 = c[1];
            f3 = c[2];
        }
        return switch (name) {
            case "pure_b" -> one(Cubiceos.pureB(fam, m[0], m[1], m[2]));
            case "wilson_k" -> one(Cubiceos.wilsonK(m[0], m[1], m[2], m[3], m[4]));
            case "wilson_ln_k" -> one(Cubiceos.wilsonLnK(m[0], m[1], m[2], m[3], m[4]));
            case "wilson_pressure" -> one(Cubiceos.wilsonPressure(m[0], m[1], m[2], m[3]));
            case "ln_phi_shift" -> one(Cubiceos.lnPhiShift(m[0], m[1], m[2]));
            case "z_roots" -> Cubiceos.zRoots(fam, m[0], m[1]);
            case "z_phase" -> one(Cubiceos.zPhase(fam, m[0], m[1], ph));
            case "alpha_derivs" -> Cubiceos.alphaDerivs(code, f1, f2, f3, m[0], m[1]);
            case "pure_a_derivs" -> Cubiceos.pureADerivs(fam, code, f1, f2, f3, m[0], m[1], m[2], m[3]);
            case "pressure_alpha" -> one(Cubiceos.pressureAlpha(fam, code, f1, f2, f3, m[0], m[1], m[2], m[3], m[4]));
            case "z_alpha" -> one(Cubiceos.zAlpha(fam, code, f1, f2, f3, m[0], m[1], m[2], m[3], m[4], ph));
            case "ln_phi_alpha" -> Cubiceos.lnPhiAlpha(fam, code, f1, f2, f3, m[0], m[1], m[2], m[3], m[4], ph);
            case "saturation_pressure" -> one(Cubiceos.saturationPressure(fam, m[0], m[1], m[2], m[3]));
            case "saturation_temperature" -> one(Cubiceos.saturationTemperature(fam, m[0], m[1], m[2], m[3]));
            case "saturation_z" -> Cubiceos.saturationZ(fam, m[0], m[1], m[2], m[3]);
            default -> throw new AssertionError("unknown function " + name);
        };
    }

    static UncertainResult[] one(UncertainResult r) {
        return new UncertainResult[] {r};
    }

    public static void main(String[] args) throws Exception {
        List<String> lines = Files.readAllLines(Path.of(args[0]));
        int count = 0;
        for (String line : lines) {
            if (line.startsWith("#") || line.startsWith("function")) {
                continue;
            }
            String[] row = line.split("\t");
            String name = row[0];
            Family fam = Family.values()[Integer.parseInt(row[1])];
            Phase ph = row[3].equals("-") ? null : (row[3].equals("0") ? Phase.LIQUID : Phase.VAPOR);
            double[] xs = numbers(row[4]);
            double value = Double.parseDouble(row[6]);
            double[] grad = numbers(row[7]);
            Measured[] m = new Measured[xs.length];
            double[] sd = new double[xs.length];
            for (int i = 0; i < xs.length; i++) {
                sd[i] = Math.abs(xs[i]) * 1e-6 + 1e-12;
                m[i] = new Measured(xs[i], sd[i]);
            }
            UncertainResult r = pick(name, row[5], call(name, fam, row[2], ph, m), value);
            String id = name + " " + row[1] + " " + row[2] + " " + row[3] + " " + row[4] + " " + row[5];
            if (r == null || !r.isAvailable()) {
                throw new AssertionError("unavailable: " + id);
            }
            if (!close(r.value(), value, 1e-9)) {
                throw new AssertionError("value " + r.value() + " vs " + value + " for " + id);
            }
            double[] g = r.gradient();
            double var = 0.0;
            for (int i = 0; i < grad.length; i++) {
                double have = i < g.length ? g[i] : 0.0;
                double tol = 1e-6 * Math.max(Math.abs(grad[i]), Math.abs(value) / Math.max(Math.abs(xs[i]), 1e-300)) + 1e-14;
                if (Math.abs(have - grad[i]) > tol) {
                    throw new AssertionError("gradient " + i + ": " + have + " vs " + grad[i] + " for " + id);
                }
                var += grad[i] * grad[i] * sd[i] * sd[i];
            }
            double want = Math.sqrt(var);
            if (Math.abs(r.stdDev() - want) > 1e-5 * want + 1e-14) {
                throw new AssertionError("stdDev " + r.stdDev() + " vs " + want + " for " + id);
            }
            count++;
        }
        if (count < 380) {
            throw new AssertionError("only " + count + " rows replayed");
        }
        System.out.println("UncertainReplayTest: passed " + count + " rows");
    }
}
