# ricemath-sky, for C# and .NET

{{LANGUAGES}}

`ricemath-sky` is a library of astronomy math. It finds Sun and Moon positions,
rise and set times, twilight, Moon phases, eclipses, and calendar dates.
It needs no network or ephemeris file. The Sun model is accurate to about
0.01 degree; the Moon model to about 10 arcseconds.

The assembly is `RiceMath.Sky` (namespace `RiceMath.Sky`, target `net10.0`). It calls the
C library of ricemath-sky with source-generated P/Invoke. It needs no third-party package.

## Install

Build the library from the source. These steps work today:

```text
cargo build --release -p ricemath-sky-capi
dotnet build csharp/src/RiceMath.Sky.csproj -c Release
dotnet add reference csharp/src/RiceMath.Sky.csproj
```

Run the commands from the root of the repository. `dotnet add reference` runs in the folder of
your own project; give it the path of `RiceMath.Sky.csproj`. Then set the environment variable
`RICEMATH_SKY_LIB` to the full path of the C library that `cargo` built, in `target/release`.

When the package is on NuGet, this command installs it:

```text
dotnet add package RiceMath.Sky
```

The NuGet package holds the C library for these platforms, in `runtimes/<rid>/native`: linux-x64,
linux-arm64, osx-x64, osx-arm64 and win-x64. A platform that is not in this list needs a build of the C library from the repository. You install no
C library yourself.

The assembly needs the file `libricemath_sky_capi.so` (Linux), `libricemath_sky_capi.dylib`
(macOS) or `ricemath_sky_capi.dll` (Windows). It looks for the file in this order:

1. The file named by the environment variable `RICEMATH_SKY_LIB`.
2. The `runtimes/<os>-<arch>/native` folder of the package, or the folder of the assembly.
3. The system library search path.

When none works, the error message names `RICEMATH_SKY_LIB` and the expected file name.

## Example

Save this complete program as `Program.cs`:

```csharp
using System;
using System.Globalization;
using RiceMath.Sky;

double jd = Sky.JulianDay(2024, 6, 21.0);
double dt = Sky.DeltaT(2024.5);
double tt = Sky.TtFromUt1(jd, dt);
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"JD UT1: {jd:F9}"));
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"Delta T: {dt:F9} s"));
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"JD TT: {tt:F9}"));
```

Output:

```text
JD UT1: 2460482.500000000
Delta T: 74.167962250 s
JD TT: 2460482.500858426
```

The same call in F#:

```fsharp
open RiceMath.Sky

let jd = Sky.JulianDay(2024, 6u, 21.0)
printfn "JD UT1: %.9f" jd
```

The same call in Visual Basic:

```vb
Imports RiceMath.Sky

Module Example
    Sub Main()
        Dim jd As Double = Sky.JulianDay(2024, 6UI, 21.0)
        Console.WriteLine("JD UT1: " & jd.ToString("F9", Globalization.CultureInfo.InvariantCulture))
    End Sub
End Module
```

## Batch calls

`Sky.MeanObliquityBatch`, `Sky.GreenwichMeanSiderealTimeBatch`,
`Sky.IlluminatedFractionBatch`, `Sky.TtFromUt1Batch` and `Sky.Ut1FromTtBatch`
take `ReadOnlySpan<double>` inputs, including arrays, and invoke the C batch
function once. The time conversions take two spans of equal length.
`BatchResult.Values` holds the entire output array, with NaN for invalid rows;
`Error` is null on success. Otherwise `Error` carries the native error and its
first invalid `Index` when bit 4 of `Set` is present. Length errors have no index.
Empty inputs return an empty array.

### `MeanObliquityBatch`

`Sky.MeanObliquityBatch(jdTt)` evaluates TT Julian days and returns obliquities in radians.

### `GreenwichMeanSiderealTimeBatch`

`Sky.GreenwichMeanSiderealTimeBatch(jdUt1)` evaluates UT1 Julian days and returns radians.

### `IlluminatedFractionBatch`

`Sky.IlluminatedFractionBatch(phaseAngle)` takes phase angles in radians and returns fractions.

### `TtFromUt1Batch`

`Sky.TtFromUt1Batch(jdUt1, deltaT)` converts UT1 Julian days with delta T in seconds.

### `Ut1FromTtBatch`

