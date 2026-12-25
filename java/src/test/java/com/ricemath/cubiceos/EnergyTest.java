package com.ricemath.cubiceos;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/** Replays the reference data of the PH and PS flash, the critical point and the phase envelope, read in place. */
public final class EnergyTest {
    private static final double EPS64 = Math.ulp(1.0);
    private static Path root;

    private EnergyTest() {}

    private static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    private static double[] list(String text, String separator) {
        return text.equals("-") ? new double[0] : Arrays.stream(text.split(separator)).mapToDouble(Double::parseDouble).toArray();
    }

    private static List<String[]> rows(String name) throws Exception {
        List<String[]> rows = new ArrayList<>();
        for (String line : Files.readAllLines(root.resolve("tests/data").resolve(name))) {
            if (!line.startsWith("#")) {
                rows.add(line.split("\t"));
            }
        }
        rows.remove(0);
        return rows;
    }

    private static Cubiceos.Mixture mixture(double code, double family, double[][] feed) throws Exception {
        Map<String, double[]> fields = new HashMap<>();
        List<String> lines = Files.readAllLines(root.resolve("tests/fixtures/cases.tsv"));
        for (String line : lines.stream().filter(l -> !l.startsWith("#")).skip(1).toList()) {
            String[] f = line.split("\t");
            if (Double.parseDouble(f[0]) == code) {
                fields.put(f[1], list(f[2], ","));
            }
        }
        double[] tc = fields.get("tc");
        Cubiceos.Component[] comps = new Cubiceos.Component[tc.length];
        for (int i = 0; i < tc.length; i++) {
            comps[i] = new Cubiceos.Component(tc[i], fields.get("pc")[i], fields.get("omega")[i]);
        }
        feed[0] = fields.get("x");
        double[] kij = fields.get("kij");
        return new Cubiceos.Mixture(Family.values()[(int) family], comps, kij.length == 0 ? null : kij);
    }

    private static void close(double got, double want, double relative, double absolute, String what) {
        check(Math.abs(got - want) <= absolute + relative * Math.abs(want), what + ": " + got + " differs from " + want);
    }

    private static void flash() throws Exception {
        int count = 0;
        for (String[] f : rows("flash_energy.tsv")) {
            double[][] feed = new double[1][];
            Cubiceos.Mixture mix = mixture(Double.parseDouble(f[2]), Double.parseDouble(f[1]), feed);
            double[] z = feed[0];
            int n = z.length;
            double[] coef = new double[3 * n];
            double[] ref = new double[4 * n];
            for (int i = 0; i < n; i++) {
                System.arraycopy(new double[] {30.0 + 5.0 * i, 0.01, 0.00001}, 0, coef, 3 * i, 3);
                System.arraycopy(new double[] {300.0, 1e5, 100.0 * i, i}, 0, ref, 4 * i, 4);
            }
            double t = Double.parseDouble(f[4]);
            double p = Double.parseDouble(f[5]);
            double target = Double.parseDouble(f[6]);
            Cubiceos.EnergyFlash r = f[0].equals("ps_flash")
                    ? Cubiceos.psFlash(mix, z, coef, ref, p, target, 0.95 * t, 1.05 * t)
                    : Cubiceos.phFlash(mix, z, coef, ref, p, target, 0.95 * t, 1.05 * t);
            close(r.t(), t, 2e-8, 1e-8, f[0] + " T");
            close(r.flash().v(), Double.parseDouble(f[8]), 2e-8, 1e-8, f[0] + " v");
            close(r.flash().zLiquid(), Double.parseDouble(f[9]), 2e-8, 1e-8, f[0] + " zl");
            close(r.flash().zVapor(), Double.parseDouble(f[10]), 2e-8, 1e-8, f[0] + " zv");
            double[] x = list(f[11], "~");
            double[] y = list(f[12], "~");
            for (int i = 0; i < n; i++) {
                close(r.flash().x()[i], x[i], 2e-8, 1e-8, f[0] + " x");
                close(r.flash().y()[i], y[i], 2e-8, 1e-8, f[0] + " y");
            }
            count++;
        }
        check(count == 64, "flash rows: " + count);
    }

