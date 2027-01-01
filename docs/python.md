# Python

## Install

```sh
pip install pyrmathsky
```

```python
import pyrmathsky
```

The package needs CPython 3.11 or later.
The wheels are for these platforms:

- Linux x86_64 and aarch64
- macOS x86_64 and arm64
- Windows x86_64 (AMD64)

The wheel holds the C library and has no runtime dependency.
An installed package needs no Rust toolchain and no `RICEMATH_SKY_LIB`.

### Build from source

You need the Rust toolchain and maturin.
These commands are for Linux.
Run them from the repository root.
They build the C library, copy it into the package and build the wheel.

```sh
cargo build --release -p ricemath-sky-capi
mkdir -p python/pyrmathsky/_lib
cp target/release/libricemath_sky_capi.so python/pyrmathsky/_lib/
maturin build --release --manifest-path python/pyo3/Cargo.toml --out target/wheels
```

On macOS, copy `libricemath_sky_capi.dylib`.
On Windows, copy `ricemath_sky_capi.dll`.

The package loads the shared library from the first of these locations:

1. The path in `RICEMATH_SKY_LIB`.
2. `_lib/` next to `pyrmathsky/_native.py` (installed wheel).
3. `target/release/` of the repository.

## Status

Parts 1 to 4 of the Python binding are done: package and time/frame functions,
positions and events, native fixture replay, and thread tests with this checked
example. The package is named `pyrmathsky`. The build uses maturin and makes
abi3 platform wheels (`cp311-abi3-<platform>`, CPython 3.11 and later).
The wheel uses the compiled pyo3 module `pyrmathsky._native_pyo3`. The wheel also
holds the ctypes layer and the C library in `pyrmathsky/_lib/`. When
`pyrmathsky._native_pyo3` cannot be imported, `import pyrmathsky` uses the ctypes
layer; the public names, signatures and error classes are the same.
`pyrmathsky.BACKEND` is `"pyo3"` or `"ctypes"`.

## Why ctypes

`python/pyrmathsky` is pure Python over the C library, using ctypes and the
Python standard library only. Users need a compatible shared C library, but no
compiler to import and call the package once that library is built. Building
the library from this checkout requires the Rust toolchain. The binding adds
no astronomy formulas; numerical work runs in the Rust core through C.

## ctypes vs pyo3 call overhead

Time per call, measured with `timeit` (best of 5 runs of 200000 calls),
CPython 3.14, Linux x86_64, release build:

| Function | ctypes | pyo3 |
| --- | --- | --- |
| `delta_t(2000.5)` (float in, float out) | 8.1 µs | 0.8 µs |
| `sun_position(2451545.0)` (returns a record) | 12.9 µs | 31.4 µs |

For a function with float arguments and a float result, the pyo3 module
removes most of the ctypes call overhead. For a function that returns a
record, the current pyo3 path converts the native result into the public
dataclass in Python, and that conversion costs more than the ctypes call.
The numerical results are the same bits in both layers.

## Setup

From the repository root:

```sh
cargo build --release -p ricemath-sky-capi
PYTHONPATH=python python3 python/examples/example.py
```

Add `python/` to `PYTHONPATH` to import the source package. By default it loads
the shared library from this checkout's `target/release/`: Linux
`libricemath_sky_capi.so`, macOS `libricemath_sky_capi.dylib`, or Windows
`ricemath_sky_capi.dll`. To select another shared library, set
`RICEMATH_SKY_LIB` before importing:

```sh
PYTHONPATH=python RICEMATH_SKY_LIB=/absolute/path/libricemath_sky_capi.so python3 python/examples/example.py
```

`RICEMATH_SKY_LIB` selects the library; the package must still be on Python's
import path. A missing or unloadable library raises `LibraryNotFoundError`.

## API

Import with `import pyrmathsky as sky`. Function arguments have the names and
order in the [type stub](../python/pyrmathsky/__init__.pyi); the Python layer
manages C output pointers and per-call error detail. See the [C API](c-api.md)
and [function guides](guide/index.md) for domains and model limits.

