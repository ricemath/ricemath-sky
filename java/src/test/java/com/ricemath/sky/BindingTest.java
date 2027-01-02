package com.ricemath.sky;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.regex.Pattern;

/** Plain Java checks for the public C binding. */
public final class BindingTest {
    private BindingTest() {}

    private static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    private static double number(String text) {
        return switch (text) {
            case "nan" -> Double.NaN;
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(text);
        };
    }

    private static String camel(String name) {
        var parts = name.split("_");
        var out = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++)
            out.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        return out.toString();
    }

    private static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_sky.h"));
        String page = Files.readString(Path.of("java/README.md"));
        var matcher = Pattern.compile("(?:int32_t |const char \\*)rm_sky_(\\w+)\\(").matcher(header);
        int count = 0;
        while (matcher.find()) {
            String name = matcher.group(1);
            // The forms of this language come with its own task.
            String base = name.replaceFirst("_(f32|ratio|i64)$", "");
            if (!base.equals(name) && header.contains("rm_sky_" + base + "(")) { continue; }
            boolean exists = List.of(Sky.class.getMethods()).stream()
                .anyMatch(m -> m.getName().equals(camel(name)));
            check(exists || page.contains("Not in this language: " + name + " — "), name);
            count++;
        }
        check(count > 50, "header coverage parser");
        System.out.println("coverage: " + count + " C functions");
    }

    private static Method method(String name) {
        return List.of(Sky.class.getMethods()).stream()
            .filter(m -> m.getName().equals(camel(name)) && m.getReturnType() != MeasuredResult.class).findFirst().orElseThrow();
    }

    private static Object call(String name, String variant, String[] columns) throws Throwable {
        Method method = method(name);
        var types = method.getParameterTypes();
        var args = new Object[types.length];
        for (int i = 0; i < args.length; i++) {
            if (types[i] == Sky.Body.class) {
                var body = new Sky.BodyState(number(columns[6]),
                    number(columns[7]), number(columns[8]));
                args[i] = (Sky.Body) jd -> body;
            } else if (name.equals("twilight") && i == 4) {
                args[i] = switch (variant.split("/")[0]) {
                    case "civil" -> 0; case "nautical" -> 1; default -> 2;
                };
            } else if (types[i] == int.class) {
                args[i] = (int) number(columns[i + 2]);
            } else {
                args[i] = number(columns[i + 2]);
            }
        }
        try { return method.invoke(null, args); }
        catch (InvocationTargetException e) { throw e.getCause(); }
    }

    private static double field(Object value, String field) throws Exception {
        if (value instanceof Number n) return n.doubleValue();
        return ((Number) value.getClass().getMethod(camel(field)).invoke(value)).doubleValue();
    }

    private static void replay() throws Throwable {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/fixtures/values.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function")) continue;
            var c = line.split("\t");
            String name = c[0], variant = c[1], error = c[9];
            Object result;
            try { result = call(name, variant, c); }
            catch (SkyException e) {
                check(error.equals("NoValue") ? e.kind() == SkyException.Kind.NO_VALUE
                    : error.startsWith("InvalidInput:")
                    && e.kind() == SkyException.Kind.INVALID_INPUT
                    && e.field().equals(error.substring(13)), line + " -> " + e);
                rows++;
                continue;
            }
            String part = variant.substring(variant.lastIndexOf('/') + 1);
            if (error.equals("Absent")) {
                check(field(result, "has_" + part) == 0, line);
                check(Double.isNaN(field(result, part)), line);
            } else {
                check(error.equals("-"), "expected error: " + line);
                double actual = field(result, part);
                double expected = number(c[10]);
                double delta = actual - expected;
                if (c[13].equals("tau")) delta = Math.IEEEremainder(delta, 2 * Math.PI);
                check(Math.abs(delta) <= number(c[12]), line + " -> " + actual);
            }
            rows++;
        }
        check(rows == 3484, "all replay rows");
        System.out.println("replay: " + rows + " rows");
    }

    private static void constellations() throws Exception {
        int rows = 0, guarded = 0;
        for (String line : Files.readAllLines(Path.of("tests/fixtures/constellations.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function")) continue;
            String[] c = line.split("\t");
            if (c[5].startsWith("NULL:")) {
                try {
                    Sky.constellationAtB1875(1, 0, (Sky.ConstellationBoundary[]) null);
                    throw new AssertionError("null array accepted");
                } catch (NullPointerException expected) { guarded++; }
                continue;
            }
            String[] parts = c[5].equals("-") ? new String[0] : c[5].split(";");
            var table = new Sky.ConstellationBoundary[parts.length];
            var flat = new double[parts.length * 4];
            for (int i = 0; i < parts.length; i++) {
                String[] f = parts[i].split(",");
                table[i] = new Sky.ConstellationBoundary(number(f[0]), number(f[1]), number(f[2]), f[3]);
                for (int j = 0; j < 3; j++) flat[4 * i + j] = number(f[j]);
                flat[4 * i + 3] = (f[3].charAt(0) << 16) | (f[3].charAt(1) << 8) | f[3].charAt(2);
            }
            boolean b1875 = c[0].equals("constellation_at_b1875");
            try {
                var actual = b1875 ? Sky.constellationAtB1875(number(c[2]), number(c[3]), table)
                    : Sky.constellationAt(number(c[2]), number(c[3]), number(c[4]), table);
                var packed = b1875 ? Sky.constellationAtB1875(number(c[2]), number(c[3]), flat)
                    : Sky.constellationAt(number(c[2]), number(c[3]), number(c[4]), flat);
                check(actual.equals(packed), "boundary overloads " + line);
                check(c[6].equals("-"), "expected error " + line);
                check(actual.hasMatch() == (c[7].equals("-") ? 0 : 1), line);
                if (actual.hasMatch() != 0) check(actual.abbreviation().equals(c[7]), line);
            } catch (SkyException e) {
                check(c[6].startsWith("InvalidInput:") && e.field().equals(c[6].substring(13))
                    && e.kind() == SkyException.Kind.INVALID_INPUT, line + " -> " + e);
            }
            rows++;
        }
        check(rows + guarded == 69 && guarded == 2, "all constellation rows accounted for");
        System.out.println("constellations: " + rows + " rows; " + guarded + " null pointers guarded by Java");
    }

    private static void errors() {
        try { Sky.julianDay(2024, 13, 1); throw new AssertionError("expected error"); }
        catch (SkyException e) {
            check(e.kind() == SkyException.Kind.INVALID_INPUT && e.code() == 513
                && e.field().equals("month") && !e.reason().isEmpty()
                && e.getMessage().contains("INVALID_INPUT"), e.toString());
        }
        check(Sky.julianDay(2000, 1, 1.5) == 2451545, "process survives error");
        check(Sky.errorKind(513) == SkyException.Kind.INVALID_INPUT, "errorKind");
        check(Sky.errorKindName(513).equals("invalid_input"), "errorKindName");
        check(!Sky.version().isBlank(), "version");
        System.out.println("errors: passed");
    }

    private static void callbacks() {
        var failure = new IllegalStateException("callback failure");
        try {
            Sky.riseTransitSet(2451545, 64, 0.5, 0, jd -> { throw failure; });
            throw new AssertionError("callback exception lost");
        } catch (IllegalStateException e) { check(e == failure, "same callback exception"); }
        try {
            Sky.nextApsisSearch(2451545, 0, 1, jd -> { throw failure; });
            throw new AssertionError("distance exception lost");
        } catch (IllegalStateException e) { check(e == failure, "same distance exception"); }
        Sky.Position sun = jd -> new Sky.SkyPosition(0, 0, 1);
        Sky.Position planet = jd -> new Sky.SkyPosition(0, 0, 0.7);
        try {
            Sky.planetTransitSearch(2451545, 2451546, 700000, 6000,
                jd -> { throw failure; }, planet);
            throw new AssertionError("sun exception lost");
        } catch (IllegalStateException e) { check(e == failure, "same sun exception"); }
        var fatal = new AssertionError("callback error");
        try {
            Sky.planetTransitSearch(2451545, 2451546, 700000, 6000,
                sun, jd -> { throw fatal; });
            throw new AssertionError("planet error lost");
        } catch (AssertionError e) { check(e == fatal, "same planet error"); }
        var apsis = Sky.nextApsisSearch(2451546, 0, 2,
            jd -> 1 - 0.1 * Math.cos(2 * Math.PI * (jd - 2451545) / 100));
        check(Math.abs(apsis.jdTt() - 2451645) < 1e-6 && Math.abs(apsis.distance() - 0.9) < 1e-14,
            "distance callback result");
        double mid = 2458800.3;
        var transit = Sky.planetTransitSearch(mid - 1, mid + 1, 700000, 6000, sun,
            jd -> new Sky.SkyPosition((-0.02 * (jd - mid) % (2 * Math.PI) + 2 * Math.PI) % (2 * Math.PI), 0, 0.7));
        check(transit.hasTransit() == 1 && transit.hasInterior() == 1
            && Math.abs(transit.greatest() - mid) < 1e-6, "position callback result");
        var nested = Sky.riseTransitSet(2451545, 64, 0.5, 0, jd -> {
            Sky.meanObliquity(jd);
            return new Sky.BodyState(1, 0, 0);
        });
        check(nested.hasTransit() == 1, "nested native call in callback");
        System.out.println("callbacks: passed");
    }

    private static void threads() throws Exception {
        var expected = Sky.moonPosition(2451545);
        try (var pool = Executors.newFixedThreadPool(4)) {
            List<Callable<Boolean>> jobs = new ArrayList<>();
            for (int t = 0; t < 4; t++) jobs.add(() -> {
                for (int i = 0; i < 100; i++) {
                    check(Sky.moonPosition(2451545).equals(expected), "thread result");
                    errorsSilently();
                }
                return true;
            });
            for (var future : pool.invokeAll(jobs)) check(future.get(), "thread completed");
        }
        System.out.println("threads: 4 passed");
    }

    private static void errorsSilently() {
        try { Sky.meanObliquity(Double.NaN); throw new AssertionError("expected error"); }
        catch (SkyException e) { check(e.field().equals("jd_tt"), "thread-local detail"); }
    }

    /** Run all binding checks. @param args unused */
    public static void main(String[] args) throws Throwable {
        coverage(); replay(); constellations(); errors(); callbacks(); threads(); BatchTest.main(args);
    }
}
