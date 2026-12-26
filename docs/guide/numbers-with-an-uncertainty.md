# Numbers with an uncertainty

Use this page when you measured an input and want to know how sure the result is. If you do not, you do not need this page. The calls on the other pages work as they are.

## Without uncertainty nothing changes

The plain call keeps its name, its arguments, its result type, its error messages and its speed. It has no new argument. You install nothing more. The result has the same bits as before. The library does not look for an uncertainty in a plain number.

You choose uncertainty only when you want it. The change is small: give one measured number, a value and a standard deviation, for each input, in the order of the plain call.

## When to use it

- You know how well you measured the inputs, for example a time to 0.1 s or a latitude to 0.001 radian.
- You want the result with a `+/-` that follows from those inputs.

## What `std_dev` means

`std_dev` is the standard deviation of an input or of a result. It has the unit of its value. For a temperature, it is a difference in degrees. A `std_dev` of 0 means that the input is exact. When all inputs are exact, the result has `std_dev` 0.

The value of an uncertain result is the plain result, bit for bit. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`. In Rust (the `Measured` type is shared by the ricemath libraries), `Measured::new(2000.0, -0.1)` gives:

<!-- output: bad std_dev -->
```text
std_dev is negative, infinite or NaN
```

## Example: `delta_t`

`delta_t` is one of the most used functions. This example gives the year 2000.0, with a standard deviation of 0.1 year. The plain call is on the left, and the uncertain call is on the right.

<table>
<tr><th>Plain</th><th>With uncertainty</th></tr>
<tr><td>

```rust
use ricemath_sky::time::delta_t;
let dt = delta_t(2000.0).unwrap();
println!("{dt}");
```

</td><td>

```rust
use ricemath_sky::time::delta_t_u;
use ricemath_sky::uncertain::Measured;
let year = Measured::new(2000.0, 0.1).unwrap();
let dt = delta_t_u(year).unwrap();
println!("{}", dt.value);
println!("{}", dt.std_dev);
```

</td></tr>
</table>

The gate runs these blocks and compares the output. The plain call prints:

<!-- output: plain -->
```text
63.86
```

The uncertain call prints:

<!-- output: uncertain -->
```text
63.86
0.03345
```

The same call in the other languages. Each uncertain call has the same name as the plain call, or the name with a suffix as noted. The value is the plain result in each language.

| Language | Plain | With uncertainty (`std_dev` 0.1) |
|---|---|---|
| Python | `delta_t(2000.0)` | `delta_t(year)`, where `year` has `nominal` 2000.0 and `std_dev` 0.1; read `.nominal` and `.std_dev` |
| R | `delta_t(2000)` | `delta_t(year)`, where `year` has class `uncertain`; read `nominal()` and `std_dev()` |
| Java | `Sky.deltaT(2000.0)` | `Sky.deltaT(new Measured(2000.0, 0.1))`; read `value(output)` and `stdDev(output)` |
| JavaScript | `sky.deltaT(2000)` | `sky.deltaT({ value: 2000, stdDev: 0.1 })`; read `value` and `stdDev` |
| Perl | `delta_t(2000)` | `delta_t({ value => 2000, std_dev => 0.1 })`; read `{value}` and `{std_dev}` |
| MATLAB and Octave | `ricemath.sky.delta_t(2000)` | `ricemath.sky.delta_t(struct('value', 2000, 'std_dev', 0.1))` |
| Go | `sky.DeltaT(2000.0)` | `sky.DeltaTU(sky.Measured{Value: 2000, StdDev: 0.1})` |
| C# | `Sky.DeltaT(2000.0)` | `Sky.DeltaT(new Measured(2000.0, 0.1))`; read `Value(output)` and `StdDev(output)` |
| Fortran | `call sky_delta_t(2000.0_c_double, dt, err)` | `call sky_delta_t(measured(2000.0_c_double, 0.1_c_double), r, err)`; read `r%value` and `r%std_dev` |
| COBOL | `sky-delta-t` | `sky-delta-t-u`, with a table of values and a table of standard deviations |
| Excel | `=SKY.DELTA_T(2000)` | `=SKY.DELTA_T_U(2000, 0.1)`; the result is `value`, `std_dev` and `note` in three cells |
| Ada | `Refr.Refraction_From_Apparent (0.1, 1010.0, 10.0)` | `Refr.Refraction_From_Apparent ((0.1, 0.001), (1010.0, 1.0), (10.0, 0.5))` |

JavaScript, Perl and MATLAB count the inputs as independent. Use the gradient that the result holds if your inputs are correlated.

## A warning

An input is near a limit when its nominal value plus or minus 2 standard deviations leaves the range of the input. You then get the full result and a warning that names the input. It is not a failure. A nominal value that is outside the range is an error, as in the plain call.

In Rust, the warning is in the field `warning`:

<!-- output: warning -->
```text
near_limit: year
```

This is the text for `delta_t_u(Measured::new(9999.0, 1.0).unwrap())`. In the other languages the warning looks like this:

- Python and R: a warning that names the input.
- Java: a `near_limit` entry in the result that names the input.
- JavaScript: a `near_limit` entry in `warnings` and a call of `console.warn`.
- Perl: a `carp` message. MATLAB and Octave: a warning message.
- Go: a warning field of the result.
- C#: a `Warnings` list in the result that names the input; `ToString()` shows it.
- Fortran and COBOL: the note is `near_limit: <input>`, and the status is still 0.
- Excel: the `note` cell shows `near_limit: <input>`.

## Corners: where the formula changes

Some functions change their formula at a point, for example `delta_t` at the years 1900, 1920, 1941, 1961, 1986, 2005, 2050 and 2150. If your input is within 2 standard deviations of such a point, the library measures the step of the result across the point.

- When the step is small (at most 0.01 of the `std_dev`), you get the result with the `near_limit` warning. Near a corner, the larger `+/-` is given: the step is added to the `std_dev`.
- When the step is larger, that output is unavailable. See the next section.

## An output that is unavailable

The library never gives a wrong `+/-`. When an output has no single slope, that output is unavailable and has a reason. The other outputs are normal. Examples: the azimuth at the zenith, a rise time within 2 standard deviations of the edge of the day, or a step in `delta_t` that is larger than the `std_dev`.

A function with one output gives an error that holds the reason. What to do: give a smaller `std_dev`, move the nominal value away from the point, or use the plain call and a second call on each side of the point.

## Correlated inputs

By default the inputs are independent. The variance of an output is the sum over i and j of `g[i] * g[j] * u[i] * u[j] * r[i][j]`. Here `g` are the partial derivatives, `u` are the standard deviations and `r` is the correlation matrix. With no matrix, `r` is the identity.

In Rust, Go and Fortran, pass a correlation matrix. In JavaScript, Perl and MATLAB, use the gradient of the result and calculate the variance with your `r`. In Rust, the `_propagate` form takes arrays and an optional matrix:

```rust
use ricemath_sky::time::tt_from_ut1_propagate;
let r = tt_from_ut1_propagate([2_451_545.0, 69.0], [1e-6, 1.0], None).unwrap();
println!("{}", r.gradient.len());
```

## The method is first order

The `std_dev` comes from the first partial derivatives at the nominal point. It is exact for a straight line and an estimate for a curve. For a large `std_dev`, compare with a second call at the nominal value plus and minus one `std_dev`.

## Which functions have it

The list of functions, with their limits, corners and unavailable outputs, is on the [functions page](../pages/functions.md#the-uncertain-form-of-each-function). The functions that are not in that list take plain numbers only.

Back to the [guide index](index.md).

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sky/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sky/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sky/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sky/blob/main/docs/pages/under-construction.md#vb)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
