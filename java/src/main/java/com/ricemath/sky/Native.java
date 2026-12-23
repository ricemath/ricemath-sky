package com.ricemath.sky;

import java.io.IOException;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Objects;
import java.util.Locale;
import java.util.concurrent.ConcurrentHashMap;
import java.util.function.BiConsumer;
import java.util.function.DoubleFunction;

@SuppressWarnings("restricted") // The FFM boundary validates layouts and confines every call.
final class Native {
    static final ValueLayout.OfDouble D = ValueLayout.JAVA_DOUBLE;
    static final ValueLayout.OfInt I = ValueLayout.JAVA_INT;
    static final ValueLayout.OfLong L = ValueLayout.JAVA_LONG;
    static final ValueLayout.OfByte B = ValueLayout.JAVA_BYTE;
    static final MemoryLayout SIZE_T = Linker.nativeLinker().canonicalLayouts().get("size_t");
    static Object count(int size) {
        if (SIZE_T.byteSize() == 8) return Long.valueOf(size);
        return Integer.valueOf(size);
    }
    private Native() {}

    static MemoryLayout struct(MemoryLayout... fields) {
        var parts = new java.util.ArrayList<MemoryLayout>();
        long size = 0, alignment = 1;
        for (var field : fields) {
            long pad = (field.byteAlignment() - size % field.byteAlignment()) % field.byteAlignment();
            if (pad != 0) { parts.add(MemoryLayout.paddingLayout(pad)); size += pad; }
            parts.add(field); size += field.byteSize();
            alignment = Math.max(alignment, field.byteAlignment());
        }
        long pad = (alignment - size % alignment) % alignment;
        if (pad != 0) parts.add(MemoryLayout.paddingLayout(pad));
        return MemoryLayout.structLayout(parts.toArray(MemoryLayout[]::new));
    }

    private static final class Library {
        static final Linker LINKER = Linker.nativeLinker();
        static final SymbolLookup SYMBOLS = load();
        static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    }

    private static SymbolLookup load() {
        String filename = System.mapLibraryName("ricemath_sky_capi");
        var failures = new java.util.ArrayList<Throwable>();
        String[] paths = {System.getProperty("ricemath.sky.lib"), System.getenv("RICEMATH_SKY_LIB")};
        for (String path : paths) {
            if (path == null || path.isBlank()) continue;
            try { return SymbolLookup.libraryLookup(Path.of(path).toAbsolutePath(), Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        }
        String platform = platform();
        try (var input = Native.class.getResourceAsStream("/native/" + platform + "/" + filename)) {
            if (input != null) {
                Path folder = Files.getFileStore(Path.of(System.getProperty("java.io.tmpdir")))
                    .supportsFileAttributeView("posix")
                    ? Files.createTempDirectory("ricemath-sky-", java.nio.file.attribute.PosixFilePermissions
                        .asFileAttribute(java.nio.file.attribute.PosixFilePermissions.fromString("rwx------")))
                    : Files.createTempDirectory("ricemath-sky-");
                Path extracted = folder.resolve(filename);
                Arena arena = Arena.ofShared();
                try {
                    Files.copy(input, extracted);
                    SymbolLookup symbols = SymbolLookup.libraryLookup(extracted, arena);
                    Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                        arena.close();
                        removeExtracted(extracted, folder);
                    }, "ricemath-sky-cleanup"));
                    return symbols;
                } catch (IOException | RuntimeException | UnsatisfiedLinkError e) {
                    arena.close();
                    removeExtracted(extracted, folder);
                    throw e;
                }
            }
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        try {
            System.loadLibrary("ricemath_sky_capi");
            return SymbolLookup.loaderLookup();
        } catch (UnsatisfiedLinkError e) { failures.add(e); }
        var error = new UnsatisfiedLinkError("Cannot load " + filename + " for " + platform
            + "; set -Dricemath.sky.lib=/path/" + filename
            + " or RICEMATH_SKY_LIB, or put it on java.library.path");
        failures.forEach(error::addSuppressed);
        throw error;
    }

    private static String platform() {
        String os = System.getProperty("os.name").toLowerCase(Locale.ROOT);
        os = os.startsWith("windows") ? "windows" : os.startsWith("mac") ? "macos" : os;
        String arch = System.getProperty("os.arch").toLowerCase(Locale.ROOT);
        arch = switch (arch) { case "amd64" -> "x86_64"; case "arm64" -> "aarch64"; default -> arch; };
        return os + "-" + arch;
    }

    private static void removeExtracted(Path library, Path folder) {
        try { Files.deleteIfExists(library); Files.deleteIfExists(folder); }
        catch (IOException e) {
            // A host may still hold the library open; retry during the VM's final exit cleanup.
            folder.toFile().deleteOnExit();
            library.toFile().deleteOnExit();
        }
    }

    static Object invoke(String name, MemoryLayout result, MemoryLayout[] parameters, Object... args) {
        var handle = Library.HANDLES.computeIfAbsent(name, key -> {
            var symbol = Library.SYMBOLS.find("rm_sky_" + key)
                .orElseThrow(() -> new UnsatisfiedLinkError("Missing C function rm_sky_" + key));
            return Library.LINKER.downcallHandle(symbol, FunctionDescriptor.of(result, parameters));
        });
        try { return handle.invokeWithArguments(args); }
        catch (RuntimeException | Error e) { throw e; }
        catch (Throwable e) { throw new AssertionError("C invocation failed", e); }
    }

    static String text(MemorySegment segment, long offset, int limit) {
        int n = 0;
        while (n < limit && segment.get(B, offset + n) != 0) n++;
        return new String(segment.asSlice(offset, n).toArray(B), java.nio.charset.StandardCharsets.UTF_8);
    }

    static void finish(int code, MemorySegment detail) {
        if (code != 0) throw new SkyException(code, detail);
    }

    @SuppressWarnings("unchecked") // Preserve the original callback throwable after the C frame has returned.
    private static <T extends Throwable> void throwAgain(Throwable failure) throws T {
        throw (T) failure;
    }

    static final class Callback {
        private final DoubleFunction<?> function;
        private final BiConsumer<Object, MemorySegment> writer;
        private final long size;
        private Throwable failure;
        Callback(DoubleFunction<?> function, BiConsumer<Object, MemorySegment> writer, long size) {
            this.function = Objects.requireNonNull(function);
            this.writer = writer;
            this.size = size;
        }
        private int call(MemorySegment context, double jd, MemorySegment out) {
            if (failure != null) return 1;
            try { writer.accept(Objects.requireNonNull(function.apply(jd)), out.reinterpret(size)); return 0; }
            catch (Throwable e) { failure = e; return 1; }
        }
        MemorySegment stub(Arena arena) {
            try {
                var handle = MethodHandles.lookup().findVirtual(Callback.class, "call",
                    MethodType.methodType(int.class, MemorySegment.class, double.class, MemorySegment.class));
                return Library.LINKER.upcallStub(handle.bindTo(this),
                    FunctionDescriptor.of(I, ValueLayout.ADDRESS, D, ValueLayout.ADDRESS), arena);
            } catch (NoSuchMethodException | IllegalAccessException e) { throw new AssertionError(e); }
        }
        void rethrow() {
            if (failure != null) Native.<RuntimeException>throwAgain(failure);
        }
    }
}