| Python function | C function | Python result |
|---|---|---|
| `julian_day` | `rm_sky_julian_day` | float |
| `calendar_date` | `rm_sky_calendar_date` | CalendarDate |
| `delta_t` | `rm_sky_delta_t` | float |
| `tt_from_ut1` | `rm_sky_tt_from_ut1` | float |
| `ut1_from_tt` | `rm_sky_ut1_from_tt` | float |
| `mean_obliquity` | `rm_sky_mean_obliquity` | float |
| `mean_obliquity_batch` | `rm_sky_mean_obliquity_batch` | None |
| `greenwich_mean_sidereal_time_batch` | `rm_sky_greenwich_mean_sidereal_time_batch` | None |
| `illuminated_fraction_batch` | `rm_sky_illuminated_fraction_batch` | None |
| `tt_from_ut1_batch` | `rm_sky_tt_from_ut1_batch` | None |
| `ut1_from_tt_batch` | `rm_sky_ut1_from_tt_batch` | None |
| `nutation` | `rm_sky_nutation` | Nutation |
| `ecliptic_to_equatorial` | `rm_sky_ecliptic_to_equatorial` | Equatorial |
| `equatorial_to_horizontal` | `rm_sky_equatorial_to_horizontal` | Horizontal |
| `greenwich_mean_sidereal_time` | `rm_sky_greenwich_mean_sidereal_time` | float |
| `greenwich_apparent_sidereal_time` | `rm_sky_greenwich_apparent_sidereal_time` | float |
| `angular_separation` | `rm_sky_angular_separation` | float |
| `sun_position` | `rm_sky_sun_position` | SunPosition |
| `moon_position` | `rm_sky_moon_position` | MoonPosition |
| `geocentric_observer` | `rm_sky_geocentric_observer` | ObserverPosition |
| `topocentric_equatorial` | `rm_sky_topocentric_equatorial` | Equatorial |
| `moon_topocentric` | `rm_sky_moon_topocentric` | Equatorial |
| `moon_horizontal` | `rm_sky_moon_horizontal` | Horizontal |
| `refraction_from_apparent` | `rm_sky_refraction_from_apparent` | float |
| `refraction_from_true` | `rm_sky_refraction_from_true` | float |
| `phase_angle` | `rm_sky_phase_angle` | float |
| `illuminated_fraction` | `rm_sky_illuminated_fraction` | float |
| `bright_limb_angle` | `rm_sky_bright_limb_angle` | float |
| `moon_illumination` | `rm_sky_moon_illumination` | MoonIllumination |
| `next_moon_quarter` | `rm_sky_next_moon_quarter` | MoonQuarter |
| `local_solar_eclipse` | `rm_sky_local_solar_eclipse` | LocalSolarEclipse or None |
| `next_apsis_kepler` | `rm_sky_next_apsis_kepler` | ApsisEvent |
| `next_apsis_search` | `rm_sky_next_apsis_search` | ApsisEvent |
| `planet_transit_search` | `rm_sky_planet_transit_search` | Transit or None |
| `sun_rise_set` | `rm_sky_sun_rise_set` | DayEvents |
| `moon_rise_set` | `rm_sky_moon_rise_set` | DayEvents |
| `twilight` | `rm_sky_twilight` | DayEvents |
| `sun_times` | `rm_sky_sun_times` | SunTimes |
| `rise_transit_set` | `rm_sky_rise_transit_set` | DayEvents |
| `constellation_at` | `rm_sky_constellation_at` | str or None |
| `constellation_at_b1875` | `rm_sky_constellation_at_b1875` | str or None |
| `day_of_week` | `rm_sky_day_of_week` | int |
| `jd_from_unix` | `rm_sky_jd_from_unix` | float |
| `unix_from_jd` | `rm_sky_unix_from_jd` | float |
| `equinox_solstice` | `rm_sky_equinox_solstice` | float |
| `equation_of_time` | `rm_sky_equation_of_time` | float |
| `sun_hour_angle` | `rm_sky_sun_hour_angle` | float |
| `sun_horizontal` | `rm_sky_sun_horizontal` | Horizontal |
| `parallactic_angle` | `rm_sky_parallactic_angle` | float |
| `equatorial_to_ecliptic` | `rm_sky_equatorial_to_ecliptic` | Ecliptic |
| `horizontal_to_equatorial` | `rm_sky_horizontal_to_equatorial` | HourAngleDeclination |
| `equatorial_to_galactic` | `rm_sky_equatorial_to_galactic` | Galactic |
| `galactic_to_equatorial` | `rm_sky_galactic_to_equatorial` | Equatorial |
| `precess_equatorial` | `rm_sky_precess_equatorial` | Equatorial |
| `lunar_shadow_radii` | `rm_sky_lunar_shadow_radii` | ShadowRadii |
| `next_solar_longitude` | `rm_sky_next_solar_longitude` | float |
| `next_moon_apsis` | `rm_sky_next_moon_apsis` | MoonApsis |
| `next_moon_node` | `rm_sky_next_moon_node` | MoonNode |
| `next_lunar_eclipse` | `rm_sky_next_lunar_eclipse` | LunarEclipse |
| `next_solar_eclipse` | `rm_sky_next_solar_eclipse` | SolarEclipse |

