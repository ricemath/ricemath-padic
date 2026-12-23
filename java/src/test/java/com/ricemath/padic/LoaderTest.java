package com.ricemath.padic;

import java.nio.file.Files;
import java.nio.file.Path;
import java.time.Duration;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Uses fresh JVMs to check loader priority, packed resources, system paths and diagnostics. */
public final class LoaderTest {
    private LoaderTest() { }

    private static void run(List<String> options, String environment, String extraClasspath, boolean ok)
            throws Exception {
        var command = new ArrayList<String>();
        command.add(Path.of(System.getProperty("java.home"), "bin", "java").toString());
        command.add("--enable-native-access=ALL-UNNAMED");
        command.addAll(options);
        command.add("-cp");
        command.add(System.getProperty("java.class.path") + extraClasspath);
        command.add(LoaderTest.class.getName());
        command.add("probe");
        var builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_PADIC_LIB");
        builder.environment().remove("LD_LIBRARY_PATH");
        builder.environment().remove("DYLD_LIBRARY_PATH");
        if (environment != null) { builder.environment().put("RICEMATH_PADIC_LIB", environment); }
        var process = builder.start();
        if (!process.waitFor(Duration.ofSeconds(8).toMillis(), TimeUnit.MILLISECONDS)) {
            process.destroyForcibly();
            throw new AssertionError("Loader probe timed out");
        }
        String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if ((process.exitValue() == 0) != ok) { throw new AssertionError(output); }
        if (!ok && (!output.contains("ricemath.padic.lib")
                || !output.contains(System.mapLibraryName("ricemath_padic_capi"))
                || (options.contains("-Dos.arch=missing-arch") && !output.contains("missing-arch")))) {
            throw new AssertionError("Incomplete loader diagnostic: " + output);
        }
    }

    private static String platform() {
        String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
        os = os.startsWith("windows") ? "windows" : os.startsWith("mac") ? "macos" : "linux";
        String arch = System.getProperty("os.arch");
        return os + "-" + (arch.equals("amd64") ? "x86_64" : arch.equals("arm64") ? "aarch64" : arch);
    }

    /** Runs loader probes.
     * @param args optional probe mode
     */
    public static void main(String[] args) throws Exception {
        if (args.length != 0) { System.out.println(Padic.version()); return; }
        String library = System.getProperty("ricemath.padic.lib");
        if (library == null) { library = System.getenv("RICEMATH_PADIC_LIB"); }
        Path path = Path.of(library).toAbsolutePath();
        String missing = path.resolveSibling("missing-library").toString();
        run(List.of("-Dricemath.padic.lib=" + path), missing, "", true);
        run(List.of(), path.toString(), "", true);
        run(List.of("-Dricemath.padic.lib=" + missing), path.toString(), "", false);
        run(List.of("-Djava.library.path=" + path.getParent()), null, "", true);
        run(List.of("-Djava.library.path=" + missing), null, "", false);
        Path packed = Files.createTempFile(Path.of("target/java"), "loader-", ".jar");
        try (var jar = new JarOutputStream(Files.newOutputStream(packed))) {
            jar.putNextEntry(new JarEntry("native/" + platform() + "/" + path.getFileName()));
            Files.copy(path, jar);
            jar.closeEntry();
        }
        Path temporary = Files.createTempDirectory(Path.of("target/java"), "private-loader-").toAbsolutePath();
        run(List.of("-Djava.library.path=" + missing, "-Djava.io.tmpdir=" + temporary), null,
            java.io.File.pathSeparator + packed.toAbsolutePath(), true);
        try (var entries = Files.list(temporary)) {
            if (entries.findAny().isPresent()) { throw new AssertionError("Extracted library survived JVM exit"); }
        }
        Files.delete(temporary);
        Files.delete(packed);
        run(List.of("-Dos.arch=missing-arch", "-Djava.library.path=" + missing), null, "", false);
        System.out.println("Java loader priority, jar resource, system path and diagnostics: PASS");
    }
}
