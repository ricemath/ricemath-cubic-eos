package com.ricemath.cubiceos;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Fails when a function of the C header has neither a Java method nor a named reason in java/README.md. */
public final class CoverageTest {
    private CoverageTest() {}

    static String camel(String snake) {
        String[] parts = snake.split("_");
        StringBuilder b = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            b.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return b.toString();
    }

    static boolean isF32(Method m) {
        if (m.getName().endsWith("F32")) {
            return true;
        }
        for (Class<?> p : m.getParameterTypes()) {
            String n = p.getSimpleName();
            if (n.contains("float") || n.contains("F32")) {
                return true;
            }
        }
        return false;
    }

    public static void main(String[] args) throws Exception {
        String header = Files.readString(Path.of(args[0]));
        String readme = Files.readString(Path.of(args[1]));
        Set<String> excused = new HashSet<>();
        Matcher ex = Pattern.compile("(?m)^Not in Java: (.+)$").matcher(readme);
        while (ex.find()) {
            Matcher n = Pattern.compile("rm_cubiceos_\\w+").matcher(ex.group(1));
            while (n.find()) {
                excused.add(n.group());
            }
        }
        List<String> functions = new ArrayList<>();
        Matcher f = Pattern.compile("(?m)^(?:int32_t|const char \\*) (rm_cubiceos_\\w+)\\(").matcher(header);
        while (f.find()) {
            functions.add(f.group(1));
        }
        int failures = 0;
        for (String fn : functions) {
            boolean f32 = fn.endsWith("_f32");
            String base = camel((f32 ? fn.substring(0, fn.length() - 4) : fn).substring("rm_cubiceos_".length()));
            boolean found = false;
            for (Method m : Cubiceos.class.getDeclaredMethods()) {
                if (!Modifier.isPublic(m.getModifiers())) {
                    continue;
                }
                boolean name = m.getName().equals(base) || m.getName().equals(base + "F32");
                if (name && (isF32(m) == f32 || base.equals("version"))) {
                    found = true;
                }
            }
            if (!found && !excused.contains(fn)) {
                System.err.println("no Java method and no reason in java/README.md: " + fn);
                failures++;
            }
            if (found && excused.contains(fn)) {
                System.err.println("has a Java method but is listed as not available: " + fn);
                failures++;
            }
        }
        if (functions.size() < 70) {
            System.err.println("the header lists too few functions: " + functions.size());
            failures++;
        }
        if (failures > 0) {
            System.exit(1);
        }
        System.out.println("CoverageTest: " + functions.size() + " functions covered, " + excused.size() + " with a reason");
    }
}