Results are frozen dataclasses with these fields, in order:

| Public type | Fields |
|---|---|
| `CalendarDate` | `year`, `month`, `day` (fractional day of month) |
| `Nutation` | `longitude`, `obliquity` |
| `Equatorial` | `right_ascension`, `declination` |
| `Horizontal` | `azimuth`, `altitude` |
| `SunPosition` | `true_longitude`, `apparent_longitude`, `distance` (au), `right_ascension`, `declination` |
| `MoonPosition` | `longitude`, `latitude`, `distance` (km), `parallax`, `apparent_longitude`, `right_ascension`, `declination` |
| `ObserverPosition` | `rho_sin`, `rho_cos` (equatorial radii) |
| `MoonIllumination` | `elongation`, `phase_angle`, `illuminated_fraction` |
| `MoonQuarter` | `quarter` (Quarter), `jd_tt` |
| `LocalContact` | `jd_tt`, `sun_altitude` (radians) |
| `LocalSolarEclipse` | `kind`, `maximum`, `magnitude`, `moon_sun_ratio`, `first_contact`, `second_contact`, `third_contact`, `fourth_contact` (second and third are None for a partial eclipse) |
| `BodyState` | `right_ascension`, `declination`, `standard_altitude` |
| `DayEvents` | `rise`, `transit`, `set` (UT1 Julian days or None) |
| `ApsisEvent` | `jd_tt`, `distance` (au) |
| `SkyPosition` | `right_ascension`, `declination`, `distance` (au) |
| `Transit` | `exterior_ingress`, `interior` (pair or None), `greatest`, `exterior_egress`, `min_separation` |
| `Ecliptic` | `longitude`, `latitude` |
| `Galactic` | `longitude`, `latitude` |
| `HourAngleDeclination` | `hour_angle`, `declination` |
| `ShadowRadii` | `umbra`, `penumbra` |
| `MoonApsis` | `perigee` (bool), `jd_tt`, `distance` (km) |
| `MoonNode` | `ascending` (bool), `jd_tt` |
| `LunarEclipse` | `kind`, `jd_tt`, `separation`, `umbral_magnitude`, `penumbral_magnitude` |
| `SolarEclipse` | `kind`, `jd_tt`, `axis_distance` (Earth radii) |

| Other public name | Meaning |
|---|---|
| `Quarter` | IntEnum: NEW=0, FIRST_QUARTER=1, FULL=2, LAST_QUARTER=3 |
| `Apsis` | IntEnum: PERIHELION=0, APHELION=1 |
| `Twilight` | IntEnum: CIVIL=0, NAUTICAL=1, ASTRONOMICAL=2 (Sun altitude -6, -12, -18 degrees) |
| `LocalSolarEclipseKind` | IntEnum: PARTIAL=0, ANNULAR=1, TOTAL=2 |
| `DayKind` | IntEnum: NORMAL=0, POLAR_DAY=1, POLAR_NIGHT=2 |
| `SunTimes` | `sunrise`, `noon`, `sunset`, `civil_dawn`, `civil_dusk`, `nautical_dawn`, `nautical_dusk`, `astronomical_dawn`, `astronomical_dusk` (local hours or None), `day_length` (hours), `kind` (`DayKind`), `delta_t` (seconds); a caller with measured inputs uses `sun_rise_set_u` and `twilight_u` |
| `__version__` | String from `rm_sky_version` |
| `SkyError` | Base exception for a failed C call |
| `InvalidInputError` | SkyError and ValueError; kind 1 |
| `NoValueError` | SkyError and ArithmeticError; kind 2 |
| `NoConvergenceError` | SkyError and ArithmeticError; kind 3 |
| `NearLimitWarning` | UserWarning that names an input near a limit when a measured argument is used |
| `LibraryNotFoundError` | OSError when the shared library cannot be loaded |

`SkyError` and its subclasses copy these diagnostic fields into each exception:
`code` (C status), `kind` (numeric error kind), `kind_name` (text name),
`position` (zero-based C argument position, or -1 when absent), `field` (core
input name), and `reason` (explanation). `LibraryNotFoundError` is a loader
exception and does not carry those C diagnostics.

