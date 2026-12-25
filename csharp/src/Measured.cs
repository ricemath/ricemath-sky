using System;
using System.Collections.Generic;
using System.Globalization;
using System.Text;

namespace RiceMath.Sky;

/// <summary>A number with a standard deviation. A standard deviation of 0 is an exact input.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation, in the unit of the value (for a temperature, a difference).</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Gets the standard deviation; it is finite and not negative.</summary>
    public double StdDev { get; init; } = Check(StdDev);

    /// <summary>Gives an exact input: a value with the standard deviation 0.</summary>
    /// <param name="x">The value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double x) => new(x, 0.0);

    internal static double Check(double stdDev)
    {
        if (double.IsNaN(stdDev) || double.IsInfinity(stdDev) || stdDev < 0.0)
        {
            throw Failure(SkyErrorKind.InvalidInput, "std_dev",
                string.Create(CultureInfo.InvariantCulture, $"std_dev must be finite and not negative, found {stdDev}"));
        }

        return stdDev;
    }

    internal static SkyException Failure(SkyErrorKind kind, string field, string reason) =>
        new(kind, (int)kind, 0, 0, 0, 0, 0.0, 0.0, field, reason);
}

/// <summary>The result of a call with uncertain inputs: value, standard deviation and gradient of each output.</summary>
public sealed record MeasuredResult
{
    private readonly double[] values;
    private readonly double[] stdDevs;
    private readonly double[][] gradients;
    private readonly string?[] reasons;

    internal MeasuredResult(
        string[] outputs, double[] values, double[] stdDevs, double[][] gradients, string?[] reasons,
        string[] warnings)
    {
        Outputs = outputs;
        this.values = values;
        this.stdDevs = stdDevs;
        this.gradients = gradients;
        this.reasons = reasons;
        Warnings = warnings;
    }

    /// <summary>Gets the output names, in the order of the C function.</summary>
    public IReadOnlyList<string> Outputs { get; }

    /// <summary>Gets the near_limit warnings. Each one names the input. The list is empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Tells whether an output has a value.</summary>
    /// <param name="output">The output name.</param>
    /// <returns>False when the output is unavailable (a jump of the formula).</returns>
    public bool IsAvailable(string output) => reasons[Index(output)] is null;

    /// <summary>Gives the nominal value of an output; it has the same bits as the plain call.</summary>
    /// <param name="output">The output name.</param>
    /// <returns>The value.</returns>
    /// <exception cref="SkyException">The output is unavailable; the exception holds the reason.</exception>
    public double Value(string output) => values[Checked(output)];

    /// <summary>Gives the standard deviation of an output.</summary>
    /// <param name="output">The output name.</param>
    /// <returns>The standard deviation.</returns>
    /// <exception cref="SkyException">The output is unavailable; the exception holds the reason.</exception>
    public double StdDev(string output) => stdDevs[Checked(output)];

    /// <summary>Gives the partial derivatives of an output by each input, in the order of the plain call.</summary>
    /// <param name="output">The output name.</param>
    /// <returns>A copy of the gradient.</returns>
    /// <exception cref="SkyException">The output is unavailable; the exception holds the reason.</exception>
    public double[] Gradient(string output) => (double[])gradients[Checked(output)].Clone();

    /// <summary>Shows each output with its standard deviation, then the warnings.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        var text = new StringBuilder("MeasuredResult[");
        for (int k = 0; k < Outputs.Count; k++)
        {
            text.Append(k > 0 ? ", " : string.Empty).Append(Outputs[k]).Append('=');
            text.Append(reasons[k] is { } reason
                ? $"unavailable ({reason})"
                : string.Create(CultureInfo.InvariantCulture, $"{values[k]:R} +/- {stdDevs[k]:R}"));
        }

        return text.Append("], warnings=[").Append(string.Join("; ", Warnings)).Append(']').ToString();
    }

    private int Index(string output)
    {
        int k = Array.IndexOf((string[])Outputs, output);
        return k >= 0 ? k : throw Measured.Failure(SkyErrorKind.InvalidInput, "output", $"no output named {output}");
    }

    private int Checked(string output)
    {
        int k = Index(output);
        return reasons[k] is { } reason ? throw Measured.Failure(SkyErrorKind.Unavailable, output, reason) : k;
    }
}

public static unsafe partial class Sky
{
    private const int NoteNearLimit = 1;
    private const int NoteUnavailable = 2;

    private static void CheckShapes(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> corr, int n)
    {
        if (values.Length != n || stdDevs.Length != n)
        {
            throw Measured.Failure(SkyErrorKind.InvalidInput, "values", $"expected {n} inputs and {n} standard deviations");
        }

        foreach (double u in stdDevs)
        {
            Measured.Check(u);
        }

        if (!corr.IsEmpty && corr.Length != n * n)
        {
            throw Measured.Failure(SkyErrorKind.BadCorrelation, "corr", $"expected {n * n} numbers");
        }
    }

    private static MeasuredResult Finish(
        string[] inputs, string[] outputs, double[] value, double[] std, int[] note, double[] grad)
    {
        int n = inputs.Length;
        var warnings = new List<string>();
        var reasons = new string?[outputs.Length];
        var gradients = new double[outputs.Length][];
        for (int k = 0; k < outputs.Length; k++)
        {
            gradients[k] = grad.AsSpan(k * n, n).ToArray();
            int at = (note[k] >> 8) - 1;
            string? input = at >= 0 && at < n ? inputs[at] : null;
            if ((note[k] & 255) == NoteNearLimit)
            {
                string text = "near_limit: " + (input is null
                    ? "a seam is close to the input"
                    : input + " is within 2 standard deviations of a limit");
                if (!warnings.Contains(text))
                {
                    warnings.Add(text);
                }
            }
            else if ((note[k] & 255) == NoteUnavailable)
            {
                reasons[k] = "jump within 2 standard deviations" + (input is null ? string.Empty : " of " + input);
            }
        }

        return new MeasuredResult(outputs, value, std, gradients, reasons, [.. warnings]);
    }
}
