package com.ricemath.sky;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.regex.Pattern;
import javax.tools.ToolProvider;

/** Compile and run the Java user page examples. */
public final class PageTest {
    private PageTest() {}

    /** Execute both examples and compare their output with the page.
     * @param args unused
     * @throws Exception if an example cannot compile or run
     */
    public static void main(String[] args) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        var matcher = Pattern.compile("```java\\n(.*?)\\n```.*?```text\\n(.*?)\\n```", Pattern.DOTALL).matcher(page);
        int count = 0;
        var output = Path.of("target/java-page");
        Files.createDirectories(output);
        while (matcher.find()) {
            String source = matcher.group(1), expected = matcher.group(2) + "\n";
            if (!source.contains("public class Example"))
                source = "import com.ricemath.sky.Sky;\npublic class Example { public static void main(String[] args) {\n"
                    + source + "\n}}\n";
            var file = output.resolve("Example.java");
            Files.writeString(file, source);
            int code = ToolProvider.getSystemJavaCompiler().run(null, null, null,
                "--release", "22", "-Xlint:all", "-Werror", "-cp", "target/java", "-d", output.toString(), file.toString());
            if (code != 0) throw new AssertionError("page example compilation failed");
            var process = new ProcessBuilder(Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                "-XX:-UsePerfData", "--enable-native-access=ALL-UNNAMED", "-Dricemath.sky.lib=" + System.getProperty("ricemath.sky.lib"),
                "-cp", "target/java" + java.io.File.pathSeparator + output, "Example").start();
            String actual = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
            String errors = new String(process.getErrorStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
            if (process.waitFor() != 0 || !actual.replace("\r\n", "\n").equals(expected))
                throw new AssertionError("page example differs: " + actual + errors);
            count++;
        }
        if (count != 2) throw new AssertionError("expected two page examples");
        checkFunctionCoverage();
        checkFunctions(page, Files.readString(Path.of("capi/include/ricemath_sky.h")));
        System.out.println("page: both examples and all C functions passed");
    }

    private static void checkFunctions(String page, String headerText) {
        var header = Pattern.compile("(?:int32_t |const char \\*)rm_sky_(\\w+)\\(")
            .matcher(headerText);
        while (header.find()) {
            String function = header.group(1);
            // The forms of this language come with its own task.
            String base = function.replaceFirst("_(f32|ratio|i64)$", "");
            if (!base.equals(function) && headerText.contains("rm_sky_" + base + "(")) { continue; }
            String[] words = function.split("_");
            StringBuilder name = new StringBuilder(words[0]);
            for (int i = 1; i < words.length; i++)
                name.append(Character.toUpperCase(words[i].charAt(0))).append(words[i].substring(1));
            if (!page.contains("### `" + name + "`")) throw new AssertionError("missing page function " + name);
        }
    }

    private static void checkFunctionCoverage() {
        String plain = "int32_t rm_sky_probe(double value);\n";
        String forms = "";
        for (String suffix : new String[] {"f32", "ratio", "i64"}) {
            String form = "int32_t rm_sky_probe_" + suffix + "(void);\n";
            forms += form;
            // An ending alone must not hide an export with no plain function.
            expectMissing("### `probe`", form);
        }
        checkFunctions("### `probe`", plain + forms);
        // Deferred forms must not hide missing documentation for the plain API.
        expectMissing("", plain + forms);
        expectMissing("### `probe`", plain + "int32_t rm_sky_probe_other(void);\n");
    }

    private static void expectMissing(String page, String header) {
        try {
            checkFunctions(page, header);
        } catch (AssertionError expected) {
            return;
        }
        throw new AssertionError("missing page function was accepted");
    }
}
