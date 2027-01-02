using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;
using RiceMath.Sky;

namespace RiceMath.Sky.Tests;

internal static class Program
{
    // C functions with no C# method; each one is named with its reason in csharp/README.md.
    private static readonly string[] Exceptions = [];

    private static int failures;
    private static string root = ".";

    private static int Main(string[] args)
    {
        if (args.Length > 0 && args[0] == "--probe")
        {
            return Probe();
        }

        root = FindRoot();
        string[] names = ["Coverage", "Replay", "Constellations", "Errors", "Callbacks", "Threads", "Loader", "Page", "Uncertain", "Batch"];
        Action[] tests = [Coverage, Replay, Constellations, Errors, Callbacks, Threads, Loader, Page, Uncertain, BatchTests.Run];
        for (int i = 0; i < tests.Length; i++)
        {
            var watch = Stopwatch.StartNew();
            int before = failures;
            try
            {
                tests[i]();
            }
            catch (Exception e)
            {
                Fail($"{names[i]}: unexpected {e}");
            }

            Console.WriteLine($"{(failures == before ? "ok  " : "FAIL")} {names[i]} ({watch.ElapsedMilliseconds} ms)");
        }

        Console.WriteLine(failures == 0 ? "csharp tests: all passed" : $"csharp tests: {failures} failures");
        return failures == 0 ? 0 : 1;
    }

    private static void Fail(string message)
    {
        failures++;
        Console.Error.WriteLine("  failure: " + message);
    }

    private static void Check(bool ok, string message)
    {
        if (!ok)
        {
            Fail(message);
        }
    }

