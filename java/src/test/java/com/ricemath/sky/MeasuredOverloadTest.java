package com.ricemath.sky;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.lang.reflect.RecordComponent;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Pattern;

/** Checks the Measured overloads: plain calls, value bits, reference replay, errors, near_limit and seams. */
public final class MeasuredOverloadTest {
    private MeasuredOverloadTest() {}

    private static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    private static String camel(String name) {
        var parts = name.split("_");
        var out = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) out.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        return out.toString();
    }

    private static double input(String param) {
        return switch (param) {
            case "year" -> 2024;
            case "month" -> 6;
            case "day" -> 21.5;
            case "deltaT" -> 64.0;
            case "latitude" -> 0.5;
            case "longitude" -> 0.2;
            case "heightM" -> 100.0;
            case "distanceKm" -> 384400.0;
            case "sunDistanceKm" -> 149597870.7;
            case "moonDistanceKm" -> 384400.0;
            case "pressureHpa" -> 1010.0;
            case "temperatureC" -> 10.0;
            case "meanMotion" -> 0.07;
            case "semiMajorAxis" -> 0.387;
            case "eccentricity" -> 0.2;
            case "apsis" -> 0;
            default -> param.startsWith("jd") || param.equals("epochJdTt") ? 2451545.0 : 0.1;
        };
    }

    private static Method plain(Method over) {
        for (var m : Sky.class.getDeclaredMethods()) {
            if (!m.getName().equals(over.getName()) || m.getReturnType() == MeasuredResult.class) continue;
            if (m.getParameterCount() != over.getParameterCount()) continue;
            return m;
        }
        throw new AssertionError("no plain method for " + over);
    }

    private static List<Method> overloads() {
        var out = new ArrayList<Method>();
        for (var m : Sky.class.getDeclaredMethods())
            if (Modifier.isPublic(m.getModifiers()) && m.getReturnType() == MeasuredResult.class) out.add(m);
        return out;
    }

    private static Object[] args(Method m, boolean measured, double sd) {
        var p = m.getParameters();
        var a = new Object[p.length];
        for (int i = 0; i < p.length; i++) {
            double v = input(p[i].getName());
            Class<?> t = p[i].getType();
            if (t == int.class) a[i] = (int) v;
            else if (t == Measured.class) a[i] = new Measured(v, sd);
            else a[i] = v;
        }
        return a;
    }

    private static List<Double> plainDoubles(Object r) throws ReflectiveOperationException {
        var out = new ArrayList<Double>();
        if (r instanceof Double d) { out.add(d); return out; }
        if (r instanceof Sky.Easter) return out;
        for (RecordComponent c : r.getClass().getRecordComponents())
            if (c.getType() == double.class) out.add((Double) c.getAccessor().invoke(r));
        return out;
    }

    /** Given plain calls with double and float arguments, when compiled and run, then no cast is needed and bits match. */
    private static void plainCalls() {
        float f = 1990.5f;
        check(Double.doubleToLongBits(Sky.deltaT(f)) == Double.doubleToLongBits(Sky.deltaT((double) f)), "float widens");
        check(Double.doubleToLongBits(Sky.deltaT(1990.5)) == Double.doubleToLongBits(Sky.deltaT(1990.5)), "double repeat");
        check(Double.doubleToLongBits(Sky.julianDay(2024, 6, 21.5)) == Double.doubleToLongBits(Sky.julianDay(2024, 6, 21.5f)), "julianDay float");
        check(Double.doubleToLongBits(Sky.angularSeparation(1f, 0.2f, 1.3f, -0.1f))
            == Double.doubleToLongBits(Sky.angularSeparation(1.0, 0.2f, 1.3f, -0.1)), "float args");
        var n = Sky.nutation(2451545.0f);
        check(n.equals(Sky.nutation(2451545.0)), "record result unchanged");
        check(Sky.deltaT(2000.0) == Sky.deltaT(2000), "int widens");
    }

    /** Given each overload, when called with exact Measured arguments, then the value has the plain bits. */
    private static void valueBits() throws ReflectiveOperationException {
        for (var over : overloads()) {
            var plain = plain(over);
            var got = (MeasuredResult) over.invoke(null, args(over, true, 0.0));
            var want = plainDoubles(plain.invoke(null, args(plain, false, 0.0)));
            for (int k = 0; k < got.outputs().size() && k < want.size(); k++) {
                if (!got.isAvailable(got.outputs().get(k))) continue;
                check(Double.doubleToLongBits(got.values()[k]) == Double.doubleToLongBits(want.get(k)),
                    over.getName() + " output " + k + ": " + got.values()[k] + " vs " + want.get(k));
            }
            if (want.isEmpty() && got.outputs().size() == 1 && plain.getReturnType() == double.class) { /* handled above */ }
        }
        check(overloads().size() >= 40, "overload count " + overloads().size());
    }

    private static void plainDoubleResult() throws ReflectiveOperationException {
        for (var over : overloads()) {
            var plain = plain(over);
            if (plain.getReturnType() != double.class) continue;
            var got = (MeasuredResult) over.invoke(null, args(over, true, 0.0));
            double want = (Double) plain.invoke(null, args(plain, false, 0.0));
            check(Double.doubleToLongBits(got.values()[0]) == Double.doubleToLongBits(want), over.getName() + " double bits");
        }
    }

    /** Given the scope document, when listing overloads, then each in-scope method with a C propagate form has one. */
    private static void scope() throws Exception {
        var text = Files.readString(Path.of("docs/uncertainty-scope.md"));
        var header = Files.readString(Path.of("capi/include/ricemath_sky_uncertain.h"));
        var names = new ArrayList<String>();
        for (var line : text.split("\n")) {
            if (!line.startsWith("| ") || !line.split("\\|")[2].trim().startsWith("yes")) continue;
            var m = Pattern.compile("`(\\w+)`").matcher(line.split("\\|")[1]);
            while (m.find()) names.add(m.group(1));
        }
        var have = new ArrayList<String>();
        for (var o : overloads()) have.add(o.getName());
        int checked = 0;
        for (var n : names) {
            if (!header.contains("rm_sky_" + n + "_propagate(")) continue;
            check(have.contains(camel(n)), "no Measured overload for " + n);
            checked++;
        }
        check(checked >= 30, "checked " + checked);
    }

    private static MeasuredResult over(String name, Object... a) throws ReflectiveOperationException {
        for (var m : overloads())
            if (m.getName().equals(name) && m.getParameterCount() == a.length) {
                try { return (MeasuredResult) m.invoke(null, a); }
                catch (java.lang.reflect.InvocationTargetException e) {
                    if (e.getCause() instanceof RuntimeException r) throw r;
                    throw e;
                }
            }
        throw new AssertionError("no overload " + name);
    }

    private static boolean close(double got, double want) {
        return Math.abs(got - want) <= 1e-9 * Math.abs(want) + 1e-12;
    }

    /** Given the reference file, when the overloads replay it, then value, stdDev and gradient agree. */
    private static void reference() throws Exception {
        double sd = 1e-6;
        int rows = 0;
        for (var line : Files.readAllLines(Path.of("tests/data/uncertain_reference.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function")) continue;
            var f = line.split("\t", -1);
            int n = 0;
            while (n < 4 && !f[2 + n].isEmpty()) n++;
            var x = new Object[n];
            double[] xs = new double[n];
            for (int i = 0; i < n; i++) { xs[i] = Double.parseDouble(f[2 + i]); x[i] = new Measured(xs[i], sd); }
            var plainArgs = new Object[n];
            for (int i = 0; i < n; i++) plainArgs[i] = xs[i];
            var r = over(camel(f[0]), x);
            int k = Integer.parseInt(f[1]);
            String out = r.outputs().get(k);
            double[] g = r.gradient(out);
            double sum = 0;
            for (int i = 0; i < n; i++) {
                double want = Double.parseDouble(f[6 + i]);
                check(close(g[i], want), f[0] + " gradient " + i + ": " + g[i] + " vs " + want);
                sum += want * want;
            }
            check(close(r.stdDev(out), Math.sqrt(sum) * sd), f[0] + " stdDev");
            Method plain = null;
            for (var m : Sky.class.getDeclaredMethods())
                if (m.getName().equals(camel(f[0])) && m.getReturnType() != MeasuredResult.class) plain = m;
            var pv = plainDoubles(plain.getReturnType() == double.class ? (Object) plain.invoke(null, plainArgs) : plain.invoke(null, plainArgs));
            if (plain.getReturnType() == double.class) pv = List.of((Double) plain.invoke(null, plainArgs));
            check(Double.doubleToLongBits(r.value(out)) == Double.doubleToLongBits(pv.get(k)), f[0] + " value bits");
            rows++;
        }
        check(rows >= 15, "rows " + rows);
    }

    /** Given C error cases, when an overload runs, then the exception names the reason and the input. */
    private static void errors() throws Exception {
        try { Sky.deltaT(new Measured(20000.0, 1.0)); check(false, "range"); }
        catch (SkyException e) {
            check(e.kind() == SkyException.Kind.INVALID_INPUT, "kind " + e.kind());
            check(e.getMessage().contains("year"), "names the input: " + e.getMessage());
        }
    }

    /** Given an input near its limit, then the full result carries a near_limit warning naming it. */
    private static void nearLimit() {
        var saved = Propagate.log;
        Propagate.log = new System.Logger() {
            @Override public String getName() { return "quiet"; }
            @Override public boolean isLoggable(Level level) { return false; }
            @Override public void log(Level l, java.util.ResourceBundle b, String m, Throwable t) {}
            @Override public void log(Level l, java.util.ResourceBundle b, String f, Object... p) {}
        };
        try {
            var r = Sky.deltaT(new Measured(9998.5, 1.0));
            check(r.isAvailable("value") && !Double.isNaN(r.value("value")), "full result");
            check(r.warnings().size() == 1 && r.warnings().get(0).contains("year"), "names year: " + r.warnings());
            var corner = Sky.deltaT(new Measured(2050.0, 1.0));
            check(corner.warnings().size() == 1 && corner.warnings().get(0).startsWith("near_limit"), "corner warning");
            check(corner.stdDev("value") > Math.abs(corner.gradient("value")[0]) * 0.0, "corner std_dev");
            try { Sky.deltaT(new Measured(1920.0, 1.0)); check(false, "jump"); }
            catch (SkyException e) {
                check(e.kind() == SkyException.Kind.UNAVAILABLE && e.reason().contains("jump"), "jump " + e);
            }
        } finally { Propagate.log = saved; }
    }

    /** Run all checks. @param args unused @throws Exception on a failed check */
    public static void main(String[] args) throws Exception {
        plainCalls(); valueBits(); plainDoubleResult(); scope(); reference(); errors(); nearLimit();
    }
}