`rise_transit_set(jd_ut1_start, delta_t, latitude, longitude, body)` takes a
Python function `body(jd_tt)` returning `BodyState` in radians. It receives TT
Julian days and may be called repeatedly during the one-day search. Return
apparent equatorial coordinates and the standard altitude for each requested
time. The binding preserves and re-raises a body function's exception; a return
value other than `BodyState` raises TypeError. Absent events are None, including
polar day or night. Transit is upper transit. Hourly samples can miss two
crossings within one hour.

## Units

Angles are radians, including right ascension, azimuth, longitude and latitude;
right ascension, azimuth and sidereal time wrap into [0, 2*pi). Times are Julian
days with TT or UT1 as named by the argument or field. Calendar conversion
does not choose a time scale. No UTC-to-UT1 conversion is provided. Delta T is
TT minus UT1 in seconds. Sun distance is au; Moon distance and all arguments
named `distance_km`, `sun_distance_km` or `moon_distance_km` are km. Observer
height is metres, pressure hPa, and temperature degrees C. Fractions and
`rho_sin`/`rho_cos` are dimensionless. Calendar years use astronomical numbering
(year 0 exists), and `delta_t` takes a decimal year.

## Threads

The C library keeps no state. Each Python call owns its output and detail
struct, and each exception copies its diagnostics. ctypes releases the Python
lock during the C call and reacquires it for a Python callback. A body callback
runs on the calling thread. Callers must synchronize any mutable data shared
by their body functions.

`python/tests/test_threads.py` runs every native fixture call four times with
eight workers, comparing result bits and exception classes, codes and fields
with a serial run. A separate test retains exceptions from two simultaneous
different failures and checks each call's own diagnostics.

## Equal bits

Part 3's `python/tests/test_replay.py` decodes the exact floating-point arguments
of every native R row in `RICEMATH_SKY_RESULTS`, covering all 27 functions.
It compares all result bits, error codes and input fields with the native
build. Optional event times become None; their presence flags are compared,
and NaN payloads for absent events are ignored. This proves binding agreement
with the native model on the fixtures, rather than accuracy against an
independent ephemeris. The gate generates native results before running pytest.

## Example

The complete program is [python/examples/example.py](../python/examples/example.py).
Run it with the setup command above. It computes midsummer events at Greenwich
and prints an invalid month's diagnostic. `python/tests/test_example.py` runs
it in a subprocess and compares its output with this block and the C example's
documented output. The following text is captured from a run:

<!-- expected output of python/examples/example.py -->
```text
julian_day 2460482.500000000
delta_t 74.167962250
tt_from_ut1 2460482.500858426
sun_position 1.5732137487582 0.409079942063666 1.01624172756435
sun_rise 2460482.654742879
sun_transit 2460483.001340760
sun_set 2460483.347923171
twilight_rise none
twilight_transit 2460483.001340760
twilight_set none
next_moon_quarter 2 2460483.548077075
error 513 1 invalid_input 1 month
```

## Uncertainty

Plain calls do not change. A call with plain numbers returns the same type and the same bits as before, and the package does not read any uncertainty attribute of a plain number.

A number that has `nominal` and `std_dev` attributes (a measured number) can go in any real argument, mixed with plain numbers. The result then has a `nominal` and a `std_dev`. Plain and uncertain calls side by side:

| Plain call | Call with a measured year (`std_dev` 0.1) |
|---|---|
| `delta_t(2000.0)` gives `63.86` | `delta_t(year).nominal` is `63.86` and `delta_t(year).std_dev` is about `0.0334` |

Results of two calls that share one input keep their correlation, so their difference has the standard deviation of the combined derivative.


Scalar functions with a C `_propagate` export accept duck-typed measured objects (attributes `nominal` and `std_dev`, caller arithmetic) in any real argument, mixed with plain numbers. The plain call runs first; only when it rejects an argument as not a number are `nominal` and `std_dev` read. Each available output is `value + sum(g[i] * (x[i] - x[i].nominal))`, so correlations survive later arithmetic. When a measured object has a `covariance(other)` method, the input correlation matrix goes to C. A multi-field result has `None` in unavailable fields and an `unavailable` mapping of field names to reasons. This path uses the ctypes backend. `python3 -I tools/gen_python_uncertain_stubs.py` adds the uncertain overloads to the stub.

`local_solar_eclipse_u`: not exported; this Rust uncertainty form requires a separate python binding task.
