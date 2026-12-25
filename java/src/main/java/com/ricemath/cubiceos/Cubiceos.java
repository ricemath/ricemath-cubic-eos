package com.ricemath.cubiceos;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.Objects;

/**
 * Cubic equations of state for Java, over the C library ricemath_cubic_eos_capi.
 *
 * <p>Units are K, Pa, m^3/mol, Pa m^6/mol^2, J/mol and J/(mol K). Each method that has an f32
 * form in the C library has an overload with float arguments (or a name ending in F32 when no
 * argument tells the two forms apart). A call that the library rejects throws
 * {@link CubicEosException}. Methods keep no state and can run on any number of threads.
 */
public final class Cubiceos {
    private Cubiceos() {}

    /** The largest number of components of a mixture. */
    public static final int MAX_COMPONENTS = 64;
    /** The gas constant in J/(mol K). */
    public static final double GAS_CONSTANT = 8.31446261815324;
    private static final int MIX_WORK = 3;

    /** One component: critical temperature, critical pressure and acentric factor.
     * @param tc critical temperature, K
     * @param pc critical pressure, Pa
     * @param omega acentric factor
     */
    public record Component(double tc, double pc, double omega) {}
    /** One component, f32 form.
     * @param tc critical temperature, K
     * @param pc critical pressure, Pa
     * @param omega acentric factor
     */
    public record ComponentF32(float tc, float pc, float omega) {}
    /** A mixture: family, components and the interaction matrix kij (row-major, or null for none).
     * @param family model family
     * @param comps the components
     * @param kij interaction parameters, n by n, or null
     */
    public record Mixture(Family family, Component[] comps, double[] kij) {}
    /** A mixture, f32 form.
     * @param family model family
     * @param comps the components
     * @param kij interaction parameters, n by n, or null
     */
    public record MixtureF32(Family family, ComponentF32[] comps, float[] kij) {}
/** Result of the matching function.
 * @param a attraction a, Pa m^6/mol^2
 * @param b co-volume b, m^3/mol
 * @param daDt derivative of a with temperature, Pa m^6/(mol^2 K)
 */
public record MixParams(double a, double b, double daDt) {}
/** Result of the matching function (f32 form).
 * @param a attraction a, Pa m^6/mol^2
 * @param b co-volume b, m^3/mol
 * @param daDt derivative of a with temperature, Pa m^6/(mol^2 K)
 */
public record MixParamsF32(float a, float b, float daDt) {}
/** Result of the matching function.
 * @param a reduced attraction
 * @param b reduced co-volume
 */
public record Reduced(double a, double b) {}
/** Result of the matching function (f32 form).
 * @param a reduced attraction
 * @param b reduced co-volume
 */
public record ReducedF32(float a, float b) {}
/** Result of the matching function.
 * @param count number of real roots (1 to 3)
 * @param z the roots, smallest first, length count
 */
public record Roots(int count, double[] z) {}
/** Result of the matching function (f32 form).
 * @param count number of real roots (1 to 3)
 * @param z the roots, smallest first, length count
 */
public record RootsF32(int count, float[] z) {}
/** Result of the matching function.
 * @param v vapor fraction
 * @param zLiquid liquid compressibility
 * @param zVapor vapor compressibility
 * @param phase phase outcome
 * @param iterations iterations used
 * @param x liquid composition
 * @param y vapor composition
 */
public record Flash(double v, double zLiquid, double zVapor, FlashPhase phase, int iterations, double[] x, double[] y) {}
/** Result of the matching function (f32 form).
 * @param v vapor fraction
 * @param zLiquid liquid compressibility
 * @param zVapor vapor compressibility
 * @param phase phase outcome
 * @param iterations iterations used
 * @param x liquid composition
 * @param y vapor composition
 */
public record FlashF32(float v, float zLiquid, float zVapor, FlashPhase phase, int iterations, float[] x, float[] y) {}
/** Result of the matching function.
 * @param x liquid composition
 * @param y vapor composition
 */
public record PhaseCompositions(double[] x, double[] y) {}
/** Result of the matching function (f32 form).
 * @param x liquid composition
 * @param y vapor composition
 */
public record PhaseCompositionsF32(float[] x, float[] y) {}
/** Result of the matching function.
 * @param tm tangent-plane value
 * @param w trial composition
 */
public record Stability(double tm, double[] w) {}
/** Result of the matching function (f32 form).
 * @param tm tangent-plane value
 * @param w trial composition
 */
public record StabilityF32(float tm, float[] w) {}
/** Result of the matching function.
 * @param vaporFraction vapor fraction
 * @param k K values
 */
public record VaporFraction(double vaporFraction, double[] k) {}
/** Result of the matching function (f32 form).
 * @param vaporFraction vapor fraction
 * @param k K values
 */
public record VaporFractionF32(float vaporFraction, float[] k) {}
/** Result of the matching function.
 * @param vaporFraction vapor fraction
 * @param k K values
 * @param x liquid composition
 * @param y vapor composition
 */
public record WilsonFlash(double vaporFraction, double[] k, double[] x, double[] y) {}
/** Result of the matching function (f32 form).
 * @param vaporFraction vapor fraction
 * @param k K values
 * @param x liquid composition
 * @param y vapor composition
 */
public record WilsonFlashF32(float vaporFraction, float[] k, float[] x, float[] y) {}
/** Result of the matching function.
 * @param pressure bubble pressure, Pa
 * @param y vapor composition
 */
public record BubblePressure(double pressure, double[] y) {}
/** Result of the matching function (f32 form).
 * @param pressure bubble pressure, Pa
 * @param y vapor composition
 */
public record BubblePressureF32(float pressure, float[] y) {}
/** Result of the matching function.
 * @param pressure dew pressure, Pa
 * @param x liquid composition
 */
public record DewPressure(double pressure, double[] x) {}
/** Result of the matching function (f32 form).
 * @param pressure dew pressure, Pa
 * @param x liquid composition
 */
public record DewPressureF32(float pressure, float[] x) {}
    private static MemorySegment seg(Arena arena, double[] v) {
        MemorySegment s = arena.allocate(Math.max(8L, (long) v.length * 8), 8);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_DOUBLE, 0, v.length);
        return s;
    }
    private static MemorySegment seg(Arena arena, Component[] cs) {
        MemorySegment s = arena.allocate(Math.max(8L, (long) cs.length * 24), 8);
        for (int i = 0; i < cs.length; i++) {
            Objects.requireNonNull(cs[i], "comps");
            put(s, i * 24L, cs[i]);
        }
        return s;
    }
    private static void put(MemorySegment s, long off, Component c) {
        s.set(ValueLayout.JAVA_DOUBLE, off, c.tc());
        s.set(ValueLayout.JAVA_DOUBLE, off + 8, c.pc());
        s.set(ValueLayout.JAVA_DOUBLE, off + 16, c.omega());
    }
    private static MemorySegment seg(Arena arena, Component c) {
        MemorySegment s = arena.allocate(24, 8);
        put(s, 0, c);
        return s;
    }
    private static MemorySegment seg(Arena arena, Mixture m) {
        Objects.requireNonNull(m, "mixture");
        Objects.requireNonNull(m.family(), "family");
        Objects.requireNonNull(m.comps(), "comps");
        MemorySegment s = arena.allocate(40, 8);
        long nk = m.kij() == null ? 0 : m.kij().length;
        s.set(ValueLayout.ADDRESS, 0, seg(arena, m.comps()));
        s.set(ValueLayout.JAVA_LONG, 8, (long) m.comps().length);
        s.set(ValueLayout.ADDRESS, 16, m.kij() == null ? MemorySegment.NULL : seg(arena, m.kij()));
        s.set(ValueLayout.JAVA_LONG, 24, nk);
        s.set(ValueLayout.JAVA_INT, 32, m.family().code());
        return s;
    }
    private static MemorySegment seg(Arena arena, MixParams p) {
        MemorySegment s = arena.allocate(24, 8);
        s.set(ValueLayout.JAVA_DOUBLE, 0, p.a());
        s.set(ValueLayout.JAVA_DOUBLE, 8, p.b());
        s.set(ValueLayout.JAVA_DOUBLE, 16, p.daDt());
        return s;
    }
    private static double[] read(MemorySegment s, long off, int n) {
        double[] r = new double[n];
        MemorySegment.copy(s, ValueLayout.JAVA_DOUBLE, off, r, 0, n);
        return r;
    }
    private static MemorySegment seg(Arena arena, float[] v) {
        MemorySegment s = arena.allocate(Math.max(8L, (long) v.length * 4), 8);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_FLOAT, 0, v.length);
        return s;
    }
    private static MemorySegment seg(Arena arena, ComponentF32[] cs) {
        MemorySegment s = arena.allocate(Math.max(8L, (long) cs.length * 12), 8);
        for (int i = 0; i < cs.length; i++) {
            Objects.requireNonNull(cs[i], "comps");
            put(s, i * 12L, cs[i]);
        }
        return s;
    }
    private static void put(MemorySegment s, long off, ComponentF32 c) {
        s.set(ValueLayout.JAVA_FLOAT, off, c.tc());
        s.set(ValueLayout.JAVA_FLOAT, off + 4, c.pc());
        s.set(ValueLayout.JAVA_FLOAT, off + 8, c.omega());
    }
    private static MemorySegment seg(Arena arena, ComponentF32 c) {
        MemorySegment s = arena.allocate(12, 8);
        put(s, 0, c);
        return s;
    }
    private static MemorySegment seg(Arena arena, MixtureF32 m) {
        Objects.requireNonNull(m, "mixture");
        Objects.requireNonNull(m.family(), "family");
        Objects.requireNonNull(m.comps(), "comps");
        MemorySegment s = arena.allocate(40, 8);
        long nk = m.kij() == null ? 0 : m.kij().length;
        s.set(ValueLayout.ADDRESS, 0, seg(arena, m.comps()));
        s.set(ValueLayout.JAVA_LONG, 8, (long) m.comps().length);
        s.set(ValueLayout.ADDRESS, 16, m.kij() == null ? MemorySegment.NULL : seg(arena, m.kij()));
        s.set(ValueLayout.JAVA_LONG, 24, nk);
        s.set(ValueLayout.JAVA_INT, 32, m.family().code());
        return s;
    }
    private static MemorySegment seg(Arena arena, MixParamsF32 p) {
        MemorySegment s = arena.allocate(12, 8);
        s.set(ValueLayout.JAVA_FLOAT, 0, p.a());
        s.set(ValueLayout.JAVA_FLOAT, 4, p.b());
        s.set(ValueLayout.JAVA_FLOAT, 8, p.daDt());
        return s;
    }
    private static float[] readF32(MemorySegment s, long off, int n) {
        float[] r = new float[n];
        MemorySegment.copy(s, ValueLayout.JAVA_FLOAT, off, r, 0, n);
        return r;
    }
    private static FlashPhase phaseOf(int code) {
        return switch (code) {
            case 0 -> FlashPhase.LIQUID;
            case 1 -> FlashPhase.VAPOR;
            case 2 -> FlashPhase.TWO_PHASE;
            case 3 -> FlashPhase.SINGLE;
            default -> FlashPhase.UNKNOWN;
        };
    }

    /**
     * Returns the version of the C library.
     * @return the version text
     */
    public static String version() {
        return Native.version();
    }
    /**
     * Calls rm_cubiceos_ln_phi.
     * @param mixture the mixture
     * @param x input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @param z value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double[] lnPhi(Mixture mixture, double[] x, double t, double p, double z) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment outS = arena.allocate(Math.max(8L, (long) mixture.comps().length * 8), 8);
            int rc = Native.call("rm_cubiceos_ln_phi", "ppjdddpjp", mixtureS, xS, (long) x.length, t, p, z, outS, (long) mixture.comps().length, detail);
            Native.check(rc, detail);
            return read(outS, 0, mixture.comps().length);
        }
    }

    /**
     * Calls rm_cubiceos_ln_phi_f32.
     * @param mixture the mixture
     * @param x input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @param z value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float[] lnPhi(MixtureF32 mixture, float[] x, float t, float p, float z) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment outS = arena.allocate(Math.max(8L, (long) mixture.comps().length * 4), 8);
            int rc = Native.call("rm_cubiceos_ln_phi_f32", "ppjfffpjp", mixtureS, xS, (long) x.length, t, p, z, outS, (long) mixture.comps().length, detail);
            Native.check(rc, detail);
            return readF32(outS, 0, mixture.comps().length);
        }
    }

    /**
     * Calls rm_cubiceos_residual_enthalpy.
     * @param mixture the mixture
     * @param x input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @param z value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double residualEnthalpy(Mixture mixture, double[] x, double t, double p, double z) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_residual_enthalpy", "ppjdddpp", mixtureS, xS, (long) x.length, t, p, z, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_residual_enthalpy_f32.
     * @param mixture the mixture
     * @param x input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @param z value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float residualEnthalpy(MixtureF32 mixture, float[] x, float t, float p, float z) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_residual_enthalpy_f32", "ppjfffpp", mixtureS, xS, (long) x.length, t, p, z, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_residual_entropy.
     * @param mixture the mixture
     * @param x input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @param z value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double residualEntropy(Mixture mixture, double[] x, double t, double p, double z) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_residual_entropy", "ppjdddpp", mixtureS, xS, (long) x.length, t, p, z, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_residual_entropy_f32.
     * @param mixture the mixture
     * @param x input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @param z value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float residualEntropy(MixtureF32 mixture, float[] x, float t, float p, float z) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_residual_entropy_f32", "ppjfffpp", mixtureS, xS, (long) x.length, t, p, z, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_residual_gibbs.
     * @param mixture the mixture
     * @param x input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @param z value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double residualGibbs(Mixture mixture, double[] x, double t, double p, double z) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_residual_gibbs", "ppjdddpp", mixtureS, xS, (long) x.length, t, p, z, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_residual_gibbs_f32.
     * @param mixture the mixture
     * @param x input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @param z value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float residualGibbs(MixtureF32 mixture, float[] x, float t, float p, float z) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_residual_gibbs_f32", "ppjfffpp", mixtureS, xS, (long) x.length, t, p, z, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_pressure.
     * @param mixture the mixture
     * @param x input values
     * @param t value in the unit of the function
     * @param v value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double pressure(Mixture mixture, double[] x, double t, double v) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_pressure", "ppjddpp", mixtureS, xS, (long) x.length, t, v, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_pressure_f32.
     * @param mixture the mixture
     * @param x input values
     * @param t value in the unit of the function
     * @param v value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float pressure(MixtureF32 mixture, float[] x, float t, float v) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_pressure_f32", "ppjffpp", mixtureS, xS, (long) x.length, t, v, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_phase_compositions.
     * @param z input values
     * @param k input values
     * @param v value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static PhaseCompositions phaseCompositions(double[] z, double[] k, double v) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            MemorySegment kS = seg(arena, Objects.requireNonNull(k, "k"));
            MemorySegment xS = arena.allocate(Math.max(8L, (long) z.length * 8), 8);
            MemorySegment yS = arena.allocate(Math.max(8L, (long) z.length * 8), 8);
            int rc = Native.call("rm_cubiceos_phase_compositions", "pjpjdppjp", zS, (long) z.length, kS, (long) k.length, v, xS, yS, (long) z.length, detail);
            Native.check(rc, detail);
            return new PhaseCompositions(read(xS, 0, z.length), read(yS, 0, z.length));
        }
    }

    /**
     * Calls rm_cubiceos_phase_compositions_f32.
     * @param z input values
     * @param k input values
     * @param v value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static PhaseCompositionsF32 phaseCompositions(float[] z, float[] k, float v) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            MemorySegment kS = seg(arena, Objects.requireNonNull(k, "k"));
            MemorySegment xS = arena.allocate(Math.max(8L, (long) z.length * 4), 8);
            MemorySegment yS = arena.allocate(Math.max(8L, (long) z.length * 4), 8);
            int rc = Native.call("rm_cubiceos_phase_compositions_f32", "pjpjfppjp", zS, (long) z.length, kS, (long) k.length, v, xS, yS, (long) z.length, detail);
            Native.check(rc, detail);
            return new PhaseCompositionsF32(readF32(xS, 0, z.length), readF32(yS, 0, z.length));
        }
    }

    /**
     * Calls rm_cubiceos_tangent_plane_distance.
     * @param mixture the mixture
     * @param z input values
     * @param w input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double tangentPlaneDistance(Mixture mixture, double[] z, double[] w, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            MemorySegment wS = seg(arena, Objects.requireNonNull(w, "w"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_tangent_plane_distance", "ppjpjddpp", mixtureS, zS, (long) z.length, wS, (long) w.length, t, p, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_tangent_plane_distance_f32.
     * @param mixture the mixture
     * @param z input values
     * @param w input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float tangentPlaneDistance(MixtureF32 mixture, float[] z, float[] w, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            MemorySegment wS = seg(arena, Objects.requireNonNull(w, "w"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_tangent_plane_distance_f32", "ppjpjffpp", mixtureS, zS, (long) z.length, wS, (long) w.length, t, p, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_stability_test.
     * @param mixture the mixture
     * @param z input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static Stability stabilityTest(Mixture mixture, double[] z, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            MemorySegment outS = arena.allocate(Math.max(8L, (long) mixture.comps().length * 8), 8);
            MemorySegment tmS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_stability_test", "ppjddpjpp", mixtureS, zS, (long) z.length, t, p, outS, (long) mixture.comps().length, tmS, detail);
            Native.check(rc, detail);
            return new Stability(tmS.get(ValueLayout.JAVA_DOUBLE, 0), read(outS, 0, mixture.comps().length));
        }
    }

    /**
     * Calls rm_cubiceos_stability_test_f32.
     * @param mixture the mixture
     * @param z input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static StabilityF32 stabilityTest(MixtureF32 mixture, float[] z, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            MemorySegment outS = arena.allocate(Math.max(8L, (long) mixture.comps().length * 4), 8);
            MemorySegment tmS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_stability_test_f32", "ppjffpjpp", mixtureS, zS, (long) z.length, t, p, outS, (long) mixture.comps().length, tmS, detail);
            Native.check(rc, detail);
            return new StabilityF32(tmS.get(ValueLayout.JAVA_FLOAT, 0), readF32(outS, 0, mixture.comps().length));
        }
    }

    /**
     * Calls rm_cubiceos_pt_flash.
     * @param mixture the mixture
     * @param z input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static Flash ptFlash(Mixture mixture, double[] z, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            MemorySegment xS = arena.allocate(Math.max(8L, (long) mixture.comps().length * 8), 8);
            MemorySegment yS = arena.allocate(Math.max(8L, (long) mixture.comps().length * 8), 8);
            MemorySegment outS = arena.allocate(32, 8);
            int rc = Native.call("rm_cubiceos_pt_flash", "ppjddppjpp", mixtureS, zS, (long) z.length, t, p, xS, yS, (long) mixture.comps().length, outS, detail);
            Native.check(rc, detail);
            return new Flash(outS.get(ValueLayout.JAVA_DOUBLE, 0), outS.get(ValueLayout.JAVA_DOUBLE, 8), outS.get(ValueLayout.JAVA_DOUBLE, 16), phaseOf(outS.get(ValueLayout.JAVA_INT, 24)), outS.get(ValueLayout.JAVA_INT, 28), read(xS, 0, mixture.comps().length), read(yS, 0, mixture.comps().length));
        }
    }

    /**
     * Calls rm_cubiceos_pt_flash_f32.
     * @param mixture the mixture
     * @param z input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static FlashF32 ptFlash(MixtureF32 mixture, float[] z, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            MemorySegment xS = arena.allocate(Math.max(8L, (long) mixture.comps().length * 4), 8);
            MemorySegment yS = arena.allocate(Math.max(8L, (long) mixture.comps().length * 4), 8);
            MemorySegment outS = arena.allocate(20, 8);
            int rc = Native.call("rm_cubiceos_pt_flash_f32", "ppjffppjpp", mixtureS, zS, (long) z.length, t, p, xS, yS, (long) mixture.comps().length, outS, detail);
            Native.check(rc, detail);
            return new FlashF32(outS.get(ValueLayout.JAVA_FLOAT, 0), outS.get(ValueLayout.JAVA_FLOAT, 4), outS.get(ValueLayout.JAVA_FLOAT, 8), phaseOf(outS.get(ValueLayout.JAVA_INT, 12)), outS.get(ValueLayout.JAVA_INT, 16), readF32(xS, 0, mixture.comps().length), readF32(yS, 0, mixture.comps().length));
        }
    }

    /**
     * Calls rm_cubiceos_pt_flash_stable.
     * @param mixture the mixture
     * @param z input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static Flash ptFlashStable(Mixture mixture, double[] z, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            MemorySegment xS = arena.allocate(Math.max(8L, (long) mixture.comps().length * 8), 8);
            MemorySegment yS = arena.allocate(Math.max(8L, (long) mixture.comps().length * 8), 8);
            MemorySegment outS = arena.allocate(32, 8);
            int rc = Native.call("rm_cubiceos_pt_flash_stable", "ppjddppjpp", mixtureS, zS, (long) z.length, t, p, xS, yS, (long) mixture.comps().length, outS, detail);
            Native.check(rc, detail);
            return new Flash(outS.get(ValueLayout.JAVA_DOUBLE, 0), outS.get(ValueLayout.JAVA_DOUBLE, 8), outS.get(ValueLayout.JAVA_DOUBLE, 16), phaseOf(outS.get(ValueLayout.JAVA_INT, 24)), outS.get(ValueLayout.JAVA_INT, 28), read(xS, 0, mixture.comps().length), read(yS, 0, mixture.comps().length));
        }
    }

    /**
     * Calls rm_cubiceos_pt_flash_stable_f32.
     * @param mixture the mixture
     * @param z input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static FlashF32 ptFlashStable(MixtureF32 mixture, float[] z, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            MemorySegment xS = arena.allocate(Math.max(8L, (long) mixture.comps().length * 4), 8);
            MemorySegment yS = arena.allocate(Math.max(8L, (long) mixture.comps().length * 4), 8);
            MemorySegment outS = arena.allocate(20, 8);
            int rc = Native.call("rm_cubiceos_pt_flash_stable_f32", "ppjffppjpp", mixtureS, zS, (long) z.length, t, p, xS, yS, (long) mixture.comps().length, outS, detail);
            Native.check(rc, detail);
            return new FlashF32(outS.get(ValueLayout.JAVA_FLOAT, 0), outS.get(ValueLayout.JAVA_FLOAT, 4), outS.get(ValueLayout.JAVA_FLOAT, 8), phaseOf(outS.get(ValueLayout.JAVA_INT, 12)), outS.get(ValueLayout.JAVA_INT, 16), readF32(xS, 0, mixture.comps().length), readF32(yS, 0, mixture.comps().length));
        }
    }

    /**
     * Calls rm_cubiceos_mixture_check.
     * @param mixture the mixture
     * @throws CubicEosException when the library rejects the input
     */
    public static void mixtureCheck(Mixture mixture) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            int rc = Native.call("rm_cubiceos_mixture_check", "pp", mixtureS, detail);
            Native.check(rc, detail);
        }
    }

    /**
     * Calls rm_cubiceos_mixture_check_f32.
     * @param mixture the mixture
     * @throws CubicEosException when the library rejects the input
     */
    public static void mixtureCheck(MixtureF32 mixture) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            int rc = Native.call("rm_cubiceos_mixture_check_f32", "pp", mixtureS, detail);
            Native.check(rc, detail);
        }
    }

    private static double[] callOut(String name, String sig, int n, Object... args) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(Math.max(8L, (long) n * 8), 8);
            Object[] all = new Object[args.length + 2];
            System.arraycopy(args, 0, all, 0, args.length);
            all[args.length] = outS;
            all[args.length + 1] = detail;
            int rc = Native.call(name, sig, all);
            Native.check(rc, detail);
            return read(outS, 0, n);
        }
    }

    private static float[] callOutF32(String name, String sig, int n, Object... args) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(Math.max(8L, (long) n * 4), 8);
            Object[] all = new Object[args.length + 2];
            System.arraycopy(args, 0, all, 0, args.length);
            all[args.length] = outS;
            all[args.length + 1] = detail;
            int rc = Native.call(name, sig, all);
            Native.check(rc, detail);
            return readF32(outS, 0, n);
        }
    }

    /**
     * Calls rm_cubiceos_alpha_derivs.
     * @param form alpha form code
     * @param f1 first form parameter
     * @param f2 second form parameter
     * @param f3 third form parameter
     * @param tc critical temperature, K
     * @param t temperature, K
     * @return alpha, d alpha/dT and d2 alpha/dT2
     * @throws CubicEosException when the library rejects the input
     */
    public static double[] alphaDerivs(int form, double f1, double f2, double f3, double tc, double t) {
        return callOut("rm_cubiceos_alpha_derivs", "idddddpp", 3, form, f1, f2, f3, tc, t);
    }

    /**
     * Calls rm_cubiceos_alpha_derivs_f32.
     * @param form alpha form code
     * @param f1 first form parameter
     * @param f2 second form parameter
     * @param f3 third form parameter
     * @param tc critical temperature, K
     * @param t temperature, K
     * @return alpha, d alpha/dT and d2 alpha/dT2
     * @throws CubicEosException when the library rejects the input
     */
    public static float[] alphaDerivs(int form, float f1, float f2, float f3, float tc, float t) {
        return callOutF32("rm_cubiceos_alpha_derivs_f32", "ifffffpp", 3, form, f1, f2, f3, tc, t);
    }

    /**
     * Calls rm_cubiceos_pure_a_derivs.
     * @param family model family
     * @param form alpha form code
     * @param f1 first form parameter
     * @param f2 second form parameter
     * @param f3 third form parameter
     * @param comp the component
     * @param t temperature, K
     * @return a(T), da/dT and d2a/dT2
     * @throws CubicEosException when the library rejects the input
     */
    public static double[] pureADerivs(Family family, int form, double f1, double f2, double f3, Component comp, double t) {
        try (Arena arena = Arena.ofConfined()) {
            return callOut("rm_cubiceos_pure_a_derivs", "iidddpdpp", 3, family.code(), form, f1, f2, f3, seg(arena, comp), t);
        }
    }

    /**
     * Calls rm_cubiceos_pure_a_derivs_f32.
     * @param family model family
     * @param form alpha form code
     * @param f1 first form parameter
     * @param f2 second form parameter
     * @param f3 third form parameter
     * @param comp the component
     * @param t temperature, K
     * @return a(T), da/dT and d2a/dT2
     * @throws CubicEosException when the library rejects the input
     */
    public static float[] pureADerivs(Family family, int form, float f1, float f2, float f3, ComponentF32 comp, float t) {
        try (Arena arena = Arena.ofConfined()) {
            return callOutF32("rm_cubiceos_pure_a_derivs_f32", "iifffpfpp", 3, family.code(), form, f1, f2, f3, seg(arena, comp), t);
        }
    }

    /**
     * Calls rm_cubiceos_pressure_alpha.
     * @param family model family
     * @param form alpha form code
     * @param f1 first form parameter
     * @param f2 second form parameter
     * @param f3 third form parameter
     * @param comp the component
     * @param t temperature, K
     * @param v molar volume, m3/mol
     * @return the pressure, Pa
     * @throws CubicEosException when the library rejects the input
     */
    public static double pressureAlpha(Family family, int form, double f1, double f2, double f3, Component comp, double t, double v) {
        try (Arena arena = Arena.ofConfined()) {
            return callOut("rm_cubiceos_pressure_alpha", "iidddpddpp", 1, family.code(), form, f1, f2, f3, seg(arena, comp), t, v)[0];
        }
    }

    /**
     * Calls rm_cubiceos_pressure_alpha_f32.
     * @param family model family
     * @param form alpha form code
     * @param f1 first form parameter
     * @param f2 second form parameter
     * @param f3 third form parameter
     * @param comp the component
     * @param t temperature, K
     * @param v molar volume, m3/mol
     * @return the pressure, Pa
     * @throws CubicEosException when the library rejects the input
     */
    public static float pressureAlpha(Family family, int form, float f1, float f2, float f3, ComponentF32 comp, float t, float v) {
        try (Arena arena = Arena.ofConfined()) {
            return callOutF32("rm_cubiceos_pressure_alpha_f32", "iifffpffpp", 1, family.code(), form, f1, f2, f3, seg(arena, comp), t, v)[0];
        }
    }

    /**
     * Calls rm_cubiceos_z_alpha.
     * @param family model family
     * @param form alpha form code
     * @param f1 first form parameter
     * @param f2 second form parameter
     * @param f3 third form parameter
     * @param comp the component
     * @param t temperature, K
     * @param p pressure, Pa
     * @param phase the phase
     * @return the compressibility factor
     * @throws CubicEosException when the library rejects the input
     */
    public static double zAlpha(Family family, int form, double f1, double f2, double f3, Component comp, double t, double p, Phase phase) {
        try (Arena arena = Arena.ofConfined()) {
            return callOut("rm_cubiceos_z_alpha", "iidddpddipp", 1, family.code(), form, f1, f2, f3, seg(arena, comp), t, p, phase.code())[0];
        }
    }

    /**
     * Calls rm_cubiceos_z_alpha_f32.
     * @param family model family
     * @param form alpha form code
     * @param f1 first form parameter
     * @param f2 second form parameter
     * @param f3 third form parameter
     * @param comp the component
     * @param t temperature, K
     * @param p pressure, Pa
     * @param phase the phase
     * @return the compressibility factor
     * @throws CubicEosException when the library rejects the input
     */
    public static float zAlpha(Family family, int form, float f1, float f2, float f3, ComponentF32 comp, float t, float p, Phase phase) {
        try (Arena arena = Arena.ofConfined()) {
            return callOutF32("rm_cubiceos_z_alpha_f32", "iifffpffipp", 1, family.code(), form, f1, f2, f3, seg(arena, comp), t, p, phase.code())[0];
        }
    }

    /**
     * Calls rm_cubiceos_ln_phi_alpha.
     * @param family model family
     * @param form alpha form code
     * @param f1 first form parameter
     * @param f2 second form parameter
     * @param f3 third form parameter
     * @param comp the component
     * @param t temperature, K
     * @param p pressure, Pa
     * @param phase the phase
     * @return ln phi and Z
     * @throws CubicEosException when the library rejects the input
     */
    public static double[] lnPhiAlpha(Family family, int form, double f1, double f2, double f3, Component comp, double t, double p, Phase phase) {
        try (Arena arena = Arena.ofConfined()) {
            return callOut("rm_cubiceos_ln_phi_alpha", "iidddpddipp", 2, family.code(), form, f1, f2, f3, seg(arena, comp), t, p, phase.code());
        }
    }

    /**
     * Calls rm_cubiceos_ln_phi_alpha_f32.
     * @param family model family
     * @param form alpha form code
     * @param f1 first form parameter
     * @param f2 second form parameter
     * @param f3 third form parameter
     * @param comp the component
     * @param t temperature, K
     * @param p pressure, Pa
     * @param phase the phase
     * @return ln phi and Z
     * @throws CubicEosException when the library rejects the input
     */
    public static float[] lnPhiAlpha(Family family, int form, float f1, float f2, float f3, ComponentF32 comp, float t, float p, Phase phase) {
        try (Arena arena = Arena.ofConfined()) {
            return callOutF32("rm_cubiceos_ln_phi_alpha_f32", "iifffpffipp", 2, family.code(), form, f1, f2, f3, seg(arena, comp), t, p, phase.code());
        }
    }

    /**
     * Calls rm_cubiceos_mixture_pressure_alpha.
     * @param mixture the mixture
     * @param forms four values per component: form, f1, f2, f3
     * @param x mole fractions
     * @param t temperature, K
     * @param v molar volume, m3/mol
     * @return the pressure, Pa
     * @throws CubicEosException when the library rejects the input
     */
    public static double mixturePressureAlpha(Mixture mixture, double[] forms, double[] x, double t, double v) {
        try (Arena arena = Arena.ofConfined()) {
            return callOut("rm_cubiceos_mixture_pressure_alpha", "ppjpjddpp", 1, seg(arena, mixture), seg(arena, Objects.requireNonNull(forms, "forms")), (long) forms.length, seg(arena, Objects.requireNonNull(x, "x")), (long) x.length, t, v)[0];
        }
    }

    /**
     * Calls rm_cubiceos_mixture_pressure_alpha_f32.
     * @param mixture the mixture
     * @param forms four values per component: form, f1, f2, f3
     * @param x mole fractions
     * @param t temperature, K
     * @param v molar volume, m3/mol
     * @return the pressure, Pa
     * @throws CubicEosException when the library rejects the input
     */
    public static float mixturePressureAlpha(MixtureF32 mixture, float[] forms, float[] x, float t, float v) {
        try (Arena arena = Arena.ofConfined()) {
            return callOutF32("rm_cubiceos_mixture_pressure_alpha_f32", "ppjpjffpp", 1, seg(arena, mixture), seg(arena, Objects.requireNonNull(forms, "forms")), (long) forms.length, seg(arena, Objects.requireNonNull(x, "x")), (long) x.length, t, v)[0];
        }
    }

    /**
     * Calls rm_cubiceos_mixture_z_alpha.
     * @param mixture the mixture
     * @param forms four values per component: form, f1, f2, f3
     * @param x mole fractions
     * @param t temperature, K
     * @param p pressure, Pa
     * @param phase the phase
     * @return the compressibility factor
     * @throws CubicEosException when the library rejects the input
     */
    public static double mixtureZAlpha(Mixture mixture, double[] forms, double[] x, double t, double p, Phase phase) {
        try (Arena arena = Arena.ofConfined()) {
            return callOut("rm_cubiceos_mixture_z_alpha", "ppjpjddipp", 1, seg(arena, mixture), seg(arena, Objects.requireNonNull(forms, "forms")), (long) forms.length, seg(arena, Objects.requireNonNull(x, "x")), (long) x.length, t, p, phase.code())[0];
        }
    }

    /**
     * Calls rm_cubiceos_mixture_z_alpha_f32.
     * @param mixture the mixture
     * @param forms four values per component: form, f1, f2, f3
     * @param x mole fractions
     * @param t temperature, K
     * @param p pressure, Pa
     * @param phase the phase
     * @return the compressibility factor
     * @throws CubicEosException when the library rejects the input
     */
    public static float mixtureZAlpha(MixtureF32 mixture, float[] forms, float[] x, float t, float p, Phase phase) {
        try (Arena arena = Arena.ofConfined()) {
            return callOutF32("rm_cubiceos_mixture_z_alpha_f32", "ppjpjffipp", 1, seg(arena, mixture), seg(arena, Objects.requireNonNull(forms, "forms")), (long) forms.length, seg(arena, Objects.requireNonNull(x, "x")), (long) x.length, t, p, phase.code())[0];
        }
    }

    /**
     * Calls rm_cubiceos_mixture_ln_phi_alpha.
     * @param mixture the mixture
     * @param forms four values per component: form, f1, f2, f3
     * @param x mole fractions
     * @param t temperature, K
     * @param p pressure, Pa
     * @param phase the phase
     * @return one ln phi per component, then Z
     * @throws CubicEosException when the library rejects the input
     */
    public static double[] mixtureLnPhiAlpha(Mixture mixture, double[] forms, double[] x, double t, double p, Phase phase) {
        int n = mixture.comps().length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(Math.max(8L, (long) (n + 1) * 8), 8);
            int rc = Native.call("rm_cubiceos_mixture_ln_phi_alpha", "ppjpjddipjp", seg(arena, mixture), seg(arena, Objects.requireNonNull(forms, "forms")), (long) forms.length, seg(arena, Objects.requireNonNull(x, "x")), (long) x.length, t, p, phase.code(), outS, (long) (n + 1), detail);
            Native.check(rc, detail);
            return read(outS, 0, n + 1);
        }
    }

    /**
     * Calls rm_cubiceos_mixture_ln_phi_alpha_f32.
     * @param mixture the mixture
     * @param forms four values per component: form, f1, f2, f3
     * @param x mole fractions
     * @param t temperature, K
     * @param p pressure, Pa
     * @param phase the phase
     * @return one ln phi per component, then Z
     * @throws CubicEosException when the library rejects the input
     */
    public static float[] mixtureLnPhiAlpha(MixtureF32 mixture, float[] forms, float[] x, float t, float p, Phase phase) {
        int n = mixture.comps().length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(Math.max(8L, (long) (n + 1) * 4), 8);
            int rc = Native.call("rm_cubiceos_mixture_ln_phi_alpha_f32", "ppjpjffipjp", seg(arena, mixture), seg(arena, Objects.requireNonNull(forms, "forms")), (long) forms.length, seg(arena, Objects.requireNonNull(x, "x")), (long) x.length, t, p, phase.code(), outS, (long) (n + 1), detail);
            Native.check(rc, detail);
            return readF32(outS, 0, n + 1);
        }
    }

    /**
     * Calls rm_cubiceos_ge_params.
     * @param method 0 van der Waals asymmetric, 1 Huron-Vidal, 2 Wong-Sandler
     * @param family model family
     * @param comps the components
     * @param ka kij constant term, n*n values
     * @param kb kij term in T, n*n values
     * @param kc kij term in 1/T, n*n values
     * @param x mole fractions
     * @param t temperature, K
     * @param ge excess Gibbs energy per mole, J/mol
     * @param lnGamma ln activity coefficients
     * @return a and b of the mixture
     * @throws CubicEosException when the library rejects the input
     */
    public static double[] geParams(int method, Family family, Component[] comps, double[] ka, double[] kb, double[] kc, double[] x, double t, double ge, double[] lnGamma) {
        try (Arena arena = Arena.ofConfined()) {
            return callOut("rm_cubiceos_ge_params", "iipjpppjpjddpjpp", 2, method, family.code(), seg(arena, Objects.requireNonNull(comps, "comps")), (long) comps.length, seg(arena, Objects.requireNonNull(ka, "ka")), seg(arena, Objects.requireNonNull(kb, "kb")), seg(arena, Objects.requireNonNull(kc, "kc")), (long) ka.length, seg(arena, Objects.requireNonNull(x, "x")), (long) x.length, t, ge, seg(arena, Objects.requireNonNull(lnGamma, "ln_gamma")), (long) lnGamma.length);
        }
    }

    /**
     * Calls rm_cubiceos_ge_params_f32.
     * @param method 0 van der Waals asymmetric, 1 Huron-Vidal, 2 Wong-Sandler
     * @param family model family
     * @param comps the components
     * @param ka kij constant term, n*n values
     * @param kb kij term in T, n*n values
     * @param kc kij term in 1/T, n*n values
     * @param x mole fractions
     * @param t temperature, K
     * @param ge excess Gibbs energy per mole, J/mol
     * @param lnGamma ln activity coefficients
     * @return a and b of the mixture
     * @throws CubicEosException when the library rejects the input
     */
    public static float[] geParams(int method, Family family, ComponentF32[] comps, float[] ka, float[] kb, float[] kc, float[] x, float t, float ge, float[] lnGamma) {
        try (Arena arena = Arena.ofConfined()) {
            return callOutF32("rm_cubiceos_ge_params_f32", "iipjpppjpjffpjpp", 2, method, family.code(), seg(arena, Objects.requireNonNull(comps, "comps")), (long) comps.length, seg(arena, Objects.requireNonNull(ka, "ka")), seg(arena, Objects.requireNonNull(kb, "kb")), seg(arena, Objects.requireNonNull(kc, "kc")), (long) ka.length, seg(arena, Objects.requireNonNull(x, "x")), (long) x.length, t, ge, seg(arena, Objects.requireNonNull(lnGamma, "ln_gamma")), (long) lnGamma.length);
        }
    }

    /**
     * Calls rm_cubiceos_ge_ln_phi.
     * @param method 0 van der Waals asymmetric, 1 Huron-Vidal, 2 Wong-Sandler
     * @param family model family
     * @param comps the components
     * @param ka kij constant term, n*n values
     * @param kb kij term in T, n*n values
     * @param kc kij term in 1/T, n*n values
     * @param x mole fractions
     * @param t temperature, K
     * @param p pressure, Pa
     * @param phase the phase
     * @param ge excess Gibbs energy per mole, J/mol
     * @param lnGamma ln activity coefficients
     * @return one ln phi per component
     * @throws CubicEosException when the library rejects the input
     */
    public static double[] geLnPhi(int method, Family family, Component[] comps, double[] ka, double[] kb, double[] kc, double[] x, double t, double p, Phase phase, double ge, double[] lnGamma) {
        int n = comps.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(Math.max(8L, (long) n * 8), 8);
            int rc = Native.call("rm_cubiceos_ge_ln_phi", "iipjpppjpjddidpjpjp", method, family.code(), seg(arena, comps), (long) n, seg(arena, Objects.requireNonNull(ka, "ka")), seg(arena, Objects.requireNonNull(kb, "kb")), seg(arena, Objects.requireNonNull(kc, "kc")), (long) ka.length, seg(arena, Objects.requireNonNull(x, "x")), (long) x.length, t, p, phase.code(), ge, seg(arena, Objects.requireNonNull(lnGamma, "ln_gamma")), (long) lnGamma.length, outS, (long) n, detail);
            Native.check(rc, detail);
            return read(outS, 0, n);
        }
    }

    /**
     * Calls rm_cubiceos_ge_ln_phi_f32.
     * @param method 0 van der Waals asymmetric, 1 Huron-Vidal, 2 Wong-Sandler
     * @param family model family
     * @param comps the components
     * @param ka kij constant term, n*n values
     * @param kb kij term in T, n*n values
     * @param kc kij term in 1/T, n*n values
     * @param x mole fractions
     * @param t temperature, K
     * @param p pressure, Pa
     * @param phase the phase
     * @param ge excess Gibbs energy per mole, J/mol
     * @param lnGamma ln activity coefficients
     * @return one ln phi per component
     * @throws CubicEosException when the library rejects the input
     */
    public static float[] geLnPhi(int method, Family family, ComponentF32[] comps, float[] ka, float[] kb, float[] kc, float[] x, float t, float p, Phase phase, float ge, float[] lnGamma) {
        int n = comps.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(Math.max(8L, (long) n * 4), 8);
            int rc = Native.call("rm_cubiceos_ge_ln_phi_f32", "iipjpppjpjffifpjpjp", method, family.code(), seg(arena, comps), (long) n, seg(arena, Objects.requireNonNull(ka, "ka")), seg(arena, Objects.requireNonNull(kb, "kb")), seg(arena, Objects.requireNonNull(kc, "kc")), (long) ka.length, seg(arena, Objects.requireNonNull(x, "x")), (long) x.length, t, p, phase.code(), ge, seg(arena, Objects.requireNonNull(lnGamma, "ln_gamma")), (long) lnGamma.length, outS, (long) n, detail);
            Native.check(rc, detail);
            return readF32(outS, 0, n);
        }
    }

    /**
     * Calls rm_cubiceos_kij_value.
     * @param n component count
     * @param ka kij constant term, n*n values
     * @param kb kij term in T, n*n values
     * @param kc kij term in 1/T, n*n values
     * @param i row index
     * @param j column index
     * @param t temperature, K
     * @return kij of the pair at t
     * @throws CubicEosException when the library rejects the input
     */
    public static double kijValue(int n, double[] ka, double[] kb, double[] kc, int i, int j, double t) {
        try (Arena arena = Arena.ofConfined()) {
            return callOut("rm_cubiceos_kij_value", "jpppjjjdpp", 1, (long) n, seg(arena, Objects.requireNonNull(ka, "ka")), seg(arena, Objects.requireNonNull(kb, "kb")), seg(arena, Objects.requireNonNull(kc, "kc")), (long) ka.length, (long) i, (long) j, t)[0];
        }
    }

    /**
     * Calls rm_cubiceos_kij_value_f32.
     * @param n component count
     * @param ka kij constant term, n*n values
     * @param kb kij term in T, n*n values
     * @param kc kij term in 1/T, n*n values
     * @param i row index
     * @param j column index
     * @param t temperature, K
     * @return kij of the pair at t
     * @throws CubicEosException when the library rejects the input
     */
    public static float kijValue(int n, float[] ka, float[] kb, float[] kc, int i, int j, float t) {
        try (Arena arena = Arena.ofConfined()) {
            return callOutF32("rm_cubiceos_kij_value_f32", "jpppjjjfpp", 1, (long) n, seg(arena, Objects.requireNonNull(ka, "ka")), seg(arena, Objects.requireNonNull(kb, "kb")), seg(arena, Objects.requireNonNull(kc, "kc")), (long) ka.length, (long) i, (long) j, t)[0];
        }
    }

    /**
     * Calls rm_cubiceos_mixture_params.
     * @param mixture the mixture
     * @param x input values
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static MixParams mixtureParams(Mixture mixture, double[] x, double t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment workS = arena.allocate(Math.max(8L, (long) MIX_WORK * mixture.comps().length * 8), 8);
            MemorySegment outS = arena.allocate(24, 8);
            int rc = Native.call("rm_cubiceos_mixture_params", "ppjdpjpp", mixtureS, xS, (long) x.length, t, workS, (long) MIX_WORK * mixture.comps().length, outS, detail);
            Native.check(rc, detail);
            return new MixParams(outS.get(ValueLayout.JAVA_DOUBLE, 0), outS.get(ValueLayout.JAVA_DOUBLE, 8), outS.get(ValueLayout.JAVA_DOUBLE, 16));
        }
    }

    /**
     * Calls rm_cubiceos_mixture_params_f32.
     * @param mixture the mixture
     * @param x input values
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static MixParamsF32 mixtureParams(MixtureF32 mixture, float[] x, float t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment workS = arena.allocate(Math.max(8L, (long) MIX_WORK * mixture.comps().length * 4), 8);
            MemorySegment outS = arena.allocate(12, 8);
            int rc = Native.call("rm_cubiceos_mixture_params_f32", "ppjfpjpp", mixtureS, xS, (long) x.length, t, workS, (long) MIX_WORK * mixture.comps().length, outS, detail);
            Native.check(rc, detail);
            return new MixParamsF32(outS.get(ValueLayout.JAVA_FLOAT, 0), outS.get(ValueLayout.JAVA_FLOAT, 4), outS.get(ValueLayout.JAVA_FLOAT, 8));
        }
    }

    /**
     * Calls rm_cubiceos_reduced.
     * @param params scaled parameters
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static Reduced reduced(MixParams params, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment paramsS = seg(arena, Objects.requireNonNull(params, "params"));
            MemorySegment outS = arena.allocate(16, 8);
            int rc = Native.call("rm_cubiceos_reduced", "pddpp", paramsS, t, p, outS, detail);
            Native.check(rc, detail);
            return new Reduced(outS.get(ValueLayout.JAVA_DOUBLE, 0), outS.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /**
     * Calls rm_cubiceos_reduced_f32.
     * @param params scaled parameters
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static ReducedF32 reduced(MixParamsF32 params, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment paramsS = seg(arena, Objects.requireNonNull(params, "params"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_reduced_f32", "pffpp", paramsS, t, p, outS, detail);
            Native.check(rc, detail);
            return new ReducedF32(outS.get(ValueLayout.JAVA_FLOAT, 0), outS.get(ValueLayout.JAVA_FLOAT, 4));
        }
    }

    /**
     * Calls rm_cubiceos_z_roots.
     * @param family model family
     * @param a value in the unit of the function
     * @param b value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static Roots zRoots(Family family, double a, double b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(32, 8);
            int rc = Native.call("rm_cubiceos_z_roots", "iddpp", family.code(), a, b, outS, detail);
            Native.check(rc, detail);
            return new Roots((int) Math.min(3L, outS.get(ValueLayout.JAVA_LONG, 0)), read(outS, 8, (int) Math.min(3L, outS.get(ValueLayout.JAVA_LONG, 0))));
        }
    }

    /**
     * Calls rm_cubiceos_z_roots_f32.
     * @param family model family
     * @param a value in the unit of the function
     * @param b value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static RootsF32 zRoots(Family family, float a, float b) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(24, 8);
            int rc = Native.call("rm_cubiceos_z_roots_f32", "iffpp", family.code(), a, b, outS, detail);
            Native.check(rc, detail);
            return new RootsF32((int) Math.min(3L, outS.get(ValueLayout.JAVA_LONG, 0)), readF32(outS, 8, (int) Math.min(3L, outS.get(ValueLayout.JAVA_LONG, 0))));
        }
    }

    /**
     * Calls rm_cubiceos_z_phase.
     * @param family model family
     * @param a value in the unit of the function
     * @param b value in the unit of the function
     * @param phase requested phase
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double zPhase(Family family, double a, double b, Phase phase) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_z_phase", "iddipp", family.code(), a, b, phase.code(), outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_z_phase_f32.
     * @param family model family
     * @param a value in the unit of the function
     * @param b value in the unit of the function
     * @param phase requested phase
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float zPhase(Family family, float a, float b, Phase phase) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_z_phase_f32", "iffipp", family.code(), a, b, phase.code(), outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_rachford_rice.
     * @param z input values
     * @param k input values
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double rachfordRice(double[] z, double[] k) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            MemorySegment kS = seg(arena, Objects.requireNonNull(k, "k"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_rachford_rice", "pjpjpp", zS, (long) z.length, kS, (long) k.length, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_rachford_rice_f32.
     * @param z input values
     * @param k input values
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float rachfordRice(float[] z, float[] k) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            MemorySegment kS = seg(arena, Objects.requireNonNull(k, "k"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_rachford_rice_f32", "pjpjpp", zS, (long) z.length, kS, (long) k.length, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_omega_a.
     * @param family model family
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double omegaA(Family family) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_omega_a", "ipp", family.code(), outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_omega_a_f32.
     * @param family model family
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float omegaAF32(Family family) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_omega_a_f32", "ipp", family.code(), outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_omega_b.
     * @param family model family
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double omegaB(Family family) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_omega_b", "ipp", family.code(), outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_omega_b_f32.
     * @param family model family
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float omegaBF32(Family family) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_omega_b_f32", "ipp", family.code(), outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_m_factor.
     * @param family model family
     * @param omega value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double mFactor(Family family, double omega) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_m_factor", "idpp", family.code(), omega, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_m_factor_f32.
     * @param family model family
     * @param omega value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float mFactor(Family family, float omega) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_m_factor_f32", "ifpp", family.code(), omega, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_alpha.
     * @param family model family
     * @param omega value in the unit of the function
     * @param tr value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double alpha(Family family, double omega, double tr) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_alpha", "iddpp", family.code(), omega, tr, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_alpha_f32.
     * @param family model family
     * @param omega value in the unit of the function
     * @param tr value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float alpha(Family family, float omega, float tr) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_alpha_f32", "iffpp", family.code(), omega, tr, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_pure_a.
     * @param family model family
     * @param comp the component
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double pureA(Family family, Component comp, double t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment compS = seg(arena, Objects.requireNonNull(comp, "comp"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_pure_a", "ipdpp", family.code(), compS, t, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_pure_a_f32.
     * @param family model family
     * @param comp the component
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float pureA(Family family, ComponentF32 comp, float t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment compS = seg(arena, Objects.requireNonNull(comp, "comp"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_pure_a_f32", "ipfpp", family.code(), compS, t, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_pure_da_dt.
     * @param family model family
     * @param comp the component
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double pureDaDt(Family family, Component comp, double t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment compS = seg(arena, Objects.requireNonNull(comp, "comp"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_pure_da_dt", "ipdpp", family.code(), compS, t, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_pure_da_dt_f32.
     * @param family model family
     * @param comp the component
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float pureDaDt(Family family, ComponentF32 comp, float t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment compS = seg(arena, Objects.requireNonNull(comp, "comp"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_pure_da_dt_f32", "ipfpp", family.code(), compS, t, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_pure_b.
     * @param family model family
     * @param comp the component
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double pureB(Family family, Component comp) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment compS = seg(arena, Objects.requireNonNull(comp, "comp"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_pure_b", "ippp", family.code(), compS, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_pure_b_f32.
     * @param family model family
     * @param comp the component
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float pureB(Family family, ComponentF32 comp) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment compS = seg(arena, Objects.requireNonNull(comp, "comp"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_pure_b_f32", "ippp", family.code(), compS, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_wilson_k.
     * @param comp the component
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double wilsonK(Component comp, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment compS = seg(arena, Objects.requireNonNull(comp, "comp"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_wilson_k", "pddpp", compS, t, p, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_wilson_k_f32.
     * @param comp the component
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float wilsonK(ComponentF32 comp, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment compS = seg(arena, Objects.requireNonNull(comp, "comp"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_wilson_k_f32", "pffpp", compS, t, p, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_wilson_ln_k.
     * @param comp the component
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double wilsonLnK(Component comp, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment compS = seg(arena, Objects.requireNonNull(comp, "comp"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_wilson_ln_k", "pddpp", compS, t, p, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_wilson_ln_k_f32.
     * @param comp the component
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float wilsonLnK(ComponentF32 comp, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment compS = seg(arena, Objects.requireNonNull(comp, "comp"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_wilson_ln_k_f32", "pffpp", compS, t, p, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_wilson_pressure.
     * @param comp the component
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double wilsonPressure(Component comp, double t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment compS = seg(arena, Objects.requireNonNull(comp, "comp"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_wilson_pressure", "pdpp", compS, t, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_wilson_pressure_f32.
     * @param comp the component
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float wilsonPressure(ComponentF32 comp, float t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment compS = seg(arena, Objects.requireNonNull(comp, "comp"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_wilson_pressure_f32", "pfpp", compS, t, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_translated_volume.
     * @param x input values
     * @param c input values
     * @param v value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double translatedVolume(double[] x, double[] c, double v) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment cS = seg(arena, Objects.requireNonNull(c, "c"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_translated_volume", "pjpjdpp", xS, (long) x.length, cS, (long) c.length, v, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_translated_volume_f32.
     * @param x input values
     * @param c input values
     * @param v value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float translatedVolume(float[] x, float[] c, float v) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment cS = seg(arena, Objects.requireNonNull(c, "c"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_translated_volume_f32", "pjpjfpp", xS, (long) x.length, cS, (long) c.length, v, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_ln_phi_shift.
     * @param c value in the unit of the function
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double lnPhiShift(double c, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_ln_phi_shift", "dddpp", c, t, p, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_ln_phi_shift_f32.
     * @param c value in the unit of the function
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float lnPhiShift(float c, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_ln_phi_shift_f32", "fffpp", c, t, p, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_mixture_d2a_dt2.
     * @param mixture the mixture
     * @param x input values
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double mixtureD2aDt2(Mixture mixture, double[] x, double t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment workS = arena.allocate(Math.max(8L, (long) MIX_WORK * mixture.comps().length * 8), 8);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_mixture_d2a_dt2", "ppjdpjpp", mixtureS, xS, (long) x.length, t, workS, (long) MIX_WORK * mixture.comps().length, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_mixture_d2a_dt2_f32.
     * @param mixture the mixture
     * @param x input values
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float mixtureD2aDt2(MixtureF32 mixture, float[] x, float t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment workS = arena.allocate(Math.max(8L, (long) MIX_WORK * mixture.comps().length * 4), 8);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_mixture_d2a_dt2_f32", "ppjfpjpp", mixtureS, xS, (long) x.length, t, workS, (long) MIX_WORK * mixture.comps().length, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_wilson_bubble_pressure.
     * @param comps the components
     * @param x input values
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double wilsonBubblePressure(Component[] comps, double[] x, double t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            Objects.requireNonNull(comps, "comps");
            MemorySegment compsS = seg(arena, comps);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_wilson_bubble_pressure", "pjpjdpp", compsS, (long) comps.length, xS, (long) x.length, t, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_wilson_bubble_pressure_f32.
     * @param comps the components
     * @param x input values
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float wilsonBubblePressure(ComponentF32[] comps, float[] x, float t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            Objects.requireNonNull(comps, "comps");
            MemorySegment compsS = seg(arena, comps);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_wilson_bubble_pressure_f32", "pjpjfpp", compsS, (long) comps.length, xS, (long) x.length, t, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_wilson_dew_pressure.
     * @param comps the components
     * @param y input values
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double wilsonDewPressure(Component[] comps, double[] y, double t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            Objects.requireNonNull(comps, "comps");
            MemorySegment compsS = seg(arena, comps);
            MemorySegment yS = seg(arena, Objects.requireNonNull(y, "y"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_wilson_dew_pressure", "pjpjdpp", compsS, (long) comps.length, yS, (long) y.length, t, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_wilson_dew_pressure_f32.
     * @param comps the components
     * @param y input values
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float wilsonDewPressure(ComponentF32[] comps, float[] y, float t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            Objects.requireNonNull(comps, "comps");
            MemorySegment compsS = seg(arena, comps);
            MemorySegment yS = seg(arena, Objects.requireNonNull(y, "y"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_wilson_dew_pressure_f32", "pjpjfpp", compsS, (long) comps.length, yS, (long) y.length, t, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_wilson_bubble_temperature.
     * @param comps the components
     * @param x input values
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double wilsonBubbleTemperature(Component[] comps, double[] x, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            Objects.requireNonNull(comps, "comps");
            MemorySegment compsS = seg(arena, comps);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_wilson_bubble_temperature", "pjpjdpp", compsS, (long) comps.length, xS, (long) x.length, p, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_wilson_bubble_temperature_f32.
     * @param comps the components
     * @param x input values
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float wilsonBubbleTemperature(ComponentF32[] comps, float[] x, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            Objects.requireNonNull(comps, "comps");
            MemorySegment compsS = seg(arena, comps);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_wilson_bubble_temperature_f32", "pjpjfpp", compsS, (long) comps.length, xS, (long) x.length, p, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_wilson_dew_temperature.
     * @param comps the components
     * @param y input values
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double wilsonDewTemperature(Component[] comps, double[] y, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            Objects.requireNonNull(comps, "comps");
            MemorySegment compsS = seg(arena, comps);
            MemorySegment yS = seg(arena, Objects.requireNonNull(y, "y"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_wilson_dew_temperature", "pjpjdpp", compsS, (long) comps.length, yS, (long) y.length, p, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_wilson_dew_temperature_f32.
     * @param comps the components
     * @param y input values
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float wilsonDewTemperature(ComponentF32[] comps, float[] y, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            Objects.requireNonNull(comps, "comps");
            MemorySegment compsS = seg(arena, comps);
            MemorySegment yS = seg(arena, Objects.requireNonNull(y, "y"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_wilson_dew_temperature_f32", "pjpjfpp", compsS, (long) comps.length, yS, (long) y.length, p, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_wilson_vapor_fraction.
     * @param comps the components
     * @param z input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static VaporFraction wilsonVaporFraction(Component[] comps, double[] z, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            Objects.requireNonNull(comps, "comps");
            MemorySegment compsS = seg(arena, comps);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            MemorySegment kS = arena.allocate(Math.max(8L, (long) comps.length * 8), 8);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_wilson_vapor_fraction", "pjpjddpjpp", compsS, (long) comps.length, zS, (long) z.length, t, p, kS, (long) comps.length, outS, detail);
            Native.check(rc, detail);
            return new VaporFraction(outS.get(ValueLayout.JAVA_DOUBLE, 0), read(kS, 0, comps.length));
        }
    }

    /**
     * Calls rm_cubiceos_wilson_vapor_fraction_f32.
     * @param comps the components
     * @param z input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static VaporFractionF32 wilsonVaporFraction(ComponentF32[] comps, float[] z, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            Objects.requireNonNull(comps, "comps");
            MemorySegment compsS = seg(arena, comps);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            MemorySegment kS = arena.allocate(Math.max(8L, (long) comps.length * 4), 8);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_wilson_vapor_fraction_f32", "pjpjffpjpp", compsS, (long) comps.length, zS, (long) z.length, t, p, kS, (long) comps.length, outS, detail);
            Native.check(rc, detail);
            return new VaporFractionF32(outS.get(ValueLayout.JAVA_FLOAT, 0), readF32(kS, 0, comps.length));
        }
    }

    /**
     * Calls rm_cubiceos_wilson_flash.
     * @param comps the components
     * @param z input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static WilsonFlash wilsonFlash(Component[] comps, double[] z, double t, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            Objects.requireNonNull(comps, "comps");
            MemorySegment compsS = seg(arena, comps);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            MemorySegment kS = arena.allocate(Math.max(8L, (long) comps.length * 8), 8);
            MemorySegment xS = arena.allocate(Math.max(8L, (long) comps.length * 8), 8);
            MemorySegment yS = arena.allocate(Math.max(8L, (long) comps.length * 8), 8);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_wilson_flash", "pjpjddpppjpp", compsS, (long) comps.length, zS, (long) z.length, t, p, kS, xS, yS, (long) comps.length, outS, detail);
            Native.check(rc, detail);
            return new WilsonFlash(outS.get(ValueLayout.JAVA_DOUBLE, 0), read(kS, 0, comps.length), read(xS, 0, comps.length), read(yS, 0, comps.length));
        }
    }

    /**
     * Calls rm_cubiceos_wilson_flash_f32.
     * @param comps the components
     * @param z input values
     * @param t value in the unit of the function
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static WilsonFlashF32 wilsonFlash(ComponentF32[] comps, float[] z, float t, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            Objects.requireNonNull(comps, "comps");
            MemorySegment compsS = seg(arena, comps);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            MemorySegment kS = arena.allocate(Math.max(8L, (long) comps.length * 4), 8);
            MemorySegment xS = arena.allocate(Math.max(8L, (long) comps.length * 4), 8);
            MemorySegment yS = arena.allocate(Math.max(8L, (long) comps.length * 4), 8);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_wilson_flash_f32", "pjpjffpppjpp", compsS, (long) comps.length, zS, (long) z.length, t, p, kS, xS, yS, (long) comps.length, outS, detail);
            Native.check(rc, detail);
            return new WilsonFlashF32(outS.get(ValueLayout.JAVA_FLOAT, 0), readF32(kS, 0, comps.length), readF32(xS, 0, comps.length), readF32(yS, 0, comps.length));
        }
    }

    /**
     * Calls rm_cubiceos_saturation_pressure.
     * @param family model family
     * @param comp the component
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double saturationPressure(Family family, Component comp, double t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment compS = seg(arena, Objects.requireNonNull(comp, "comp"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_saturation_pressure", "ipdpp", family.code(), compS, t, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_saturation_pressure_f32.
     * @param family model family
     * @param comp the component
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float saturationPressure(Family family, ComponentF32 comp, float t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment compS = seg(arena, Objects.requireNonNull(comp, "comp"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_saturation_pressure_f32", "ipfpp", family.code(), compS, t, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_saturation_z.
     * @param family model family
     * @param comp the component
     * @param t value in the unit of the function
     * @return the liquid and the vapor compressibility factor, in this order
     * @throws CubicEosException when the library rejects the input
     */
    public static double[] saturationZ(Family family, Component comp, double t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment compS = seg(arena, Objects.requireNonNull(comp, "comp"));
            MemorySegment outS = arena.allocate(16, 8);
            int rc = Native.call("rm_cubiceos_saturation_z", "ipdpp", family.code(), compS, t, outS, detail);
            Native.check(rc, detail);
            return read(outS, 0, 2);
        }
    }

    /**
     * Calls rm_cubiceos_saturation_z_f32.
     * @param family model family
     * @param comp the component
     * @param t value in the unit of the function
     * @return the liquid and the vapor compressibility factor, in this order
     * @throws CubicEosException when the library rejects the input
     */
    public static float[] saturationZ(Family family, ComponentF32 comp, float t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment compS = seg(arena, Objects.requireNonNull(comp, "comp"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_saturation_z_f32", "ipfpp", family.code(), compS, t, outS, detail);
            Native.check(rc, detail);
            return readF32(outS, 0, 2);
        }
    }

    /**
     * Calls rm_cubiceos_saturation_temperature.
     * @param family model family
     * @param comp the component
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static double saturationTemperature(Family family, Component comp, double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment compS = seg(arena, Objects.requireNonNull(comp, "comp"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_saturation_temperature", "ipdpp", family.code(), compS, p, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Calls rm_cubiceos_saturation_temperature_f32.
     * @param family model family
     * @param comp the component
     * @param p value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static float saturationTemperature(Family family, ComponentF32 comp, float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment compS = seg(arena, Objects.requireNonNull(comp, "comp"));
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_saturation_temperature_f32", "ipfpp", family.code(), compS, p, outS, detail);
            Native.check(rc, detail);
            return outS.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Calls rm_cubiceos_bubble_pressure.
     * @param mixture the mixture
     * @param x input values
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static BubblePressure bubblePressure(Mixture mixture, double[] x, double t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment yS = arena.allocate(Math.max(8L, (long) mixture.comps().length * 8), 8);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_bubble_pressure", "ppjdpjpp", mixtureS, xS, (long) x.length, t, yS, (long) mixture.comps().length, outS, detail);
            Native.check(rc, detail);
            return new BubblePressure(outS.get(ValueLayout.JAVA_DOUBLE, 0), read(yS, 0, mixture.comps().length));
        }
    }

    /**
     * Calls rm_cubiceos_bubble_pressure_f32.
     * @param mixture the mixture
     * @param x input values
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static BubblePressureF32 bubblePressure(MixtureF32 mixture, float[] x, float t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment xS = seg(arena, Objects.requireNonNull(x, "x"));
            MemorySegment yS = arena.allocate(Math.max(8L, (long) mixture.comps().length * 4), 8);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_bubble_pressure_f32", "ppjfpjpp", mixtureS, xS, (long) x.length, t, yS, (long) mixture.comps().length, outS, detail);
            Native.check(rc, detail);
            return new BubblePressureF32(outS.get(ValueLayout.JAVA_FLOAT, 0), readF32(yS, 0, mixture.comps().length));
        }
    }

    /**
     * Calls rm_cubiceos_dew_pressure.
     * @param mixture the mixture
     * @param y input values
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static DewPressure dewPressure(Mixture mixture, double[] y, double t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment yS = seg(arena, Objects.requireNonNull(y, "y"));
            MemorySegment xS = arena.allocate(Math.max(8L, (long) mixture.comps().length * 8), 8);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_dew_pressure", "ppjdpjpp", mixtureS, yS, (long) y.length, t, xS, (long) mixture.comps().length, outS, detail);
            Native.check(rc, detail);
            return new DewPressure(outS.get(ValueLayout.JAVA_DOUBLE, 0), read(xS, 0, mixture.comps().length));
        }
    }

    /**
     * Calls rm_cubiceos_dew_pressure_f32.
     * @param mixture the mixture
     * @param y input values
     * @param t value in the unit of the function
     * @return the result of the call
     * @throws CubicEosException when the library rejects the input
     */
    public static DewPressureF32 dewPressure(MixtureF32 mixture, float[] y, float t) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment yS = seg(arena, Objects.requireNonNull(y, "y"));
            MemorySegment xS = arena.allocate(Math.max(8L, (long) mixture.comps().length * 4), 8);
            MemorySegment outS = arena.allocate(8, 8);
            int rc = Native.call("rm_cubiceos_dew_pressure_f32", "ppjfpjpp", mixtureS, yS, (long) y.length, t, xS, (long) mixture.comps().length, outS, detail);
            Native.check(rc, detail);
            return new DewPressureF32(outS.get(ValueLayout.JAVA_FLOAT, 0), readF32(xS, 0, mixture.comps().length));
        }
    }

    /**
     * Calls the C function rm_cubiceos_m_factor_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param family the plain argument family
     * @param omega the input
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult mFactor(Family family, Measured omega) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_m_factor_propagate", "i", new Object[] {family.code()},
                new String[] {"m_factor"}, new String[] {"omega"},
                Propagation.values(omega), Propagation.deviations(omega), null)[0];
    }

    /**
     * Calls the C function rm_cubiceos_m_factor_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param family the plain argument family
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult mFactorPropagate(Family family, double[] value, double[] stdDev, double[][] corr) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_m_factor_propagate", "i", new Object[] {family.code()},
                new String[] {"m_factor"}, new String[] {"omega"}, value, stdDev, corr)[0];
    }

    /**
     * Calls the C function rm_cubiceos_alpha_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param family the plain argument family
     * @param omega the input
     * @param tr the input
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult alpha(Family family, Measured omega, Measured tr) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_alpha_propagate", "i", new Object[] {family.code()},
                new String[] {"alpha"}, new String[] {"omega", "tr"},
                Propagation.values(omega, tr), Propagation.deviations(omega, tr), null)[0];
    }

    /**
     * Calls the C function rm_cubiceos_alpha_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param family the plain argument family
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult alphaPropagate(Family family, double[] value, double[] stdDev, double[][] corr) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_alpha_propagate", "i", new Object[] {family.code()},
                new String[] {"alpha"}, new String[] {"omega", "tr"}, value, stdDev, corr)[0];
    }

    /**
     * Calls the C function rm_cubiceos_pure_a_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param family the plain argument family
     * @param tc the input
     * @param pc the input
     * @param omega the input
     * @param t the input
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult pureA(Family family, Measured tc, Measured pc, Measured omega, Measured t) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_pure_a_propagate", "i", new Object[] {family.code()},
                new String[] {"pure_a"}, new String[] {"tc", "pc", "omega", "t"},
                Propagation.values(tc, pc, omega, t), Propagation.deviations(tc, pc, omega, t), null)[0];
    }

    /**
     * Calls the C function rm_cubiceos_pure_a_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param family the plain argument family
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult pureAPropagate(Family family, double[] value, double[] stdDev, double[][] corr) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_pure_a_propagate", "i", new Object[] {family.code()},
                new String[] {"pure_a"}, new String[] {"tc", "pc", "omega", "t"}, value, stdDev, corr)[0];
    }

    /**
     * Calls the C function rm_cubiceos_pure_da_dt_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param family the plain argument family
     * @param tc the input
     * @param pc the input
     * @param omega the input
     * @param t the input
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult pureDaDt(Family family, Measured tc, Measured pc, Measured omega, Measured t) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_pure_da_dt_propagate", "i", new Object[] {family.code()},
                new String[] {"pure_da_dt"}, new String[] {"tc", "pc", "omega", "t"},
                Propagation.values(tc, pc, omega, t), Propagation.deviations(tc, pc, omega, t), null)[0];
    }

    /**
     * Calls the C function rm_cubiceos_pure_da_dt_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param family the plain argument family
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult pureDaDtPropagate(Family family, double[] value, double[] stdDev, double[][] corr) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_pure_da_dt_propagate", "i", new Object[] {family.code()},
                new String[] {"pure_da_dt"}, new String[] {"tc", "pc", "omega", "t"}, value, stdDev, corr)[0];
    }

    /**
     * Calls the C function rm_cubiceos_pure_b_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param family the plain argument family
     * @param tc the input
     * @param pc the input
     * @param omega the input
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult pureB(Family family, Measured tc, Measured pc, Measured omega) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_pure_b_propagate", "i", new Object[] {family.code()},
                new String[] {"pure_b"}, new String[] {"tc", "pc", "omega"},
                Propagation.values(tc, pc, omega), Propagation.deviations(tc, pc, omega), null)[0];
    }

    /**
     * Calls the C function rm_cubiceos_pure_b_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param family the plain argument family
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult pureBPropagate(Family family, double[] value, double[] stdDev, double[][] corr) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_pure_b_propagate", "i", new Object[] {family.code()},
                new String[] {"pure_b"}, new String[] {"tc", "pc", "omega"}, value, stdDev, corr)[0];
    }

    /**
     * Calls the C function rm_cubiceos_wilson_k_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param tc the input
     * @param pc the input
     * @param omega the input
     * @param t the input
     * @param p the input
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult wilsonK(Measured tc, Measured pc, Measured omega, Measured t, Measured p) {
        return Propagation.run("rm_cubiceos_wilson_k_propagate", "", new Object[] {},
                new String[] {"wilson_k"}, new String[] {"tc", "pc", "omega", "t", "p"},
                Propagation.values(tc, pc, omega, t, p), Propagation.deviations(tc, pc, omega, t, p), null)[0];
    }

    /**
     * Calls the C function rm_cubiceos_wilson_k_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult wilsonKPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("rm_cubiceos_wilson_k_propagate", "", new Object[] {},
                new String[] {"wilson_k"}, new String[] {"tc", "pc", "omega", "t", "p"}, value, stdDev, corr)[0];
    }

    /**
     * Calls the C function rm_cubiceos_wilson_ln_k_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param tc the input
     * @param pc the input
     * @param omega the input
     * @param t the input
     * @param p the input
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult wilsonLnK(Measured tc, Measured pc, Measured omega, Measured t, Measured p) {
        return Propagation.run("rm_cubiceos_wilson_ln_k_propagate", "", new Object[] {},
                new String[] {"wilson_ln_k"}, new String[] {"tc", "pc", "omega", "t", "p"},
                Propagation.values(tc, pc, omega, t, p), Propagation.deviations(tc, pc, omega, t, p), null)[0];
    }

    /**
     * Calls the C function rm_cubiceos_wilson_ln_k_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult wilsonLnKPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("rm_cubiceos_wilson_ln_k_propagate", "", new Object[] {},
                new String[] {"wilson_ln_k"}, new String[] {"tc", "pc", "omega", "t", "p"}, value, stdDev, corr)[0];
    }

    /**
     * Calls the C function rm_cubiceos_wilson_pressure_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param tc the input
     * @param pc the input
     * @param omega the input
     * @param t the input
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult wilsonPressure(Measured tc, Measured pc, Measured omega, Measured t) {
        return Propagation.run("rm_cubiceos_wilson_pressure_propagate", "", new Object[] {},
                new String[] {"wilson_pressure"}, new String[] {"tc", "pc", "omega", "t"},
                Propagation.values(tc, pc, omega, t), Propagation.deviations(tc, pc, omega, t), null)[0];
    }

    /**
     * Calls the C function rm_cubiceos_wilson_pressure_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult wilsonPressurePropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("rm_cubiceos_wilson_pressure_propagate", "", new Object[] {},
                new String[] {"wilson_pressure"}, new String[] {"tc", "pc", "omega", "t"}, value, stdDev, corr)[0];
    }

    /**
     * Calls the C function rm_cubiceos_ln_phi_shift_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param c the input
     * @param t the input
     * @param p the input
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult lnPhiShift(Measured c, Measured t, Measured p) {
        return Propagation.run("rm_cubiceos_ln_phi_shift_propagate", "", new Object[] {},
                new String[] {"ln_phi_shift"}, new String[] {"c", "t", "p"},
                Propagation.values(c, t, p), Propagation.deviations(c, t, p), null)[0];
    }

    /**
     * Calls the C function rm_cubiceos_ln_phi_shift_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult lnPhiShiftPropagate(double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("rm_cubiceos_ln_phi_shift_propagate", "", new Object[] {},
                new String[] {"ln_phi_shift"}, new String[] {"c", "t", "p"}, value, stdDev, corr)[0];
    }

    /**
     * Calls the C function rm_cubiceos_z_roots_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param family the plain argument family
     * @param a the input
     * @param b the input
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult[] zRoots(Family family, Measured a, Measured b) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_z_roots_propagate", "i", new Object[] {family.code()},
                new String[] {"root0", "root1", "root2"}, new String[] {"a", "b"},
                Propagation.values(a, b), Propagation.deviations(a, b), null);
    }

    /**
     * Calls the C function rm_cubiceos_z_roots_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param family the plain argument family
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult[] zRootsPropagate(Family family, double[] value, double[] stdDev, double[][] corr) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_z_roots_propagate", "i", new Object[] {family.code()},
                new String[] {"root0", "root1", "root2"}, new String[] {"a", "b"}, value, stdDev, corr);
    }

    /**
     * Calls the C function rm_cubiceos_z_phase_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param family the plain argument family
     * @param a the input
     * @param b the input
     * @param phase the plain argument phase
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult zPhase(Family family, Measured a, Measured b, Phase phase) {
        Objects.requireNonNull(family, "family"); Objects.requireNonNull(phase, "phase"); return Propagation.run("rm_cubiceos_z_phase_propagate", "ii", new Object[] {family.code(), phase.code()},
                new String[] {"z"}, new String[] {"a", "b"},
                Propagation.values(a, b), Propagation.deviations(a, b), null)[0];
    }

    /**
     * Calls the C function rm_cubiceos_z_phase_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param family the plain argument family
     * @param phase the plain argument phase
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult zPhasePropagate(Family family, Phase phase, double[] value, double[] stdDev, double[][] corr) {
        Objects.requireNonNull(family, "family"); Objects.requireNonNull(phase, "phase"); return Propagation.run("rm_cubiceos_z_phase_propagate", "ii", new Object[] {family.code(), phase.code()},
                new String[] {"z"}, new String[] {"a", "b"}, value, stdDev, corr)[0];
    }

    /**
     * Calls the C function rm_cubiceos_alpha_derivs_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param form the plain argument form
     * @param f1 the plain argument f1
     * @param f2 the plain argument f2
     * @param f3 the plain argument f3
     * @param tc the input
     * @param t the input
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult[] alphaDerivs(int form, double f1, double f2, double f3, Measured tc, Measured t) {
        return Propagation.run("rm_cubiceos_alpha_derivs_propagate", "iddd", new Object[] {form, f1, f2, f3},
                new String[] {"alpha", "d_alpha_dt", "d2_alpha_dt2"}, new String[] {"tc", "t"},
                Propagation.values(tc, t), Propagation.deviations(tc, t), null);
    }

    /**
     * Calls the C function rm_cubiceos_alpha_derivs_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param form the plain argument form
     * @param f1 the plain argument f1
     * @param f2 the plain argument f2
     * @param f3 the plain argument f3
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult[] alphaDerivsPropagate(int form, double f1, double f2, double f3, double[] value, double[] stdDev, double[][] corr) {
        return Propagation.run("rm_cubiceos_alpha_derivs_propagate", "iddd", new Object[] {form, f1, f2, f3},
                new String[] {"alpha", "d_alpha_dt", "d2_alpha_dt2"}, new String[] {"tc", "t"}, value, stdDev, corr);
    }

    /**
     * Calls the C function rm_cubiceos_pure_a_derivs_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param family the plain argument family
     * @param form the plain argument form
     * @param f1 the plain argument f1
     * @param f2 the plain argument f2
     * @param f3 the plain argument f3
     * @param tc the input
     * @param pc the input
     * @param omega the input
     * @param t the input
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult[] pureADerivs(Family family, int form, double f1, double f2, double f3, Measured tc, Measured pc, Measured omega, Measured t) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_pure_a_derivs_propagate", "iiddd", new Object[] {family.code(), form, f1, f2, f3},
                new String[] {"a", "da_dt", "d2a_dt2"}, new String[] {"tc", "pc", "omega", "t"},
                Propagation.values(tc, pc, omega, t), Propagation.deviations(tc, pc, omega, t), null);
    }

    /**
     * Calls the C function rm_cubiceos_pure_a_derivs_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param family the plain argument family
     * @param form the plain argument form
     * @param f1 the plain argument f1
     * @param f2 the plain argument f2
     * @param f3 the plain argument f3
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult[] pureADerivsPropagate(Family family, int form, double f1, double f2, double f3, double[] value, double[] stdDev, double[][] corr) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_pure_a_derivs_propagate", "iiddd", new Object[] {family.code(), form, f1, f2, f3},
                new String[] {"a", "da_dt", "d2a_dt2"}, new String[] {"tc", "pc", "omega", "t"}, value, stdDev, corr);
    }

    /**
     * Calls the C function rm_cubiceos_pressure_alpha_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param family the plain argument family
     * @param form the plain argument form
     * @param f1 the plain argument f1
     * @param f2 the plain argument f2
     * @param f3 the plain argument f3
     * @param tc the input
     * @param pc the input
     * @param omega the input
     * @param t the input
     * @param v the input
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult pressureAlpha(Family family, int form, double f1, double f2, double f3, Measured tc, Measured pc, Measured omega, Measured t, Measured v) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_pressure_alpha_propagate", "iiddd", new Object[] {family.code(), form, f1, f2, f3},
                new String[] {"pressure"}, new String[] {"tc", "pc", "omega", "t", "v"},
                Propagation.values(tc, pc, omega, t, v), Propagation.deviations(tc, pc, omega, t, v), null)[0];
    }

    /**
     * Calls the C function rm_cubiceos_pressure_alpha_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param family the plain argument family
     * @param form the plain argument form
     * @param f1 the plain argument f1
     * @param f2 the plain argument f2
     * @param f3 the plain argument f3
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult pressureAlphaPropagate(Family family, int form, double f1, double f2, double f3, double[] value, double[] stdDev, double[][] corr) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_pressure_alpha_propagate", "iiddd", new Object[] {family.code(), form, f1, f2, f3},
                new String[] {"pressure"}, new String[] {"tc", "pc", "omega", "t", "v"}, value, stdDev, corr)[0];
    }

    /**
     * Calls the C function rm_cubiceos_z_alpha_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param family the plain argument family
     * @param form the plain argument form
     * @param f1 the plain argument f1
     * @param f2 the plain argument f2
     * @param f3 the plain argument f3
     * @param tc the input
     * @param pc the input
     * @param omega the input
     * @param t the input
     * @param p the input
     * @param phase the plain argument phase
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult zAlpha(Family family, int form, double f1, double f2, double f3, Measured tc, Measured pc, Measured omega, Measured t, Measured p, Phase phase) {
        Objects.requireNonNull(family, "family"); Objects.requireNonNull(phase, "phase"); return Propagation.run("rm_cubiceos_z_alpha_propagate", "iidddi", new Object[] {family.code(), form, f1, f2, f3, phase.code()},
                new String[] {"z"}, new String[] {"tc", "pc", "omega", "t", "p"},
                Propagation.values(tc, pc, omega, t, p), Propagation.deviations(tc, pc, omega, t, p), null)[0];
    }

    /**
     * Calls the C function rm_cubiceos_z_alpha_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param family the plain argument family
     * @param form the plain argument form
     * @param f1 the plain argument f1
     * @param f2 the plain argument f2
     * @param f3 the plain argument f3
     * @param phase the plain argument phase
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult zAlphaPropagate(Family family, int form, double f1, double f2, double f3, Phase phase, double[] value, double[] stdDev, double[][] corr) {
        Objects.requireNonNull(family, "family"); Objects.requireNonNull(phase, "phase"); return Propagation.run("rm_cubiceos_z_alpha_propagate", "iidddi", new Object[] {family.code(), form, f1, f2, f3, phase.code()},
                new String[] {"z"}, new String[] {"tc", "pc", "omega", "t", "p"}, value, stdDev, corr)[0];
    }

    /**
     * Calls the C function rm_cubiceos_ln_phi_alpha_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param family the plain argument family
     * @param form the plain argument form
     * @param f1 the plain argument f1
     * @param f2 the plain argument f2
     * @param f3 the plain argument f3
     * @param tc the input
     * @param pc the input
     * @param omega the input
     * @param t the input
     * @param p the input
     * @param phase the plain argument phase
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult[] lnPhiAlpha(Family family, int form, double f1, double f2, double f3, Measured tc, Measured pc, Measured omega, Measured t, Measured p, Phase phase) {
        Objects.requireNonNull(family, "family"); Objects.requireNonNull(phase, "phase"); return Propagation.run("rm_cubiceos_ln_phi_alpha_propagate", "iidddi", new Object[] {family.code(), form, f1, f2, f3, phase.code()},
                new String[] {"ln_phi", "z"}, new String[] {"tc", "pc", "omega", "t", "p"},
                Propagation.values(tc, pc, omega, t, p), Propagation.deviations(tc, pc, omega, t, p), null);
    }

    /**
     * Calls the C function rm_cubiceos_ln_phi_alpha_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param family the plain argument family
     * @param form the plain argument form
     * @param f1 the plain argument f1
     * @param f2 the plain argument f2
     * @param f3 the plain argument f3
     * @param phase the plain argument phase
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult[] lnPhiAlphaPropagate(Family family, int form, double f1, double f2, double f3, Phase phase, double[] value, double[] stdDev, double[][] corr) {
        Objects.requireNonNull(family, "family"); Objects.requireNonNull(phase, "phase"); return Propagation.run("rm_cubiceos_ln_phi_alpha_propagate", "iidddi", new Object[] {family.code(), form, f1, f2, f3, phase.code()},
                new String[] {"ln_phi", "z"}, new String[] {"tc", "pc", "omega", "t", "p"}, value, stdDev, corr);
    }

    /**
     * Calls the C function rm_cubiceos_saturation_pressure_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param family the plain argument family
     * @param tc the input
     * @param pc the input
     * @param omega the input
     * @param t the input
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult saturationPressure(Family family, Measured tc, Measured pc, Measured omega, Measured t) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_saturation_pressure_propagate", "i", new Object[] {family.code()},
                new String[] {"saturation_pressure"}, new String[] {"tc", "pc", "omega", "t"},
                Propagation.values(tc, pc, omega, t), Propagation.deviations(tc, pc, omega, t), null)[0];
    }

    /**
     * Calls the C function rm_cubiceos_saturation_pressure_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param family the plain argument family
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult saturationPressurePropagate(Family family, double[] value, double[] stdDev, double[][] corr) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_saturation_pressure_propagate", "i", new Object[] {family.code()},
                new String[] {"saturation_pressure"}, new String[] {"tc", "pc", "omega", "t"}, value, stdDev, corr)[0];
    }

    /**
     * Calls the C function rm_cubiceos_saturation_temperature_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param family the plain argument family
     * @param tc the input
     * @param pc the input
     * @param omega the input
     * @param p the input
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult saturationTemperature(Family family, Measured tc, Measured pc, Measured omega, Measured p) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_saturation_temperature_propagate", "i", new Object[] {family.code()},
                new String[] {"saturation_temperature"}, new String[] {"tc", "pc", "omega", "p"},
                Propagation.values(tc, pc, omega, p), Propagation.deviations(tc, pc, omega, p), null)[0];
    }

    /**
     * Calls the C function rm_cubiceos_saturation_temperature_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param family the plain argument family
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult saturationTemperaturePropagate(Family family, double[] value, double[] stdDev, double[][] corr) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_saturation_temperature_propagate", "i", new Object[] {family.code()},
                new String[] {"saturation_temperature"}, new String[] {"tc", "pc", "omega", "p"}, value, stdDev, corr)[0];
    }

    /**
     * Calls the C function rm_cubiceos_saturation_z_propagate with measured inputs, in the order of the plain call.
     * One System.Logger WARNING is written when a result is near a limit.
     * @param family the plain argument family
     * @param tc the input
     * @param pc the input
     * @param omega the input
     * @param t the input
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult[] saturationZ(Family family, Measured tc, Measured pc, Measured omega, Measured t) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_saturation_z_propagate", "i", new Object[] {family.code()},
                new String[] {"liquid", "vapor"}, new String[] {"tc", "pc", "omega", "t"},
                Propagation.values(tc, pc, omega, t), Propagation.deviations(tc, pc, omega, t), null);
    }

    /**
     * Calls the C function rm_cubiceos_saturation_z_propagate with arrays of values and standard deviations.
     * The correlation matrix is square with one row per input; null means no correlation.
     * @param family the plain argument family
     * @param value values of the inputs
     * @param stdDev standard deviations of the inputs
     * @param corr correlation matrix, or null
     * @return the result with its uncertainty
     * @throws CubicEosException when the library rejects the input
     */
    public static UncertainResult[] saturationZPropagate(Family family, double[] value, double[] stdDev, double[][] corr) {
        Objects.requireNonNull(family, "family"); return Propagation.run("rm_cubiceos_saturation_z_propagate", "i", new Object[] {family.code()},
                new String[] {"liquid", "vapor"}, new String[] {"tc", "pc", "omega", "t"}, value, stdDev, corr);
    }

    /** The result of a PH or PS flash.
     * @param t temperature found, K
     * @param flash phase, vapor fraction, both Z values and the two compositions
     */
    public record EnergyFlash(double t, Flash flash) {}
    /** The critical point of a mixture.
     * @param t critical temperature, K
     * @param p critical pressure, Pa
     * @param v critical volume of one mole of feed, m^3/mol
     */
    public record CriticalPoint(double t, double p, double v) {}
    /** One point of a phase envelope.
     * @param t temperature, K
     * @param p pressure, Pa
     * @param zLiquid compressibility factor of the liquid
     * @param zVapor compressibility factor of the vapor
     */
    public record EnvelopePoint(double t, double p, double zLiquid, double zVapor) {}
    /** The branch of a phase envelope. */
    public enum EnvelopeBranch {
        /** The bubble branch. */
        BUBBLE,
        /** The dew branch. */
        DEW
    }
    /** A traced phase envelope.
     * @param points the points
     * @param incipient n incipient mole fractions per point
     * @param maxTemperatureIndex index of the point of highest temperature
     * @param maxPressureIndex index of the point of highest pressure
     */
    public record PhaseEnvelope(EnvelopePoint[] points, double[] incipient, int maxTemperatureIndex, int maxPressureIndex) {}
    /** A joined phase envelope.
     * @param points the points: bubble branch, critical point, dew branch
     * @param incipient n incipient mole fractions per point
     * @param criticalIndex index of the critical point
     * @param critical the critical point
     * @param maxTemperature the point of highest temperature
     * @param maxPressure the point of highest pressure
     */
    public record FullPhaseEnvelope(EnvelopePoint[] points, double[] incipient, int criticalIndex, CriticalPoint critical, EnvelopePoint maxTemperature, EnvelopePoint maxPressure) {}

    private static EnergyFlash energyFlash(String name, Mixture mixture, double[] z, double[] coefficients, double[] reference, double p, double target, double tMin, double tMax) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            MemorySegment cS = seg(arena, Objects.requireNonNull(coefficients, "coefficients"));
            MemorySegment rS = seg(arena, Objects.requireNonNull(reference, "reference"));
            long n = mixture.comps().length;
            MemorySegment xS = arena.allocate(Math.max(8L, n * 8), 8);
            MemorySegment yS = arena.allocate(Math.max(8L, n * 8), 8);
            MemorySegment tS = arena.allocate(8, 8);
            MemorySegment outS = arena.allocate(32, 8);
            int rc = Native.call(name, "ppjpjpjddddppjppp", mixtureS, zS, (long) z.length, cS, (long) coefficients.length, rS, (long) reference.length, p, target, tMin, tMax, xS, yS, n, tS, outS, detail);
            Native.check(rc, detail);
            Flash flash = new Flash(outS.get(ValueLayout.JAVA_DOUBLE, 0), outS.get(ValueLayout.JAVA_DOUBLE, 8), outS.get(ValueLayout.JAVA_DOUBLE, 16), phaseOf(outS.get(ValueLayout.JAVA_INT, 24)), outS.get(ValueLayout.JAVA_INT, 28), read(xS, 0, (int) n), read(yS, 0, (int) n));
            return new EnergyFlash(tS.get(ValueLayout.JAVA_DOUBLE, 0), flash);
        }
    }

    /**
     * Calls rm_cubiceos_ph_flash: finds the temperature and split at a pressure and a molar enthalpy.
     * @param mixture the mixture
     * @param z feed amounts
     * @param coefficients ideal-gas Cp coefficients, n equal rows
     * @param reference t_ref, p_ref, h_ref and s_ref of each component
     * @param p pressure, Pa
     * @param target molar enthalpy, J/mol
     * @param tMin lower end of the search interval, K
     * @param tMax upper end of the search interval, K
     * @return the temperature and the flash
     * @throws CubicEosException when the library rejects the input
     */
    public static EnergyFlash phFlash(Mixture mixture, double[] z, double[] coefficients, double[] reference, double p, double target, double tMin, double tMax) {
        return energyFlash("rm_cubiceos_ph_flash", mixture, z, coefficients, reference, p, target, tMin, tMax);
    }

    /**
     * Calls rm_cubiceos_ps_flash: finds the temperature and split at a pressure and a molar entropy.
     * @param mixture the mixture
     * @param z feed amounts
     * @param coefficients ideal-gas Cp coefficients, n equal rows
     * @param reference t_ref, p_ref, h_ref and s_ref of each component
     * @param p pressure, Pa
     * @param target molar entropy, J/(mol K)
     * @param tMin lower end of the search interval, K
     * @param tMax upper end of the search interval, K
     * @return the temperature and the flash
     * @throws CubicEosException when the library rejects the input
     */
    public static EnergyFlash psFlash(Mixture mixture, double[] z, double[] coefficients, double[] reference, double p, double target, double tMin, double tMax) {
        return energyFlash("rm_cubiceos_ps_flash", mixture, z, coefficients, reference, p, target, tMin, tMax);
    }

    private static CriticalPoint critical(String name, String sig, Mixture mixture, double[] z, Object... guess) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment outS = arena.allocate(24, 8);
            Object[] args = new Object[3 + guess.length + 2];
            args[0] = seg(arena, mixture);
            args[1] = seg(arena, Objects.requireNonNull(z, "z"));
            args[2] = (long) z.length;
            System.arraycopy(guess, 0, args, 3, guess.length);
            args[3 + guess.length] = outS;
            args[4 + guess.length] = detail;
            Native.check(Native.call(name, sig, args), detail);
            double[] o = read(outS, 0, 3);
            return new CriticalPoint(o[0], o[1], o[2]);
        }
    }

    /**
     * Calls rm_cubiceos_critical_point.
     * @param mixture the mixture
     * @param z feed amounts
     * @return the critical temperature, pressure and volume
     * @throws CubicEosException when the library rejects the input
     */
    public static CriticalPoint criticalPoint(Mixture mixture, double[] z) {
        return critical("rm_cubiceos_critical_point", "ppjpp", mixture, z);
    }

    /**
     * Calls rm_cubiceos_critical_point_from.
     * @param mixture the mixture
     * @param z feed amounts
     * @param tGuess start temperature, K
     * @param vGuess start volume, m^3/mol
     * @return the critical temperature, pressure and volume
     * @throws CubicEosException when the library rejects the input
     */
    public static CriticalPoint criticalPointFrom(Mixture mixture, double[] z, double tGuess, double vGuess) {
        return critical("rm_cubiceos_critical_point_from", "ppjddpp", mixture, z, tGuess, vGuess);
    }

    private static EnvelopePoint[] envelopePoints(double[] raw, int count) {
        EnvelopePoint[] points = new EnvelopePoint[count];
        for (int i = 0; i < count; i++) {
            points[i] = new EnvelopePoint(raw[4 * i], raw[4 * i + 1], raw[4 * i + 2], raw[4 * i + 3]);
        }
        return points;
    }

    private static long[] readSizes(MemorySegment s, int n) {
        long[] r = new long[n];
        MemorySegment.copy(s, ValueLayout.JAVA_LONG, 0, r, 0, n);
        return r;
    }

    /**
     * Calls rm_cubiceos_phase_envelope: follows points of the bubble curve from a start temperature.
     * @param mixture the mixture
     * @param z feed amounts
     * @param t start temperature, K
     * @param points number of points to trace
     * @return the envelope
     * @throws CubicEosException when the library rejects the input
     */
    public static PhaseEnvelope phaseEnvelope(Mixture mixture, double[] z, double t, int points) {
        return envelope(mixture, z, t, points, null, 0.0);
    }

    /**
     * Calls rm_cubiceos_phase_envelope_with_options: follows a chosen branch with a chosen step and number of points.
     * @param mixture the mixture
     * @param z feed amounts
     * @param t start temperature, K
     * @param branch the branch
     * @param step largest step in the log coordinates; negative starts with falling temperature
     * @param points number of points to trace
     * @return the envelope
     * @throws CubicEosException when the library rejects the input
     */
    public static PhaseEnvelope phaseEnvelopeWithOptions(Mixture mixture, double[] z, double t, EnvelopeBranch branch, double step, int points) {
        return envelope(mixture, z, t, points, Objects.requireNonNull(branch, "branch"), step);
    }

    private static PhaseEnvelope envelope(Mixture mixture, double[] z, double t, int points, EnvelopeBranch branch, double step) {
        if (points < 0) {
            throw new IllegalArgumentException("points");
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            long incLen = (long) z.length * points;
            MemorySegment pS = arena.allocate(Math.max(8L, 32L * points), 8);
            MemorySegment iS = arena.allocate(Math.max(8L, incLen * 8), 8);
            MemorySegment sS = arena.allocate(24, 8);
            int rc = branch == null
                    ? Native.call("rm_cubiceos_phase_envelope", "ppjdpjpjpp", mixtureS, zS, (long) z.length, t, pS, 4L * points, iS, incLen, sS, detail)
                    : Native.call("rm_cubiceos_phase_envelope_with_options", "ppjdidjpjpjpp", mixtureS, zS, (long) z.length, t, branch.ordinal(), step, (long) points, pS, 4L * points, iS, incLen, sS, detail);
            Native.check(rc, detail);
            long[] sizes = readSizes(sS, 3);
            int written = (int) sizes[0];
            return new PhaseEnvelope(envelopePoints(read(pS, 0, 4 * written), written), read(iS, 0, z.length * written), (int) sizes[1], (int) sizes[2]);
        }
    }

    /**
     * Calls rm_cubiceos_full_phase_envelope: follows both branches to the critical point.
     * @param mixture the mixture
     * @param z feed amounts
     * @param t start temperature, K
     * @param step largest step in the log coordinates
     * @param npoints largest number of points of each branch
     * @return the joined envelope
     * @throws CubicEosException when the library rejects the input
     */
    public static FullPhaseEnvelope fullPhaseEnvelope(Mixture mixture, double[] z, double t, double step, int npoints) {
        if (npoints < 0) {
            throw new IllegalArgumentException("npoints");
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = Native.detail(arena);
            MemorySegment mixtureS = seg(arena, mixture);
            MemorySegment zS = seg(arena, Objects.requireNonNull(z, "z"));
            long total = 2L * npoints + 1;
            long incLen = (long) z.length * total;
            MemorySegment pS = arena.allocate(32L * total, 8);
            MemorySegment iS = arena.allocate(Math.max(8L, incLen * 8), 8);
            MemorySegment sS = arena.allocate(16, 8);
            MemorySegment vS = arena.allocate(88, 8);
            int rc = Native.call("rm_cubiceos_full_phase_envelope", "ppjddjpjpjppp", mixtureS, zS, (long) z.length, t, step, (long) npoints, pS, 4 * total, iS, incLen, sS, vS, detail);
            Native.check(rc, detail);
            long[] sizes = readSizes(sS, 2);
            int written = (int) sizes[0];
            double[] v = read(vS, 0, 11);
            return new FullPhaseEnvelope(envelopePoints(read(pS, 0, 4 * written), written), read(iS, 0, z.length * written), (int) sizes[1],
                    new CriticalPoint(v[0], v[1], v[2]), new EnvelopePoint(v[3], v[4], v[5], v[6]), new EnvelopePoint(v[7], v[8], v[9], v[10]));
        }
    }
}
