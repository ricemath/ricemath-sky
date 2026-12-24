package com.ricemath.sky;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;

/** The shared lower-level helper for calls with uncertain inputs: it calls the C functions that end in _propagate. */
final class Propagate {
    /** The logger for near_limit warnings; a test may replace it. */
    static System.Logger log = System.getLogger("com.ricemath.sky");
    private static final int NOTE_NEAR_LIMIT = 1;
    private static final int NOTE_UNAVAILABLE = 2;

    private Propagate() {}

    /**
     * Call {@code rm_sky_<function>_propagate}.
     * Output variance is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j]; a standard deviation of 0
     * is an exact input. The C library applies the near_limit and seam rules.
     *
     * @param function C name without the rm_sky_ prefix and without _propagate
     * @param leading integer inputs that come first (year, month)
     * @param inputs names of the real inputs, in C order
     * @param outputs names of the outputs, in C order
     * @param values nominal values
     * @param stdDevs standard deviations (0 for exact)
     * @param corr row-major n by n correlation matrix, or null for the identity
     * @return the result, with warnings and unavailable outputs
     * @throws SkyException for an input outside its range, a bad matrix, or when no output is left
     */
    static MeasuredResult run(String function, int[] leading, List<String> inputs, List<String> outputs,
            double[] values, double[] stdDevs, double[] corr) {
        int n = inputs.size();
        int m = outputs.size();
        if (values.length != n || stdDevs.length != n)
            throw new SkyException(SkyException.Kind.INVALID_INPUT, "values", "expected " + n + " inputs");
        if (corr != null && corr.length != n * n)
            throw new SkyException(SkyException.Kind.BAD_CORRELATION, "corr", "expected " + n * n + " numbers");
        for (double u : stdDevs) new Measured(0.0, u);
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var value = arena.allocateFrom(Native.D, values);
            var std = arena.allocateFrom(Native.D, stdDevs);
            var matrix = corr == null ? MemorySegment.NULL : arena.allocateFrom(Native.D, corr);
            var outValue = arena.allocate(8L * m, 8);
            var outStd = arena.allocate(8L * m, 8);
            var outNote = arena.allocate(4L * m, 4);
            var outGrad = arena.allocate(8L * m * n, 8);
            var layout = new MemoryLayout[leading.length + 8];
            var args = new Object[leading.length + 8];
            for (int i = 0; i < leading.length; i++) { layout[i] = Native.I; args[i] = leading[i]; }
            int p = leading.length;
            layout[p] = layout[p + 1] = layout[p + 2] = layout[p + 3] = ValueLayout.ADDRESS;
            layout[p + 4] = layout[p + 5] = layout[p + 6] = layout[p + 7] = ValueLayout.ADDRESS;
            args[p] = value; args[p + 1] = std; args[p + 2] = matrix; args[p + 3] = outValue;
            args[p + 4] = outStd; args[p + 5] = outNote; args[p + 6] = outGrad; args[p + 7] = detail;
            int code = (int) Native.invoke(function + "_propagate", Native.I, layout, args);
            Native.finish(code, detail);
            var warnings = new ArrayList<String>();
            var unavailable = new LinkedHashMap<String, String>();
            double[] v = new double[m];
            double[] s = new double[m];
            double[][] g = new double[m][n];
            for (int k = 0; k < m; k++) {
                v[k] = outValue.getAtIndex(Native.D, k);
                s[k] = outStd.getAtIndex(Native.D, k);
                for (int i = 0; i < n; i++) g[k][i] = outGrad.getAtIndex(Native.D, (long) k * n + i);
                int note = outNote.getAtIndex(Native.I, k);
                int kind = note & 255;
                int at = (note >> 8) - 1;
                String input = at >= 0 && at < n ? inputs.get(at) : null;
                if (kind == NOTE_NEAR_LIMIT) {
                    String text = "near_limit: " + (input == null ? "a seam is close to the input" : input
                        + " is within 2 standard deviations of a limit");
                    if (!warnings.contains(text)) warnings.add(text);
                } else if (kind == NOTE_UNAVAILABLE) {
                    unavailable.put(outputs.get(k), "jump within 2 standard deviations"
                        + (input == null ? "" : " of " + input));
                }
            }
            if (!warnings.isEmpty())
                log.log(System.Logger.Level.WARNING, function + ": " + String.join("; ", warnings));
            return new MeasuredResult(outputs, v, s, g, warnings, unavailable);
        }
    }
}
