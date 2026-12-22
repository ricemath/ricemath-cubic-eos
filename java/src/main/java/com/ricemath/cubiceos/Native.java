package com.ricemath.cubiceos;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Locale;
import java.util.Optional;
import java.util.concurrent.ConcurrentHashMap;

/** Loads the C library and calls its functions. Not part of the public interface. */
@SuppressWarnings("restricted")
final class Native {
    static final String PROPERTY = "ricemath.cubic-eos.lib";
    static final String ENVIRONMENT = "RICEMATH_CUBIC_EOS_LIB";
    private static final String BASE = "ricemath_cubic_eos_capi";
    private static final long DETAIL_SIZE = 208;
    private static final Linker LINKER = Linker.nativeLinker();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static volatile SymbolLookup lookup;

    private Native() {}

    static String fileName() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        if (os.contains("win")) {
            return BASE + ".dll";
        }
        if (os.contains("mac")) {
            return "lib" + BASE + ".dylib";
        }
        return "lib" + BASE + ".so";
    }

    private static SymbolLookup load() {
        SymbolLookup found = lookup;
        if (found != null) {
            return found;
        }
        synchronized (Native.class) {
            if (lookup == null) {
                lookup = open();
            }
            return lookup;
        }
    }

    private static SymbolLookup open() {
        String path = System.getProperty(PROPERTY);
        if (path == null || path.isEmpty()) {
            path = System.getenv(ENVIRONMENT);
        }
        if (path != null && !path.isEmpty()) {
            return SymbolLookup.libraryLookup(Path.of(path), Arena.global());
        }
        Path packed = unpack();
        if (packed != null) {
            return SymbolLookup.libraryLookup(packed, Arena.global());
        }
        try {
            return SymbolLookup.libraryLookup(fileName(), Arena.global());
        } catch (IllegalArgumentException e) {
            throw new UnsatisfiedLinkError("cannot find the C library " + fileName() + ": set the system property "
                    + PROPERTY + " or the environment variable " + ENVIRONMENT + " to the file " + fileName());
        }
    }

    private static Path unpack() {
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT).replace(" ", "");
        String resource = "/native/" + os + "-" + arch + "/" + fileName();
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in == null) {
                return null;
            }
            Path dir = Files.createTempDirectory("ricemath-cubic-eos");
            Path file = dir.resolve(fileName());
            Files.copy(in, file);
            file.toFile().deleteOnExit();
            dir.toFile().deleteOnExit();
            return file;
        } catch (IOException e) {
            return null;
        }
    }

    private static MethodHandle handle(String name, String sig) {
        return HANDLES.computeIfAbsent(name, key -> {
            Optional<MemorySegment> symbol = load().find(key);
            if (symbol.isEmpty()) {
                throw new UnsatisfiedLinkError("the C library has no function " + key + "; expected file "
                        + fileName() + " (property " + PROPERTY + ")");
            }
            MemoryLayout[] layouts = new MemoryLayout[sig.length()];
            for (int i = 0; i < layouts.length; i++) {
                layouts[i] = switch (sig.charAt(i)) {
                    case 'p' -> ValueLayout.ADDRESS;
                    case 'j' -> ValueLayout.JAVA_LONG;
                    case 'i' -> ValueLayout.JAVA_INT;
                    case 'd' -> ValueLayout.JAVA_DOUBLE;
                    default -> ValueLayout.JAVA_FLOAT;
                };
            }
            return LINKER.downcallHandle(symbol.get(), FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
        });
    }

    /** Calls a function by name; sig has one letter per argument (p pointer, j size, i int, d double, f float). */
    static int call(String name, String sig, Object... args) {
        try {
            return (int) handle(name, sig).invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException("call of " + name + " failed", t);
        }
    }

    static String version() {
        try {
            MemorySegment text = (MemorySegment) LINKER.downcallHandle(load().find("rm_cubiceos_version").orElseThrow(),
                    FunctionDescriptor.of(ValueLayout.ADDRESS)).invokeExact();
            return text.reinterpret(256).getString(0, StandardCharsets.UTF_8);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException("call of rm_cubiceos_version failed", t);
        }
    }

    static MemorySegment detail(Arena a) {
        return a.allocate(DETAIL_SIZE, 8);
    }

    static void check(int rc, MemorySegment d) {
        if (rc == 0) {
            return;
        }
        int position = (rc >> 8) - 1;
        int mask = d.get(ValueLayout.JAVA_INT, 4);
        long[] counts = {d.get(ValueLayout.JAVA_LONG, 8), d.get(ValueLayout.JAVA_LONG, 16), d.get(ValueLayout.JAVA_LONG, 24)};
        double[] values = {d.get(ValueLayout.JAVA_DOUBLE, 32), d.get(ValueLayout.JAVA_DOUBLE, 40)};
        throw new CubicEosException(ErrorKind.of(rc), position, mask, counts, values, text(d, 48, 32), text(d, 80, 128));
    }

    private static String text(MemorySegment d, long off, int max) {
        int n = 0;
        while (n < max && d.get(ValueLayout.JAVA_BYTE, off + n) != 0) {
            n++;
        }
        return new String(d.asSlice(off, n).toArray(ValueLayout.JAVA_BYTE), StandardCharsets.UTF_8);
    }
}
