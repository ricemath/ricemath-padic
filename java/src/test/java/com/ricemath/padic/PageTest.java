package com.ricemath.padic;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.concurrent.TimeUnit;
import java.util.regex.Pattern;
import javax.tools.ToolProvider;

/** Compiles and runs both user-page examples, comparing their printed output. */
public final class PageTest {
    private PageTest() { }

    private static void example(String name, String source, String expected) throws Exception {
        Path directory = Path.of("target/java-examples");
        Files.createDirectories(directory);
        Path file = directory.resolve(name + ".java");
        Files.writeString(file, source);
        int code = ToolProvider.getSystemJavaCompiler().run(null, null, null,
            "--release", "22", "-Xlint:all", "-Werror", "-cp", System.getProperty("java.class.path"),
            "-d", directory.toString(), file.toString());
        if (code != 0) { throw new AssertionError("Example compilation failed"); }
        var process = new ProcessBuilder(
            Path.of(System.getProperty("java.home"), "bin", "java").toString(),
            "--enable-native-access=ALL-UNNAMED", "-Dricemath.padic.lib=" + System.getProperty("ricemath.padic.lib"),
            "-cp", System.getProperty("java.class.path") + java.io.File.pathSeparator + directory, name)
            .redirectErrorStream(true).start();
        if (!process.waitFor(8, TimeUnit.SECONDS)) {
            process.destroyForcibly(); throw new AssertionError("Example timed out");
        }
        String output = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8).replace("\r\n", "\n");
        if (process.exitValue() != 0 || !output.equals(expected)) { throw new AssertionError(output); }
    }

    /** Verifies example output and API sections.
     * @param args unused
     */
    public static void main(String[] args) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        var javaBlocks = Pattern.compile("```java\\n(.*?)```", Pattern.DOTALL).matcher(page);
        var text = Pattern.compile("```text\\n(.*?)```", Pattern.DOTALL).matcher(page);
        if (!javaBlocks.find() || !text.find()) { throw new AssertionError("Missing complete example"); }
        example("Example", javaBlocks.group(1), text.group(1));
        if (!javaBlocks.find() || !text.find()) { throw new AssertionError("Missing error example"); }
        example("ErrorExample", "import com.ricemath.padic.Padic;\nimport java.math.BigInteger;\n"
            + "public class ErrorExample { public static void main(String[] args) {\n"
            + javaBlocks.group(1) + "\n} }\n", text.group(1));
        for (var method : Padic.class.getDeclaredMethods()) {
            if (java.lang.reflect.Modifier.isPublic(method.getModifiers())
                    && !page.contains("### " + method.getName() + "\n")) {
                throw new AssertionError("No user section for " + method.getName());
            }
        }
        System.out.println("Java page examples and every public method: PASS");
    }
}
