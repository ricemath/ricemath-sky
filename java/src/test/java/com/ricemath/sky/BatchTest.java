package com.ricemath.sky;

/** Bit comparisons and error checks for every native batch call. */
public final class BatchTest {
    private BatchTest() {}

    /** Run the batch checks. @param args unused @throws Exception on reflection failure */
    public static void main(String[] args) throws Exception {
        String[] names = {"meanObliquity", "greenwichMeanSiderealTime", "illuminatedFraction",
            "ttFromUt1", "ut1FromTt"};
        for (int k = 0; k < names.length; k++) {
            boolean binary = k >= 3;
            var scalar = binary ? Sky.class.getMethod(names[k], double.class, double.class)
                : Sky.class.getMethod(names[k], double.class);
            var batch = binary ? Sky.class.getMethod(names[k] + "Batch", double[].class, double[].class)
                : Sky.class.getMethod(names[k] + "Batch", double[].class);
            for (int n : new int[] {0, 1, 64, 65}) {
                double[] a = new double[n], b = new double[n];
                for (int i = 0; i < n; i++) { a[i] = (k == 2 ? 0.5 : 2451545) + i / 1024.0; b[i] = 64; }
                for (boolean invalid : new boolean[] {false, true}) {
                    if (invalid && n == 0) continue;
                    int bad = n / 2;
                    if (invalid) a[bad] = Double.NaN;
                    var result = (Sky.BatchResult) (binary ? batch.invoke(null, a, b)
                        : batch.invoke(null, (Object) a));
                    if (result.values().length != n) throw new AssertionError("length");
                    if (invalid) {
                        if (result.error() == null || result.error().index() != bad
                            || (result.error().set() & 4) == 0
                            || result.error().kind() != SkyException.Kind.INVALID_INPUT)
                            throw new AssertionError("first error");
                    } else if (result.error() != null) throw result.error();
                    for (int i = 0; i < n; i++) {
                        if (invalid && i == bad) {
                            if (!Double.isNaN(result.values()[i])) throw new AssertionError("NaN");
                            continue;
                        }
                        double want = (double) (binary ? scalar.invoke(null, a[i], b[i])
                            : scalar.invoke(null, a[i]));
                        if (Double.doubleToRawLongBits(want) != Double.doubleToRawLongBits(result.values()[i]))
                            throw new AssertionError(names[k] + " bits " + i);
                    }
                }
            }
            if (binary) {
                var mismatch = (Sky.BatchResult) batch.invoke(null, new double[1], new double[0]);
                if (mismatch.error() == null || (mismatch.error().set() & 4) != 0)
                    throw new AssertionError("length error");
            }
        }
        System.out.println("batch: five native calls pass bit and first-error checks");
    }
}
