package com.ricemath.cubiceos;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.lang.reflect.InvocationTargetException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Replays the results that the Rust crate gives for every row of the test fixtures. The rows are
 * lines R of the file named by the first argument; the second argument is wasm/src/lib.rs, which
 * names the functions by number.
 */
public final class ReplayTest {
    private ReplayTest() {}

    private static double[] vals;
    private static int pos;

    private static double next() {
        return vals[pos++];
    }

    private static Object scalar(Class<?> t) {
        double v = next();
        return t == float.class ? (Object) (float) v : (Object) v;
    }

    private static Object array(Class<?> t, int n) {
        if (t == float[].class) {
            float[] r = new float[n];
            for (int i = 0; i < n; i++) {
                r[i] = (float) next();
            }
            return r;
        }
        double[] r = new double[n];
        for (int i = 0; i < n; i++) {
            r[i] = next();
        }
        return r;
    }

    private static Object component(boolean f32) {
        double tc = next();
        double pc = next();
        double om = next();
        return f32 ? (Object) new Cubiceos.ComponentF32((float) tc, (float) pc, (float) om) : (Object) new Cubiceos.Component(tc, pc, om);
    }

    private static Object[] decode(Method m) {
        Class<?>[] types = m.getParameterTypes();
        Object[] out = new Object[types.length];
        int n = 0;
        if (types[0].isArray() && types[0].getComponentType().isPrimitive()) {
            n = (int) next();
        }
        for (int i = 0; i < types.length; i++) {
            Class<?> t = types[i];
            String name = t.getSimpleName();
            if (t == Family.class) {
                out[i] = Family.values()[(int) next()];
            } else if (t == Phase.class) {
                out[i] = Phase.values()[(int) next()];
            } else if (name.startsWith("Component") && t.isArray()) {
                n = (int) next();
                Object arr = java.lang.reflect.Array.newInstance(t.getComponentType(), n);
                for (int k = 0; k < n; k++) {
                    java.lang.reflect.Array.set(arr, k, component(name.contains("F32")));
                }
                out[i] = arr;
            } else if (name.startsWith("Component")) {
                out[i] = component(name.contains("F32"));
            } else if (name.startsWith("Mixture")) {
                boolean f32 = name.contains("F32");
                Family fam = Family.values()[(int) next()];
                n = (int) next();
                Object cs = java.lang.reflect.Array.newInstance(f32 ? Cubiceos.ComponentF32.class : Cubiceos.Component.class, n);
                for (int k = 0; k < n; k++) {
                    java.lang.reflect.Array.set(cs, k, component(f32));
                }
                int nk = (int) next();
                Object kij = array(f32 ? float[].class : double[].class, nk);
                out[i] = f32 ? (Object) new Cubiceos.MixtureF32(fam, (Cubiceos.ComponentF32[]) cs, (float[]) kij)
                        : (Object) new Cubiceos.Mixture(fam, (Cubiceos.Component[]) cs, (double[]) kij);
            } else if (t.isArray()) {
                out[i] = array(t, n);
            } else {
                out[i] = scalar(t);
            }
        }
        return out;
    }

    private static void flat(Object r, List<Double> out) throws ReflectiveOperationException {
        if (r instanceof Double d) {
            out.add(d);
        } else if (r instanceof Float f) {
            out.add((double) f);
        } else if (r instanceof Integer i) {
            out.add((double) i);
        } else if (r instanceof double[] a) {
            for (double v : a) {
                out.add(v);
            }
        } else if (r instanceof float[] a) {
            for (float v : a) {
                out.add((double) v);
            }
        } else if (r.getClass().getSimpleName().startsWith("Roots")) {
            int count = (Integer) r.getClass().getMethod("count").invoke(r);
            out.add((double) count);
            List<Double> z = new ArrayList<>();
            flat(r.getClass().getMethod("z").invoke(r), z);
            for (int i = 0; i < 3; i++) {
                out.add(i < z.size() ? z.get(i) : 0.0);
            }
        } else if (r.getClass().getSimpleName().startsWith("Flash")) {
            Class<?> c = r.getClass();
            out.add((double) ((FlashPhase) c.getMethod("phase").invoke(r)).ordinal());
            for (String f : new String[] {"v", "zLiquid", "zVapor", "iterations", "x", "y"}) {
                flat(c.getMethod(f).invoke(r), out);
            }
        } else if (r.getClass().isRecord()) {
            for (var comp : r.getClass().getRecordComponents()) {
                if (!comp.getName().equals("k")) {
                    flat(comp.getAccessor().invoke(r), out);
                }
            }
        } else {
            throw new AssertionError("unknown result " + r.getClass());
        }
    }

