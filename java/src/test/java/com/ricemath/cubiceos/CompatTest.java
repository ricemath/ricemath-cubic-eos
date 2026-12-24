package com.ricemath.cubiceos;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;

/** Plain calls with double and float arguments compile without a cast and keep their results. */
public final class CompatTest {
    private CompatTest() {}

    static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    static void same(double plain, UncertainResult measured, String what) {
        check(Double.doubleToRawLongBits(plain) == Double.doubleToRawLongBits(measured.value()), what + " bits");
    }

    static void near(float f, double d, String what) {
        check(Math.abs(f - d) <= 1e-4 * Math.abs(d) + 1e-30, what + " " + f + " vs " + d);
    }

    static Method find(String name, Class<?> ret, Class<?>... types) throws NoSuchMethodException {
        Method m = Cubiceos.class.getMethod(name, types);
        check(Modifier.isStatic(m.getModifiers()) && m.getReturnType() == ret, name + " return type");
        return m;
    }

    public static void main(String[] args) throws Exception {
        Family fam = Family.PR;
        Cubiceos.Component c = new Cubiceos.Component(369.89, 4251200.0, 0.1521);
        Cubiceos.ComponentF32 cf = new Cubiceos.ComponentF32(369.89f, 4251200.0f, 0.1521f);
        Measured tc = Measured.exact(369.89);
        Measured pc = Measured.exact(4251200.0);
        Measured om = Measured.exact(0.1521);
        Measured t = Measured.exact(300.0);
        Measured p = Measured.exact(1.0e6);
        // plain double calls, no cast; each bit pattern equals the exact-input overload.
        same(Cubiceos.mFactor(fam, 0.1521), Cubiceos.mFactor(fam, om), "mFactor");
        same(Cubiceos.alpha(fam, 0.1521, 0.8), Cubiceos.alpha(fam, om, Measured.exact(0.8)), "alpha");
        same(Cubiceos.pureA(fam, c, 300.0), Cubiceos.pureA(fam, tc, pc, om, t), "pureA");
        same(Cubiceos.pureDaDt(fam, c, 300.0), Cubiceos.pureDaDt(fam, tc, pc, om, t), "pureDaDt");
        same(Cubiceos.pureB(fam, c), Cubiceos.pureB(fam, tc, pc, om), "pureB");
        same(Cubiceos.wilsonK(c, 300.0, 1.0e6), Cubiceos.wilsonK(tc, pc, om, t, p), "wilsonK");
        same(Cubiceos.wilsonLnK(c, 300.0, 1.0e6), Cubiceos.wilsonLnK(tc, pc, om, t, p), "wilsonLnK");
        same(Cubiceos.wilsonPressure(c, 300.0), Cubiceos.wilsonPressure(tc, pc, om, t), "wilsonPressure");
        same(Cubiceos.lnPhiShift(1e-5, 300.0, 1.0e5),
                Cubiceos.lnPhiShift(Measured.exact(1e-5), t, Measured.exact(1.0e5)), "lnPhiShift");
        same(Cubiceos.saturationPressure(fam, c, 300.0), Cubiceos.saturationPressure(fam, tc, pc, om, t), "satP");
        same(Cubiceos.saturationTemperature(fam, c, 1.0e6),
                Cubiceos.saturationTemperature(fam, tc, pc, om, p), "satT");
        same(Cubiceos.zPhase(fam, 0.3, 0.03, Phase.LIQUID),
                Cubiceos.zPhase(fam, Measured.exact(0.3), Measured.exact(0.03), Phase.LIQUID), "zPhase");
        same(Cubiceos.pressureAlpha(fam, 0, 0.0, 0.0, 0.0, c, 332.901, 0.001),
                Cubiceos.pressureAlpha(fam, 0, 0.0, 0.0, 0.0, tc, pc, om, Measured.exact(332.901),
                        Measured.exact(0.001)), "pressureAlpha");
        same(Cubiceos.zAlpha(fam, 0, 0.0, 0.0, 0.0, c, 330.0, 1.0e6, Phase.VAPOR),
                Cubiceos.zAlpha(fam, 0, 0.0, 0.0, 0.0, tc, pc, om, Measured.exact(330.0), p, Phase.VAPOR),
                "zAlpha");
        Cubiceos.Roots roots = Cubiceos.zRoots(fam, 0.3, 0.03);
        UncertainResult[] rm = Cubiceos.zRoots(fam, Measured.exact(0.3), Measured.exact(0.03));
        check(roots.count() >= 1 && rm.length >= roots.count(), "zRoots count");
        for (int i = 0; i < roots.count(); i++) {
            same(roots.z()[i], rm[i], "zRoots " + i);
        }
        double[] sat = Cubiceos.saturationZ(fam, c, 300.0);
        UncertainResult[] satm = Cubiceos.saturationZ(fam, tc, pc, om, t);
        same(sat[0], satm[0], "saturationZ liquid");
        same(sat[1], satm[1], "saturationZ vapor");
        double[] ad = Cubiceos.alphaDerivs(0, 0.0, 0.0, 0.0, 190.564, 133.3948);
        UncertainResult[] adm = Cubiceos.alphaDerivs(0, 0.0, 0.0, 0.0, Measured.exact(190.564), Measured.exact(133.3948));
        for (int i = 0; i < 3; i++) {
            same(ad[i], adm[i], "alphaDerivs " + i);
        }
        // plain float calls, no cast; return types stay float.
        near(Cubiceos.mFactor(fam, 0.1521f), Cubiceos.mFactor(fam, 0.1521), "mFactor f32");
        near(Cubiceos.alpha(fam, 0.1521f, 0.8f), Cubiceos.alpha(fam, 0.1521, 0.8), "alpha f32");
        near(Cubiceos.pureA(fam, cf, 300.0f), Cubiceos.pureA(fam, c, 300.0), "pureA f32");
        near(Cubiceos.pureDaDt(fam, cf, 300.0f), Cubiceos.pureDaDt(fam, c, 300.0), "pureDaDt f32");
        near(Cubiceos.pureB(fam, cf), Cubiceos.pureB(fam, c), "pureB f32");
        near(Cubiceos.wilsonK(cf, 300.0f, 1.0e6f), Cubiceos.wilsonK(c, 300.0, 1.0e6), "wilsonK f32");
        near(Cubiceos.wilsonLnK(cf, 300.0f, 1.0e6f), Cubiceos.wilsonLnK(c, 300.0, 1.0e6), "wilsonLnK f32");
        near(Cubiceos.wilsonPressure(cf, 300.0f), Cubiceos.wilsonPressure(c, 300.0), "wilsonPressure f32");
        near(Cubiceos.lnPhiShift(1e-5f, 300.0f, 1.0e5f), Cubiceos.lnPhiShift(1e-5, 300.0, 1.0e5), "lnPhiShift f32");
        near(Cubiceos.zPhase(fam, 0.3f, 0.03f, Phase.LIQUID), Cubiceos.zPhase(fam, 0.3, 0.03, Phase.LIQUID),
                "zPhase f32");
        float[] adf = Cubiceos.alphaDerivs(0, 0f, 0f, 0f, 190.564f, 133.3948f);
        check(adf.length == 3, "alphaDerivs f32 length");
        // the declared return types of the plain methods are unchanged.
        find("mFactor", double.class, Family.class, double.class);
        find("mFactor", float.class, Family.class, float.class);
        find("pureA", double.class, Family.class, Cubiceos.Component.class, double.class);
        find("pureA", float.class, Family.class, Cubiceos.ComponentF32.class, float.class);
        find("zRoots", Cubiceos.Roots.class, Family.class, double.class, double.class);
        find("zRoots", Cubiceos.RootsF32.class, Family.class, float.class, float.class);
        find("saturationZ", double[].class, Family.class, Cubiceos.Component.class, double.class);
        find("saturationZ", float[].class, Family.class, Cubiceos.ComponentF32.class, float.class);
        // an error of a plain call keeps its message and kind.
        try {
            Cubiceos.pureB(fam, new Cubiceos.Component(-1.0, 4.599e6, 0.011));
            check(false, "no error");
        } catch (CubicEosException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("tc")
                    && e.reason().equals("must be finite and greater than 0"), "plain error " + e.getMessage());
        }
        System.out.println("CompatTest: passed");
    }
}
