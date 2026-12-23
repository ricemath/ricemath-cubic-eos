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

    static String platform() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT).replace(" ", "");
        os = os.startsWith("windows") ? "windows" : os.equals("macosx") || os.equals("darwin") ? "macos" : os;
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        return os + "-" + arch;
    }

    static String fileName() {
        String os = platform();
        if (os.startsWith("windows-")) {
            return BASE + ".dll";
        }
        if (os.startsWith("macos-")) {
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
        return unpack();
    }

    private static SymbolLookup unpack() {
        String resource = "/native/" + platform() + "/" + fileName();
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in == null) {
                throw new UnsatisfiedLinkError("jar has no C library for " + platform()
                        + "; set the system property " + PROPERTY + " to a C library file");
            }
            Path dir = Files.createTempDirectory("ricemath-cubic-eos-");
            Path file = dir.resolve(fileName());
            Arena arena = Arena.ofShared();
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                arena.close();
                try {
                    Files.deleteIfExists(file);
                    Files.deleteIfExists(dir);
                } catch (IOException e) {
                    dir.toFile().deleteOnExit();
                    file.toFile().deleteOnExit();
                }
            }, "cubiceos-native-cleanup"));
            Files.copy(in, file);
            return SymbolLookup.libraryLookup(file, arena);
        } catch (IOException | IllegalArgumentException e) {
            UnsatisfiedLinkError error = new UnsatisfiedLinkError("cannot load C library for " + platform()
                    + "; set the system property " + PROPERTY + ": " + e.getMessage());
            error.initCause(e);
            throw error;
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
