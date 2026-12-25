using System;
using System.IO;
using System.Reflection;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Sky;

/// <summary>The kind of an error of the C library.</summary>
public enum SkyErrorKind
{
    /// <summary>The code is not an error kind.</summary>
    None = 0,

    /// <summary>An input is outside its domain.</summary>
    InvalidInput = 1,

    /// <summary>The input is valid but has no value.</summary>
    NoValue = 2,

    /// <summary>A search did not converge.</summary>
    NoConvergence = 3,

    /// <summary>A null pointer reached the C library.</summary>
    NullPointer = 4,

    /// <summary>The C library stopped on an internal fault.</summary>
    Panic = 5,

    /// <summary>The error is not one of the known kinds.</summary>
    UnknownError = 6,

    /// <summary>The correlation matrix has the wrong size or is not valid.</summary>
    BadCorrelation = 7,

    /// <summary>An output has no value: a jump of the formula, or no output is left.</summary>
    Unavailable = 8,
}

/// <summary>The error of a failed call of the C library, with the fields of the C error detail.</summary>
public sealed class SkyException : Exception
{
    /// <summary>Initializes a new instance with the fields of the C error detail.</summary>
    /// <param name="kind">The kind of error.</param>
    /// <param name="code">The diagnostic code.</param>
    /// <param name="set">The bits of the extra fields that are present.</param>
    /// <param name="expected">The expected count.</param>
    /// <param name="found">The found count.</param>
    /// <param name="index">The index of the bad element.</param>
    /// <param name="expectedValue">The expected value.</param>
    /// <param name="foundValue">The found value.</param>
    /// <param name="field">The name of the input.</param>
    /// <param name="reason">The reason.</param>
    public SkyException(
        SkyErrorKind kind, int code, uint set, ulong expected, ulong found, ulong index,
        double expectedValue, double foundValue, string field, string reason)
        : base($"{kind}: {field}: {reason}")
    {
        Kind = kind;
        Code = code;
        Set = set;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
        Field = field;
        Reason = reason;
    }

    /// <summary>Gets the kind of error.</summary>
    public SkyErrorKind Kind { get; }

    /// <summary>Gets the diagnostic code: the kind plus 256 times the argument position plus 1.</summary>
    public int Code { get; }

    /// <summary>Gets the bits that tell which extra fields are present: 1, 2, 4, 8, 16.</summary>
    public uint Set { get; }

    /// <summary>Gets the expected count, when bit 1 of Set is on.</summary>
    public ulong Expected { get; }

    /// <summary>Gets the found count, when bit 2 of Set is on.</summary>
    public ulong Found { get; }

    /// <summary>Gets the index of the bad element, when bit 4 of Set is on.</summary>
    public ulong Index { get; }

    /// <summary>Gets the expected value, when bit 8 of Set is on.</summary>
    public double ExpectedValue { get; }

    /// <summary>Gets the found value, when bit 16 of Set is on.</summary>
    public double FoundValue { get; }

    /// <summary>Gets the name of the input that caused the error.</summary>
    public string Field { get; }

    /// <summary>Gets the reason of the error.</summary>
    public string Reason { get; }
}

internal sealed class CallbackState
{
    private ExceptionDispatchInfo? error;

    internal CallbackState(params Delegate[] functions) => Functions = functions;

    internal Delegate[] Functions { get; }

    internal bool Failed => error is not null;

    internal void Capture(Exception e) => error = ExceptionDispatchInfo.Capture(e);

    internal void Rethrow() => error?.Throw();
}

public static unsafe partial class Sky
{
    private static string Text(byte* p, int max)
    {
        int n = 0;
        while (n < max && p[n] != 0)
        {
            n++;
        }

        return Encoding.Latin1.GetString(p, n);
    }

    private static void SetText(byte* p, int length, string value, string field)
    {
        ArgumentNullException.ThrowIfNull(value);
        if (value.Length != length)
        {
            throw new ArgumentException($"{field} must have {length} characters.", field);
        }

        for (int i = 0; i < length; i++)
        {
            if (value[i] > 255)
            {
                throw new ArgumentException($"{field} must be Latin-1 text.", field);
            }

            p[i] = (byte)value[i];
        }
    }
}

internal static unsafe partial class Native
{
    internal const string EnvironmentVariable = "RICEMATH_SKY_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_sky_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_sky_capi.dylib"
        : "libricemath_sky_capi.so";

    internal static void Check(int code, N_error_detail d)
    {
        if (code == 0)
        {
            return;
        }

        var kind = Sky.ErrorKind(code);
        string field = Marshal.PtrToStringUTF8((nint)d.field) ?? string.Empty;
        string reason = Marshal.PtrToStringUTF8((nint)d.reason) ?? string.Empty;
        throw new SkyException(
            kind, code, d.set, d.expected, d.found, d.index, d.expected_value, d.found_value, field, reason);
    }

    internal static string MissingMessage() =>
        $"The C library of ricemath-sky was not found. Set the environment variable {EnvironmentVariable} "
        + $"to the full path of the file {FileName}, or put {FileName} in the runtimes folder of the package "
        + "or in a folder of the system library search path.";

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != LibraryName)
        {
            return 0;
        }

        string? file = Environment.GetEnvironmentVariable(EnvironmentVariable);
        if (!string.IsNullOrEmpty(file))
        {
            if (NativeLibrary.TryLoad(file, out nint forced))
            {
                return forced;
            }

            throw new DllNotFoundException($"{MissingMessage()} The value {file} could not be loaded.");
        }

        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        string[] candidates =
        [
            Path.Combine(AppContext.BaseDirectory, "runtimes", $"{os}-{arch}", "native", FileName),
            Path.Combine(Path.GetDirectoryName(assembly.Location) ?? AppContext.BaseDirectory, FileName),
        ];
        foreach (string candidate in candidates)
        {
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out nint found))
            {
                return found;
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out nint system))
        {
            return system;
        }

        throw new DllNotFoundException(MissingMessage());
    }
}