`Sky.Ut1FromTtBatch(jdTt, deltaT)` converts TT Julian days with delta T in seconds.

## Errors

A failed scalar call throws `SkyException`. No method returns a status number. The exception has
`Kind` (the enum `SkyErrorKind`), `Field` (the input that failed), `Reason`, `Code`, `Set`,
`Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`. `Set` tells which of the last
five fields hold a value: 1 for `Expected`, 2 for `Found`, 4 for `Index`, 8 for
`ExpectedValue`, 16 for `FoundValue`.

```csharp
try
{
    Sky.JulianDay(2024, 13, 1.0);
}
catch (SkyException error)
{
    Console.WriteLine($"{error.Kind}: {error.Field}: {error.Reason}");
}
```

Output:

```text
InvalidInput: month: must be in 1 ..= 12
```

## Numbers with an uncertainty

Plain calls do not change: the same signature, the same result and the same error messages, and
no new package. This section is for readers who have a measured number and want the error of the
result. The plain call and the uncertain call, side by side:

| Plain | With an uncertainty |
|---|---|
| `Sky.DeltaT(2024.5)` | `Sky.DeltaT(new Measured(2024.5, 0.1))` |
| `Sky.JulianDay(2024, 6, 21.0)` | `Sky.JulianDay(2024, 6, new Measured(21.0, 0.01))` |

Replace each real input by one `Measured(value, stdDev)`, in the order of the plain call. The
integer inputs stay integers. `Measured.Exact(x)` is an exact input (standard deviation 0). The
method with the same name returns a `MeasuredResult`. Read `Value(output)`, `StdDev(output)` and
`Gradient(output)`; the value has the same bits as the plain call. A `stdDev` that is negative,
infinite or NaN throws `SkyException` that names `std_dev`.

```csharp
using System;
using System.Globalization;
using RiceMath.Sky;

double plain = Sky.DeltaT(2024.5);
MeasuredResult result = Sky.DeltaT(new Measured(2024.5, 0.1));
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"Delta T: {plain:F6} s"));
Console.WriteLine(string.Create(CultureInfo.InvariantCulture,
    $"Delta T: {result.Value("value"):F6} s +/- {result.StdDev("value"):F6} s"));
```

Output:

```text
Delta T: 74.167962 s
Delta T: 74.167962 s +/- 0.059603 s
```

When an input is within 2 standard deviations of the edge of its range, the result is complete
and `Warnings` names the input. `ToString()` shows the warnings. A warning looks like this:

```csharp
MeasuredResult r = Sky.GeocentricObserver(new Measured(1.5707, 0.001), new Measured(100.0, 1.0));
Console.WriteLine(r.Warnings[0]);
```

Output:

```text
near_limit: latitude is within 2 standard deviations of a limit
```

An output that a jump of the formula leaves without a value has `IsAvailable(output)` false, and
reading it throws `SkyException` (kind `Unavailable`) with the reason. A call with no output left
throws the same exception. The method with the ending `Propagate` takes `ReadOnlySpan<double>`
values, standard deviations and an optional row-major correlation matrix (empty means independent
inputs). The code calls the `_propagate` functions of the C library. The plain calls above do not
change when you add this.

## Functions

Every function is a static method of `Sky`. Floating-point values are `double`. The C library
has no `float` form, so no method has a `float` overload. Angles are radians. A Julian day has
the time scale of the argument name. Delta T is in seconds. Moon and observer distances are in
km, Sun distances in au, heights in metres, pressure in hPa and temperature in degrees Celsius.
Longitude is positive east.

A result with several values is a `readonly record struct`, for example `Equatorial`. A flag
such as `HasRise` is a `bool`; an absent event has `false` and a NaN time. A boundary table is a
`ReadOnlySpan<ConstellationBoundary>`. A callback is a delegate (`BodyFunc`, `DistanceFunc`,
`PositionFunc`) that runs on the calling thread. When the delegate throws, the search stops and
the same exception is thrown again after the C call returns. The methods keep no state, so they
can run on many threads at once.

Functions that cannot be called from C#: none. Each function of the C library has a method.

{{FUNCTIONS}}
{{NOTIN}}

## Release notes

Version 0.1.2 adds the C# and .NET binding with typed results, error details, callbacks and
concurrent calls over the full C function surface.

Source: https://github.com/ricemath/ricemath-sky/tree/main/csharp

{{FOOTER}}
