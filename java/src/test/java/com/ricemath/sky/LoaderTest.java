package com.ricemath.sky;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Exercise the loader in fresh JVMs so each test starts with no loaded library. */
public final class LoaderTest {
    private LoaderTest() {}

    private static String platform() {
        String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
        os = os.startsWith("windows") ? "windows" : os.startsWith("mac") ? "macos" : os;
        String arch = System.getProperty("os.arch").toLowerCase(java.util.Locale.ROOT);
        arch = arch.equals("amd64") ? "x86_64" : arch.equals("arm64") ? "aarch64" : arch;
        return os + "-" + arch;
    }

    private static void probe(String property, String environment, String path,
                              String classpath, boolean success) throws Exception {
        Path temporary = Files.createTempDirectory(Path.of("target/java"), "loader-process-").toAbsolutePath();
        var command = new ArrayList<String>();
        command.add(Path.of(System.getProperty("java.home"), "bin", "java").toString());
        command.add("-XX:-UsePerfData");
        command.add("--enable-native-access=ALL-UNNAMED");
        command.add("-Djava.library.path=" + path);
        command.add("-Djava.io.tmpdir=" + temporary);
        if (property != null) command.add("-Dricemath.sky.lib=" + property);
        command.addAll(java.util.List.of("-cp", classpath, LoaderTest.class.getName(), "probe"));
        var builder = new ProcessBuilder(command);
        builder.environment().remove("RICEMATH_SKY_LIB");
        if (environment != null) builder.environment().put("RICEMATH_SKY_LIB", environment);
        var process = builder.start();
        if (!process.waitFor(10, TimeUnit.SECONDS)) {
            process.destroyForcibly();
            throw new AssertionError("loader probe timed out");
        }
        try (var files = Files.list(temporary)) {
            if (files.findAny().isPresent()) throw new AssertionError("extracted library survived process exit");
        }
        Files.delete(temporary);
        String text = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if (success ? process.exitValue() != 0 : process.exitValue() != 2
            || !text.contains("ricemath.sky.lib") || !text.contains(platform())
            || !text.contains(System.mapLibraryName("ricemath_sky_capi")))
            throw new AssertionError("loader probe: " + text);
    }

    /** Run loader order, resource extraction, fallback, and missing-library checks.
     * @param args internal probe flag or empty
     * @throws Exception if a JVM or jar cannot be started
     */
    public static void main(String[] args) throws Exception {
        if (args.length != 0) {
            try {
                System.out.println(Sky.version());
                try (var files = Files.list(Path.of(System.getProperty("java.io.tmpdir")))) {
                    for (Path folder : files.toList()) {
                        if (Files.getFileStore(folder).supportsFileAttributeView("posix")
                            && !Files.getPosixFilePermissions(folder).equals(
                                java.nio.file.attribute.PosixFilePermissions.fromString("rwx------")))
                            throw new AssertionError("extraction directory is not private");
                    }
                }
            }
            catch (UnsatisfiedLinkError e) { System.out.println(e.getMessage()); System.exit(2); }
            return;
        }
        String library = Path.of(System.getProperty("ricemath.sky.lib")).toAbsolutePath().toString();
        String directory = Path.of(library).getParent().toString();
        String missing = Path.of("target/java/missing").toAbsolutePath().toString();
        probe(library, missing, missing, "target/java", true);
        probe(missing, library, missing, "target/java", true);
        probe(null, null, directory, "target/java", true);
        probe(missing, missing, missing, "target/java", false);
        Path jar = Path.of("target/java/loader-test.jar");
        Path emptyJar = Path.of("target/java/loader-empty.jar");
        try (var output = new JarOutputStream(Files.newOutputStream(jar));
             var files = Files.walk(Path.of("target/java/com"))) {
            for (Path file : files.filter(p -> p.toString().endsWith(".class")).toList()) {
                output.putNextEntry(new JarEntry(Path.of("target/java").relativize(file).toString().replace('\\', '/')));
                Files.copy(file, output);
                output.closeEntry();
            }
        }
        Files.copy(jar, emptyJar, java.nio.file.StandardCopyOption.REPLACE_EXISTING);
        probe(null, null, missing, emptyJar.toString(), false);
        try (var output = new java.util.zip.ZipOutputStream(Files.newOutputStream(jar));
             var original = new java.util.jar.JarFile(emptyJar.toFile())) {
            for (var entry : original.stream().toList()) {
                output.putNextEntry(new JarEntry(entry.getName()));
                try (var input = original.getInputStream(entry)) { input.transferTo(output); }
                output.closeEntry();
            }
            output.putNextEntry(new JarEntry("native/" + platform() + "/" + System.mapLibraryName("ricemath_sky_capi")));
            Files.copy(Path.of(library), output);
            output.closeEntry();
        }
        probe(null, null, missing, jar.toString(), true);
        System.out.println("loader: property, environment, packed jar, system path, and diagnostic passed");
    }
}
