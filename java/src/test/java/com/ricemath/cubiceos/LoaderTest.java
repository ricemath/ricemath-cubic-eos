package com.ricemath.cubiceos;

import java.nio.file.Files;
import java.nio.file.Path;

/** Given a packaged native library, verifies loading, diagnostics and process cleanup. */
public final class LoaderTest {
    private LoaderTest() {}

    public static void main(String[] args) throws Exception {
        if (args.length == 1 && args[0].equals("missing")) {
            System.setProperty("os.name", "Unsupported OS");
            System.setProperty("os.arch", "unsupported-cpu");
            try {
                Cubiceos.version();
                throw new AssertionError("missing platform must fail");
            } catch (UnsatisfiedLinkError e) {
                ErrorTest.check(e.getMessage().contains("unsupportedos-unsupported-cpu"), e.getMessage());
                ErrorTest.check(e.getMessage().contains(Native.PROPERTY), e.getMessage());
            }
        } else if (args.length == 1 && args[0].equals("loaded")) {
            ErrorTest.check(!Cubiceos.version().isEmpty(), "packed version");
        } else {
            Path root = Files.createTempDirectory("cubiceos-loader-test-");
            String executable = Path.of(System.getProperty("java.home"), "bin", "java").toString();
            for (String mode : new String[] {"loaded", "missing"}) {
                ProcessBuilder builder = new ProcessBuilder(executable, "--enable-native-access=ALL-UNNAMED",
                        "-Djava.library.path=", "-Djava.io.tmpdir=" + root,
                        "-cp", System.getProperty("java.class.path"), LoaderTest.class.getName(), mode);
                for (String key : new String[] {Native.ENVIRONMENT, "JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS", "_JAVA_OPTIONS"}) {
                    builder.environment().remove(key);
                }
                ErrorTest.check(builder.inheritIO().start().waitFor() == 0, "loader child " + mode);
                try (var paths = Files.list(root)) {
                    ErrorTest.check(paths.findAny().isEmpty(), "extracted files must be removed at process exit");
                }
            }
            Files.delete(root);
        }
        System.out.println("LoaderTest: passed");
    }
}