    private static Method find(String name, boolean f32) {
        for (Method m : Cubiceos.class.getDeclaredMethods()) {
            if (Modifier.isPublic(m.getModifiers()) && (m.getName().equals(name) || m.getName().equals(name + "F32"))
                    && CoverageTest.isF32(m) == f32) {
                return m;
            }
        }
        throw new AssertionError("no method " + name + (f32 ? " (f32)" : ""));
    }

    private static double[] parse(String s) {
        if (s.equals("-")) {
            return new double[0];
        }
        String[] parts = s.split(",");
        double[] r = new double[parts.length];
        for (int i = 0; i < r.length; i++) {
            r[i] = Double.longBitsToDouble(Long.parseUnsignedLong(parts[i], 16));
        }
        return r;
    }

    public static void main(String[] args) throws Exception {
        List<String> names = new ArrayList<>();
        String lib = Files.readString(Path.of(args[1]));
        Matcher block = Pattern.compile("FUNCTION_NAMES: \\[&CStr; \\d+\\] = \\[(.*?)\\];", Pattern.DOTALL).matcher(lib);
        if (!block.find()) {
            throw new AssertionError("function names not found");
        }
        Matcher nm = Pattern.compile("c\"(\\w+)\"").matcher(block.group(1));
        while (nm.find()) {
            names.add(CoverageTest.camel(nm.group(1)));
        }
        int rows = 0;
        int errors = 0;
        int bad = 0;
        long declared = -1;
        for (String line : Files.readAllLines(Path.of(args[0]))) {
            if (line.startsWith("END ")) {
                declared = Long.parseLong(line.substring(4).trim());
            }
            if (!line.startsWith("R\t")) {
                continue;
            }
            String[] f = line.split("\t");
            boolean f32 = f[1].equals("f32");
            Method m = find(names.get(Integer.parseInt(f[2])), f32);
            double tol = f32 ? 1e-6 : 1e-12;
            vals = parse(f[4]);
            pos = 0;
            double[] want = parse(f[5]);
            int status = Integer.parseInt(f[6]);
            rows++;
            try {
                Object[] a = decode(m);
                Object r = m.invoke(null, a);
                if (status != 0) {
                    System.err.println(f[3] + ": expected an error, got a result");
                    bad++;
                    continue;
                }
                List<Double> got = new ArrayList<>();
                if (r != null) {
                    flat(r, got);
                }
                boolean ok = got.size() == want.length;
                for (int i = 0; ok && i < want.length; i++) {
                    double g = got.get(i);
                    ok = (Double.isNaN(g) && Double.isNaN(want[i])) || Math.abs(g - want[i]) <= tol * Math.max(1.0, Math.abs(want[i]));
                }
                if (!ok) {
                    System.err.println(f[3] + " " + m.getName() + ": got " + got + " want " + java.util.Arrays.toString(want));
                    bad++;
                }
            } catch (InvocationTargetException e) {
                if (e.getCause() instanceof CubicEosException ce && status != 0) {
                    errors++;
                    if (ce.kind().ordinal() + 1 != (status & 255)) {
                        System.err.println(f[3] + ": kind " + ce.kind() + " for status " + status);
                        bad++;
                    }
                } else {
                    System.err.println(f[3] + " " + m.getName() + ": " + e.getCause());
                    bad++;
                }
            }
        }
        if (rows == 0 || declared != rows || bad > 0) {
            System.err.println("ReplayTest: failed, rows " + rows + " declared " + declared + " bad " + bad);
            System.exit(1);
        }
        System.out.println("ReplayTest: " + rows + " rows agree (" + errors + " rejected as in the fixtures)");
    }
}