    private static void critical() throws Exception {
        int count = 0;
        for (String[] f : rows("critical_replay.tsv")) {
            boolean full = f[0].equals("full_phase_envelope") && f[1].equals("2") && f[2].equals("2");
            if (!(f[0].equals("critical_point") || f[0].equals("critical_point_from") || full)) {
                continue;
            }
            double[][] feed = new double[1][];
            Cubiceos.Mixture mix = mixture(Double.parseDouble(f[2]), Double.parseDouble(f[1]), feed);
            double[] want = {Double.parseDouble(f[3]), Double.parseDouble(f[4]), Double.parseDouble(f[5])};
            Cubiceos.CriticalPoint c = switch (f[0]) {
                case "critical_point" -> Cubiceos.criticalPoint(mix, feed[0]);
                case "critical_point_from" -> Cubiceos.criticalPointFrom(mix, feed[0], want[0] * 1.01, want[2] * 1.01);
                default -> Cubiceos.fullPhaseEnvelope(mix, feed[0], 250.0, 1.0 / 32.0, 400).critical();
            };
            close(c.t(), want[0], 1e-5, 0, f[0] + " T");
            close(c.p(), want[1], 1e-5, 0, f[0] + " P");
            close(c.v(), want[2], 1e-5, 0, f[0] + " V");
            count++;
        }
        check(count == 13, "critical rows: " + count);
    }

    private static void envelope() throws Exception {
        Map<String, List<String[]>> groups = new LinkedHashMap<>();
        for (String[] f : rows("envelope.tsv")) {
            if (f[0].startsWith("phase_envelope") && f[4].equals("64")) {
                groups.computeIfAbsent(f[0] + "/" + f[1] + "/" + f[3], k -> new ArrayList<>()).add(f);
            }
        }
        for (List<String[]> group : groups.values()) {
            String[] first = group.get(0);
            double[][] feed = new double[1][];
            Cubiceos.Mixture mix = mixture(2, Double.parseDouble(first[1]), feed);
            double[] z = feed[0];
            Cubiceos.PhaseEnvelope r = first[0].equals("phase_envelope")
                    ? Cubiceos.phaseEnvelope(mix, z, 180.0, 8)
                    : Cubiceos.phaseEnvelopeWithOptions(mix, z, 180.0, first[3].equals("0") ? Cubiceos.EnvelopeBranch.BUBBLE : Cubiceos.EnvelopeBranch.DEW, 1.0 / 32.0, 8);
            check(r.points().length == 8, "envelope points " + r.points().length);
            for (String[] f : group) {
                int i = Integer.parseInt(f[5]);
                double[] actual = new double[2 + z.length];
                actual[0] = r.points()[i].t();
                actual[1] = r.points()[i].p();
                System.arraycopy(r.incipient(), i * z.length, actual, 2, z.length);
                for (int column : new int[] {7, 8}) {
                    double[] want = list(f[column], ",");
                    for (int k = 0; k < want.length; k++) {
                        close(actual[k], want[k], 32768.0 * EPS64, 0, first[0] + " " + i);
                    }
                }
            }
        }
        check(groups.size() == 9, "envelope groups: " + groups.size());
    }

    private static void expectError(Runnable call, String what) {
        try {
            call.run();
        } catch (CubicEosException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT || e.kind() == ErrorKind.NO_VALUE || e.kind() == ErrorKind.NO_CONVERGENCE, what + " kind " + e.kind());
            return;
        }
        throw new AssertionError(what + ": no exception");
    }

    private static void invalid() throws Exception {
        double[][] feed = new double[1][];
        Cubiceos.Mixture mix = mixture(2, 2, feed);
        double[] z = feed[0];
        double[] coef = {30.0, 0.01, 0.00001, 35.0, 0.01, 0.00001};
        double[] ref = {300.0, 1e5, 0.0, 0.0, 300.0, 1e5, 100.0, 1.0};
        expectError(() -> Cubiceos.phFlash(mix, z, coef, ref, 2e6, -4000.0, 400.0, 250.0), "ph_flash");
        expectError(() -> Cubiceos.psFlash(mix, z, coef, ref, -1.0, 0.0, 250.0, 400.0), "ps_flash");
        expectError(() -> Cubiceos.criticalPoint(mix, new double[] {1.0}), "critical_point");
        expectError(() -> Cubiceos.criticalPointFrom(mix, z, -1.0, 1e-4), "critical_point_from");
        expectError(() -> Cubiceos.phaseEnvelope(mix, z, 180.0, 0), "phase_envelope");
        expectError(() -> Cubiceos.phaseEnvelopeWithOptions(mix, z, 180.0, Cubiceos.EnvelopeBranch.DEW, 0.0, 8), "phase_envelope_with_options");
        expectError(() -> Cubiceos.fullPhaseEnvelope(mix, z, 250.0, 2.0, 400), "full_phase_envelope");
        check(Cubiceos.omegaA(Family.PR) > 0.0, "the process goes on after an error");
    }

    public static void main(String[] args) throws Exception {
        root = Path.of(args[0]);
        flash();
        critical();
        envelope();
        invalid();
        System.out.println("energy: all passed");
    }
}