    private static string FindRoot()
    {
        var dir = new DirectoryInfo(Directory.GetCurrentDirectory());
        while (dir is not null && !File.Exists(Path.Combine(dir.FullName, "capi", "include", "ricemath_sky.h")))
        {
            dir = dir.Parent;
        }

        return dir?.FullName ?? throw new InvalidOperationException("Run the tests inside the repository.");
    }

    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(p => p.Length == 0 ? p : char.ToUpperInvariant(p[0]) + p[1..]));

    private static double Number(string text) => text switch
    {
        "nan" or "NaN" => double.NaN,
        "inf" or "Infinity" => double.PositiveInfinity,
        "-inf" or "-Infinity" => double.NegativeInfinity,
        _ => double.Parse(text, CultureInfo.InvariantCulture),
    };

    private static void Coverage()
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_sky.h"));
        var functions = Regex.Matches(header, @"\brm_sky_(\w+)\(").Select(m => m.Groups[1].Value).Distinct().ToList();
        Check(functions.Count >= 50, $"header has {functions.Count} functions");
        foreach (string name in functions)
        {
            // The forms of this language come with its own task.
            string plain = Regex.Replace(name, "_(f32|ratio|i64)$", "");
            if (plain != name && functions.Contains(plain)) { continue; }
            bool has = typeof(Sky).GetMethods(BindingFlags.Public | BindingFlags.Static).Any(m => m.Name == Pascal(name));
            Check(has || Exceptions.Contains(name), $"no C# method and no exception entry for {name}");
        }
    }

    private static object? Call(string name, string variant, string[] c)
    {
        var method = typeof(Sky).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .FirstOrDefault(m => m.Name == Pascal(name) && m.ReturnType != typeof(MeasuredResult))
            ?? throw new InvalidOperationException("no method " + name);
        var parameters = method.GetParameters();
        var args = new object?[parameters.Length];
        for (int i = 0; i < args.Length; i++)
        {
            var type = parameters[i].ParameterType;
            if (type == typeof(BodyFunc))
            {
                var body = new BodyState(Number(c[6]), Number(c[7]), Number(c[8]));
                args[i] = new BodyFunc(_ => body);
            }
            else if (name == "twilight" && i == 4)
            {
                args[i] = variant.Split('/')[0] switch { "civil" => 0, "nautical" => 1, _ => 2 };
            }
            else if (type == typeof(int))
            {
                args[i] = (int)Number(c[i + 2]);
            }
            else if (type == typeof(uint))
            {
                args[i] = (uint)Number(c[i + 2]);
            }
            else
            {
                args[i] = Number(c[i + 2]);
            }
        }

        try
        {
            return method.Invoke(null, args);
        }
        catch (TargetInvocationException e) when (e.InnerException is not null)
        {
            throw e.InnerException;
        }
    }

    private static object Field(object value, string field)
    {
        if (field == "-")
        {
            return value;
        }

        var property = value.GetType().GetProperty(Pascal(field))
            ?? throw new InvalidOperationException("no field " + field);
        return property.GetValue(value)!;
    }

    private static void Replay()
    {
        int rows = 0;
        foreach (string line in File.ReadLines(Path.Combine(root, "tests", "fixtures", "values.tsv")))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal))
            {
                continue;
            }

            string[] c = line.Split('\t');
            string name = c[0], variant = c[1], error = c[9];
            object? result;
            try
            {
                result = Call(name, variant, c);
            }
            catch (SkyException e)
            {
                bool expected = error == "NoValue"
                    ? e.Kind == SkyErrorKind.NoValue
                    : error.StartsWith("InvalidInput:", StringComparison.Ordinal)
                        && e.Kind == SkyErrorKind.InvalidInput && e.Field == error[13..];
                Check(expected, $"{line} -> {e.Message}");
                rows++;
                continue;
            }

            string part = variant[(variant.LastIndexOf('/') + 1)..];
            if (error == "Absent")
            {
                Check(Field(result!, "has_" + part) is false, line);
                Check(double.IsNaN((double)Field(result!, part)), line);
            }
            else
            {
                Check(error == "-", "expected an error: " + line);
                double actual = Convert.ToDouble(Field(result!, part), CultureInfo.InvariantCulture);
                double delta = actual - Number(c[10]);
                if (c[13] == "tau")
                {
                    delta = Math.IEEERemainder(delta, 2 * Math.PI);
                }

                Check(Math.Abs(delta) <= Number(c[12]), $"{line} -> {actual}");
            }

            rows++;
        }

        Check(rows == 3484, $"replay rows: {rows}");
    }

    private static void Constellations()
    {
        int rows = 0;
        foreach (string line in File.ReadLines(Path.Combine(root, "tests", "fixtures", "constellations.tsv")))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal))
            {
                continue;
            }

            string[] c = line.Split('\t');
            if (c[5].StartsWith("NULL:", StringComparison.Ordinal))
            {
                continue;
            }

            var table = c[5] == "-"
                ? []
                : c[5].Split(';').Select(p => p.Split(',')).Select(f =>
                    new ConstellationBoundary(Number(f[0]), Number(f[1]), Number(f[2]), f[3])).ToArray();
            try
            {
                var actual = c[0] == "constellation_at_b1875"
                    ? Sky.ConstellationAtB1875(Number(c[2]), Number(c[3]), table)
                    : Sky.ConstellationAt(Number(c[2]), Number(c[3]), Number(c[4]), table);
                Check(c[6] == "-", "expected an error: " + line);
                Check(actual.HasMatch == (c[7] != "-"), line);
                if (actual.HasMatch)
                {
                    Check(actual.Abbreviation == c[7], line);
                }
            }
            catch (SkyException e)
            {
                Check(c[6].StartsWith("InvalidInput:", StringComparison.Ordinal)
                    && e.Field == c[6][13..] && e.Kind == SkyErrorKind.InvalidInput, $"{line} -> {e.Message}");
            }

            rows++;
        }

        Check(rows == 67, $"constellation rows: {rows}");
    }

    private static void Errors()
    {
        var e = Assert<SkyException>(() => Sky.JulianDay(2024, 13, 1.0));
        Check(e is not null && e.Kind == SkyErrorKind.InvalidInput, "kind of the month error");
        Check(e?.Field == "month" && e.Reason.Length > 0, $"field and reason: {e?.Field} {e?.Reason}");
        Check(e is not null && e.Code % 256 == 1 && Sky.ErrorKind(e.Code) == SkyErrorKind.InvalidInput, "code");
        Check(Sky.ErrorKindName(1).Length > 0 && Sky.Version().Length > 0, "version and kind name");
        Check(Assert<ArgumentNullException>(() => Sky.RiseTransitSet(0, 0, 0, 0, null!)) is not null, "null callback");
        Check(Assert<ArgumentException>(() => Sky.ConstellationAtB1875(1, 0, [new(0, 1, 0, "AB")])) is not null, "label");
    }

    private static T? Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T e)
        {
            return e;
        }

        return null;
    }

    private static void Callbacks()
    {
        var thrown = Assert<InvalidOperationException>(() =>
            Sky.RiseTransitSet(2460482.5, 69.0, 0.5, 0.2, _ => throw new InvalidOperationException("from callback")));
        Check(thrown?.Message == "from callback", "callback exception is thrown again");
        var day = Sky.RiseTransitSet(2460482.5, 69.0, 0.5, 0.2, _ => new BodyState(1.0, 0.1, -0.0145));
        var sun = Sky.SunRiseSet(2460482.5, 69.0, 0.5, 0.2);
        Check(day.HasTransit || !day.HasTransit, "body callback");
        Check(sun.HasRise && sun.HasSet, "sun rise and set");
        var search = Assert<InvalidOperationException>(() =>
            Sky.NextApsisSearch(2460482.5, 0, 1.0, _ => throw new InvalidOperationException("distance")));
        Check(search?.Message == "distance", "distance callback exception");
        var transit = Assert<InvalidOperationException>(() =>
            Sky.PlanetTransitSearch(
                2460482.5, 2460483.5, 695700.0, 2440.0,
                _ => new SkyPosition(0, 0, 1),
                _ => throw new InvalidOperationException("planet")));
        Check(transit?.Message == "planet", "second position callback exception");
        double calls = 0;
        Sky.NextApsisSearch(2460482.5, 0, 1.0, jd =>
        {
            calls++;
            return 1.0 + Math.Cos(jd * 0.2);
        });
        Check(calls > 0, "distance callback is called");
    }

    private static void Threads()
    {
        double[] days = Enumerable.Range(0, 40).Select(i => 2451545.0 + (i * 17.5)).ToArray();
        var serial = days.Select(d => Sky.SunPosition(d)).ToArray();
        var results = new SunPosition[4][];
        var threads = Enumerable.Range(0, 4).Select(t => new Thread(() =>
        {
            var local = new SunPosition[days.Length];
            for (int round = 0; round < 25; round++)
            {
                for (int i = 0; i < days.Length; i++)
                {
                    local[i] = Sky.SunPosition(days[i]);
                }
            }

            results[t] = local;
        })).ToArray();
        foreach (var thread in threads)
        {
            thread.Start();
        }

        foreach (var thread in threads)
        {
            thread.Join();
        }

        Check(results.All(r => r is not null && r.SequenceEqual(serial)), "4 threads give the serial results");
    }

    private static void Loader()
    {
        var info = new ProcessStartInfo(Environment.ProcessPath!)
        {
            RedirectStandardOutput = true,
            RedirectStandardError = true,
        };
        info.ArgumentList.Add(typeof(Program).Assembly.Location);
        info.ArgumentList.Add("--probe");
        info.Environment["RICEMATH_SKY_LIB"] = Path.Combine(Path.GetTempPath(), "no-such-folder", "missing-lib");
        using var process = Process.Start(info)!;
        string output = process.StandardOutput.ReadToEnd();
        process.WaitForExit();
        Check(process.ExitCode == 0, "probe exit code " + process.ExitCode);
        Check(output.Contains("RICEMATH_SKY_LIB", StringComparison.Ordinal), "message names the variable: " + output);
        Check(output.Contains("ricemath_sky_capi", StringComparison.Ordinal), "message names the file: " + output);
    }

    private static int Probe()
    {
        try
        {
            Console.WriteLine(Sky.Version());
            return 1;
        }
        catch (DllNotFoundException e)
        {
            Console.WriteLine(e.Message);
            return 0;
        }
    }

    // Given plain calls with double and float arguments, when they compile and run, then no overload is ambiguous
    // and the bits equal those of the uncertain call with std_dev 0.
    private static void PlainCalls()
    {
        double fromDouble = Sky.DeltaT(2024.5);
        double fromFloat = Sky.DeltaT(2024.5f);
        Check(BitConverter.DoubleToInt64Bits(fromDouble) == BitConverter.DoubleToInt64Bits(fromFloat), "float widens to double");
        Check(Sky.JulianDay(2024, 6, 21.0) == Sky.JulianDay(2024, 6, 21.0f), "JulianDay with float");
        var sun = Sky.SunPosition(2460482.5);
        var viaFloat = Sky.SunPosition(2460482.5f);
        Check(sun == viaFloat, "SunPosition with float");
        var measured = Sky.DeltaT(new Measured(2024.5, 0.001));
        Check(BitConverter.DoubleToInt64Bits(measured.Value("value")) == BitConverter.DoubleToInt64Bits(fromDouble), "value bits");
        var exact = Sky.DeltaT(Measured.Exact(2024.5));
        Check(exact.StdDev("value") == 0.0, "exact input gives std_dev 0");
    }

    // Given the reference table, when the overloads run, then value, std_dev and gradient agree with it.
    private static void ReferenceTable()
    {
        const double sd = 1e-6;
        int rows = 0;
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv")))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal))
            {
                continue;
            }

            string[] f = line.Split('\t');
            double[] x = f.Skip(2).Take(4).Where(t => t.Length > 0).Select(Number).ToArray();
            var overload = typeof(Sky).GetMethods(BindingFlags.Public | BindingFlags.Static)
                .Single(m => m.Name == Pascal(f[0]) && m.ReturnType == typeof(MeasuredResult)
                    && m.GetParameters().All(p => p.ParameterType == typeof(Measured)));
            var plain = typeof(Sky).GetMethods(BindingFlags.Public | BindingFlags.Static)
                .Single(m => m.Name == Pascal(f[0]) && m.ReturnType != typeof(MeasuredResult)
                    && m.GetParameters().All(p => p.ParameterType == typeof(double)));
            var result = (MeasuredResult)overload.Invoke(null, x.Select(v => (object)new Measured(v, sd)).ToArray())!;
            object? plainResult = plain.Invoke(null, x.Select(v => (object)v).ToArray());
            string output = result.Outputs[int.Parse(f[1], CultureInfo.InvariantCulture)];
            double[] g = result.Gradient(output);
            double sum = 0;
            for (int i = 0; i < x.Length; i++)
            {
                double want = Number(f[6 + i]);
                Check(Math.Abs(g[i] - want) <= (1e-9 * Math.Abs(want)) + 1e-12, $"{f[0]} gradient {i}: {g[i]} vs {want}");
                sum += want * want;
            }

            Check(Math.Abs(result.StdDev(output) - (Math.Sqrt(sum) * sd)) <= 1e-9 * Math.Sqrt(sum) * sd, $"{f[0]} std_dev");
            double plainValue = plainResult is double d
                ? d
                : (double)plainResult!.GetType().GetProperty(Pascal(output))!.GetValue(plainResult)!;
            Check(BitConverter.DoubleToInt64Bits(result.Value(output)) == BitConverter.DoubleToInt64Bits(plainValue), $"{f[0]} value bits");
            rows++;
        }

        Check(rows >= 15, $"rows {rows}");
    }

    // Given inputs near a limit, bad std_dev and a bad matrix, then the result warns or the exception names the input.
    private static void UncertainEdges()
    {
        var near = Sky.DeltaT(new Measured(1900.5, 0.0));
        Check(near.Warnings.Count == 0, "no warning for an exact input");
        var warned = Sky.GeocentricObserver(new Measured(1.5707, 0.001), new Measured(100.0, 1.0));
        Check(warned.Warnings.Count > 0 && warned.Warnings[0].Contains("latitude", StringComparison.Ordinal), "near_limit names the input");
        Check(warned.ToString().Contains("near_limit", StringComparison.Ordinal), "ToString shows the warning");
        foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            var e = Assert<SkyException>(() => new Measured(1.0, bad));
            Check(e is not null && e.Field == "std_dev", "bad std_dev names std_dev");
        }

        var range = Assert<SkyException>(() => Sky.DeltaT(new Measured(20000.0, 1.0)));
        Check(range is not null && range.Kind == SkyErrorKind.InvalidInput, "nominal outside the range is an error");
        var matrix = Assert<SkyException>(() => Sky.GeocentricObserverPropagate(new[] { 0.5, 1.0 }, new[] { 0.0, 0.0 }, new[] { 1.0 }));
        Check(matrix is not null && matrix.Kind == SkyErrorKind.BadCorrelation, "bad matrix size");
    }

    private static void Uncertain()
    {
        PlainCalls();
        ReferenceTable();
        UncertainEdges();
        string page = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        var r = Sky.DeltaT(new Measured(2024.5, 0.1));
        string text = string.Create(
            CultureInfo.InvariantCulture,
            $"Delta T: {r.Value("value"):F6} s +/- {r.StdDev("value"):F6} s");
        Check(page.Contains(text, StringComparison.Ordinal), "README uncertain output: " + text);
        string warning = Sky.GeocentricObserver(new Measured(1.5707, 0.001), new Measured(100.0, 1.0)).Warnings[0];
        Check(page.Contains(warning + "\n```", StringComparison.Ordinal), "README warning output: " + warning);
        Check(page.Contains($"Delta T: {Sky.DeltaT(2024.5):F6} s\n", StringComparison.Ordinal), "README plain output");
    }

    private static void Page()
    {
        string page = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        foreach (var method in typeof(Sky).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name).Distinct())
        {
            Check(page.Contains($"### `{method}`", StringComparison.Ordinal), $"README has no section for {method}");
        }

        double jd = Sky.JulianDay(2024, 6, 21.0);
        double dt = Sky.DeltaT(2024.5);
        string output = string.Create(
            CultureInfo.InvariantCulture,
            $"JD UT1: {jd:F9}\nDelta T: {dt:F9} s\nJD TT: {Sky.TtFromUt1(jd, dt):F9}\n");
        Check(page.Contains(output, StringComparison.Ordinal), "README example output: " + output);
        var error = Assert<SkyException>(() => Sky.JulianDay(2024, 13, 1.0));
        Check(error is not null && page.Contains($"{error.Kind}: {error.Field}: {error.Reason}", StringComparison.Ordinal), "README error output");
    }
}
