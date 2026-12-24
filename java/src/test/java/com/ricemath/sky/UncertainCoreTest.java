package com.ricemath.sky;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;

/** Plain Java checks for Measured, MeasuredResult, the new error kinds and the Propagate helper. */
public final class UncertainCoreTest {
    private UncertainCoreTest() {}

    private static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    private static void near(double a, double b, double tol, String message) {
        check(Math.abs(a - b) <= tol * Math.max(1.0, Math.abs(b)), message + ": " + a + " vs " + b);
    }

    private static MeasuredResult run(String f, List<String> in, List<String> out, double[] v, double[] u, double[] r) {
        return Propagate.run(f, new int[0], in, out, v, u, r);
    }

    private static final List<String> SEP_IN = List.of("ra1", "dec1", "ra2", "dec2");
    private static final List<String> SEP_OUT = List.of("separation");
    private static final List<String> YEAR = List.of("year");
    private static final List<String> DT = List.of("delta_t");

    private static void measured() {
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try { new Measured(1.0, bad); check(false, "no error for " + bad); }
            catch (SkyException e) {
                check(e.getMessage().contains("stdDev"), "message names stdDev: " + e.getMessage());
                check(e.kind() == SkyException.Kind.INVALID_INPUT, "kind");
            }
        }
        var m = Measured.exact(3.5);
        check(m.stdDev() == 0.0 && m.value() == 3.5, "exact");
        check(new Measured(1.0, 0.0).equals(Measured.exact(1.0)), "zero is exact");
    }

    private static void variance() {
        double[] v = {1.0, 0.2, 1.3, -0.1};
        double[] u = {0.01, 0.02, 0.03, 0.04};
        double[] r = {1, 0.3, 0, 0.1, 0.3, 1, 0.2, 0, 0, 0.2, 1, 0.5, 0.1, 0, 0.5, 1};
        double[] ident = new double[16];
        for (int i = 0; i < 4; i++) ident[i * 5] = 1.0;
        var withR = run("angular_separation", SEP_IN, SEP_OUT, v, u, r);
        var none = run("angular_separation", SEP_IN, SEP_OUT, v, u, null);
        var withI = run("angular_separation", SEP_IN, SEP_OUT, v, u, ident);
        check(none.stdDev("separation") == withI.stdDev("separation"), "identity when none is given");
        for (var pair : List.of(Map.entry(withR, r), Map.entry(none, ident))) {
            double[] g = pair.getKey().gradient("separation");
            double sum = 0;
            for (int i = 0; i < 4; i++) for (int j = 0; j < 4; j++) sum += g[i] * g[j] * u[i] * u[j] * pair.getValue()[i * 4 + j];
            near(pair.getKey().stdDev("separation"), Math.sqrt(sum), 1e-12, "variance sum");
        }
        check(withR.stdDev("separation") != none.stdDev("separation"), "correlation changes the result");
        check(withR.warnings().isEmpty(), "no warning inside the range");
        check(withR.toString().contains("warnings=[]"), "toString shows warnings");
        try { run("angular_separation", SEP_IN, SEP_OUT, v, u, new double[] {1, 2}); check(false, "short matrix"); }
        catch (SkyException e) { check(e.kind() == SkyException.Kind.BAD_CORRELATION, "bad matrix kind"); }
        double[] bad = ident.clone();
        bad[1] = 2.0; bad[4] = 2.0;
        try { run("angular_separation", SEP_IN, SEP_OUT, v, u, bad); check(false, "bad matrix"); }
        catch (SkyException e) { check(e.kind() == SkyException.Kind.BAD_CORRELATION, "C bad matrix kind " + e.kind()); }
    }

    private static void exact() {
        var r = run("angular_separation", SEP_IN, SEP_OUT, new double[] {1.0, 0.2, 1.3, -0.1}, new double[4], null);
        check(r.stdDev("separation") == 0.0, "all exact gives 0");
        check(r.value("separation") > 0.0, "value present");
        var one = run("angular_separation", SEP_IN, SEP_OUT, new double[] {1.0, 0.2, 1.3, -0.1},
            new double[] {0.0, 0.0, 0.01, 0.0}, null);
        near(one.stdDev("separation"), Math.abs(one.gradient("separation")[2]) * 0.01, 1e-12, "one input");
    }

    private static final class Capture implements System.Logger {
        static final List<String> lines = new ArrayList<>();
        @Override public String getName() { return "capture"; }
        @Override public boolean isLoggable(Level level) { return true; }
        @Override public void log(Level level, java.util.ResourceBundle b, String msg, Throwable t) { lines.add(level + " " + msg); }
        @Override public void log(Level level, java.util.ResourceBundle b, String f, Object... p) { lines.add(level + " " + f); }
    }

    private static void nearLimit() {
        var saved = Propagate.log;
        Propagate.log = new Capture();
        MeasuredResult r;
        try { r = run("delta_t", YEAR, DT, new double[] {9998.5}, new double[] {1.0}, null); }
        finally { Propagate.log = saved; }
        check(Capture.lines.size() == 1 && Capture.lines.get(0).startsWith("WARNING"), "one WARNING " + Capture.lines);
        check(r.isAvailable("delta_t") && !Double.isNaN(r.value("delta_t")), "full result");
        check(r.warnings().size() == 1 && r.warnings().get(0).contains("year"), "warning names the input");
        check(r.toString().contains("near_limit"), "toString shows the warning");
        var calm = run("delta_t", YEAR, DT, new double[] {1990.5}, new double[] {0.1}, null);
        check(calm.warnings().isEmpty(), "no warning away from limits");
        try { run("delta_t", YEAR, DT, new double[] {20000.0}, new double[] {1.0}, null); check(false, "range"); }
        catch (SkyException e) { check(e.kind() == SkyException.Kind.INVALID_INPUT, "range kind"); }
        try { Sky.deltaT(20000.0); check(false, "plain range"); }
        catch (SkyException e) { check(e.kind() == SkyException.Kind.INVALID_INPUT, "plain call has the same kind"); }
    }

    private static void seam() {
        double s = 1.0;
        double year = 2050.0;
        double step = Math.abs(Sky.deltaT(year) - Sky.deltaT(Math.nextDown(year)));
        // The side gradients come from finite differences of the plain call.
        double h = 1e-3;
        double gradBelow = (Sky.deltaT(year - h) - Sky.deltaT(year - 2 * h)) / h;
        double gradAbove = (Sky.deltaT(year + h) - Sky.deltaT(year)) / h;
        var r = run("delta_t", YEAR, DT, new double[] {year}, new double[] {s}, null);
        check(r.warnings().size() == 1 && r.warnings().get(0).contains("near_limit"), "corner warning");
        double uSide = Math.max(Math.abs(gradBelow), Math.abs(gradAbove)) * s;
        double g = r.gradient("delta_t")[0];
        near(r.stdDev("delta_t"), uSide + step, 1e-3, "std_dev = u + s");
        near(Math.abs(g), Math.max(Math.abs(gradBelow), Math.abs(gradAbove)) * (uSide + step) / uSide, 1e-3, "gradient scaled");
        near(r.stdDev("delta_t"), Math.abs(g) * s, 1e-9, "std_dev matches gradient");
    }

    private static void jump() {
        try { run("delta_t", YEAR, DT, new double[] {1920.0}, new double[] {1.0}, null); check(false, "jump"); }
        catch (SkyException e) {
            check(e.kind() == SkyException.Kind.UNAVAILABLE, "no output left: " + e.kind());
            check(e.reason().contains("jump"), "reason " + e.reason());
        }
        var r = new MeasuredResult(List.of("a", "b"), new double[] {Double.NaN, 2.0}, new double[] {Double.NaN, 0.5},
            new double[][] {{0.0}, {1.0}}, List.of(), Map.of("a", "jumps near year"));
        check(!r.isAvailable("a") && r.isAvailable("b"), "isAvailable");
        check(r.value("b") == 2.0 && r.stdDev("b") == 0.5 && r.gradient("b")[0] == 1.0, "other output normal");
        try { r.value("a"); check(false, "unavailable read"); }
        catch (SkyException e) {
            check(e.kind() == SkyException.Kind.UNAVAILABLE && e.reason().equals("jumps near year"), "reason kept");
        }
        check(r.toString().contains("unavailable (jumps near year)"), "toString");
    }

    /** Run all checks. @param args unused */
    public static void main(String[] args) {
        measured(); variance(); exact(); nearLimit(); seam(); jump();
    }
}
