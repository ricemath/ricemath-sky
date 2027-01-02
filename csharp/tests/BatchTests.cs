using System;
using RiceMath.Sky;

namespace RiceMath.Sky.Tests;

internal static class BatchTests
{
    internal static void Run()
    {
        Func<double[], double[], BatchResult>[] batches = [
            (a, _) => Sky.MeanObliquityBatch(a),
            (a, _) => Sky.GreenwichMeanSiderealTimeBatch(a),
            (a, _) => Sky.IlluminatedFractionBatch(a),
            (a, b) => Sky.TtFromUt1Batch(a, b),
            (a, b) => Sky.Ut1FromTtBatch(a, b),
        ];
        Func<double, double, double>[] scalars = [
            (a, _) => Sky.MeanObliquity(a),
            (a, _) => Sky.GreenwichMeanSiderealTime(a),
            (a, _) => Sky.IlluminatedFraction(a),
            (a, b) => Sky.TtFromUt1(a, b),
            (a, b) => Sky.Ut1FromTt(a, b),
        ];
        for (int k = 0; k < batches.Length; k++)
        {
            foreach (int n in new[] { 0, 1, 64, 65 })
            {
                var a = new double[n];
                var b = new double[n];
                for (int i = 0; i < n; i++)
                {
                    a[i] = (k == 2 ? 0.5 : 2451545) + i / 1024.0;
                    b[i] = 64;
                }

                foreach (bool invalid in new[] { false, true })
                {
                    if (invalid && n == 0) { continue; }
                    int bad = n / 2;
                    if (invalid) { a[bad] = double.NaN; }
                    var result = batches[k](a, b);
                    if (result.Values.Length != n) { throw new Exception("batch length"); }
                    if (invalid)
                    {
                        if (result.Error is null || result.Error.Index != (ulong)bad
                            || (result.Error.Set & 4) == 0
                            || result.Error.Kind != SkyErrorKind.InvalidInput)
                        { throw new Exception("batch first error"); }
                    }
                    else if (result.Error is not null) { throw result.Error; }

                    for (int i = 0; i < n; i++)
                    {
                        if (invalid && i == bad)
                        {
                            if (!double.IsNaN(result.Values[i])) { throw new Exception("batch NaN"); }
                            continue;
                        }

                        if (BitConverter.DoubleToInt64Bits(result.Values[i])
                            != BitConverter.DoubleToInt64Bits(scalars[k](a[i], b[i])))
                        { throw new Exception($"batch bits {k}:{i}"); }
                    }
                }
            }

            if (k >= 3)
            {
                var mismatch = batches[k](new double[1], []);
                if (mismatch.Error is null || (mismatch.Error.Set & 4) != 0)
                { throw new Exception("batch length error"); }
            }
        }
    }
}
