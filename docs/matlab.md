# MATLAB and Octave

## Status

The `ricemath.sky` functions bind every numerical C export through one MEX
gateway. The binding and Octave package are not published. Build locally;
no File Exchange upload or package registry release is available.

## Build with Octave

Use Octave 8 or later, `mkoctfile`, `tar`, a C compiler, Rust, and Python 3 for the
package index generator. From the repository root on Linux, run the gate's
build commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-sky-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_sky_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_sky_mex.mex
```

In Octave, still at the repository root:

```matlab
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
run(fullfile(root, 'matlab', 'examples', 'example.m'));
addpath(fullfile(root, 'matlab', 'pkg'));
archive = build_pkg(tempname(), fullfile(root, 'target', 'matlab', 'ricemath_sky_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-sky');
```

`build_pkg(out_dir, mex_file)` returns the absolute path of
`ricemath-sky-<version>.tar.gz`. Its output directory must be outside the
checkout, with an existing parent. It stages under that directory and cleans
its staging folder on success or error. The archive contains the wrappers,
helper functions, prebuilt MEX file, gateway sources for reference, both
licences, DESCRIPTION, and an INDEX generated from `--list`. `COPYING` also
contains the MIT licence for Octave's package manager. Installation does not
compile code. Rebuild for each operating system, architecture and compatible
Octave ABI; this is a native binary package, not a portable source release.

Use a fresh Octave session after installation to avoid checkout paths hiding
the installed functions. `pkg unload ricemath-sky` removes its paths;
`pkg uninstall -local ricemath-sky` removes the local installation.

## Build with MATLAB

Build the Rust static library above, then run this Linux MATLAB command from
the repository root with a supported C compiler:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_sky_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_sky_mex');
addpath(fullfile(pwd(), 'matlab', 'src'), fullfile(pwd(), 'matlab', 'generated'), ...
        fullfile(pwd(), 'target', 'matlab'));
```

Adjust linker libraries and static library suffix for other platforms.
The gate has no MATLAB licence and does not run this command. MATLAB
`checkcode` and MATLAB execution remain owner steps (D54). The Octave `pkg`
archive and `build_pkg` are for Octave; MATLAB uses the source paths and its
own compiled MEX file.

## API

Every call below uses the full `ricemath.sky` namespace. Arguments are inputs
in order; C output and detail pointers are managed by the gateway. Full, real
numeric or logical arrays convert to `double`; single precision is converted
before calculation. Sparse, complex and nonnumeric arrays are rejected.
Scalar expansion and singleton dimension broadcasting apply across numeric
arguments. Results preserve the broadcast shape: doubles for scalar results
and struct arrays for field results. Struct fields, including integer codes
and flags, are doubles. `version` returns a character vector.

Angles are radians, azimuth is north towards east, and longitude is positive
east. TT and UT1 Julian days are not UTC. Delta T is TT minus UT1 in seconds;
height is metres, pressure hPa, temperature degrees Celsius, Moon distances km,
and Sun distance au. See the [C API](c-api.md) for input bounds and model limits.
In the table `double` denotes a numeric result; comma lists denote struct fields.

| C export | MATLAB call | Arguments | Result / fields |
|---|---|---|---|
| `rm_sky_angular_separation` | `ricemath.sky.angular_separation(ra1, dec1, ra2, dec2)` | `ra1, dec1, ra2, dec2` | `double in radians` |
| `rm_sky_bright_limb_angle` | `ricemath.sky.bright_limb_angle(sun_right_ascension, sun_declination, moon_right_ascension, moon_declination)` | `sun_right_ascension, sun_declination, moon_right_ascension, moon_declination` | `double in radians` |
| `rm_sky_calendar_date` | `ricemath.sky.calendar_date(jd)` | `jd` | `year, month, day` |
| `rm_sky_day_of_week` | `ricemath.sky.day_of_week(jd)` | `jd` | `double (Sunday 0 through Saturday 6)` |
| `rm_sky_day_of_year` | `ricemath.sky.day_of_year(year, month, day)` | `year, month, day` | `double (ordinal day)` |
| `rm_sky_delta_t` | `ricemath.sky.delta_t(year)` | `year` | `double in seconds` |
| `rm_sky_ecliptic_to_equatorial` | `ricemath.sky.ecliptic_to_equatorial(longitude, latitude, obliquity)` | `longitude, latitude, obliquity` | `right_ascension, declination` |
| `rm_sky_equation_of_time` | `ricemath.sky.equation_of_time(jd_tt)` | `jd_tt` | `double in radians` |
| `rm_sky_equatorial_to_ecliptic` | `ricemath.sky.equatorial_to_ecliptic(right_ascension, declination, obliquity)` | `right_ascension, declination, obliquity` | `longitude, latitude` |
| `rm_sky_equatorial_to_galactic` | `ricemath.sky.equatorial_to_galactic(right_ascension, declination)` | `right_ascension, declination` | `longitude, latitude` |
| `rm_sky_equatorial_to_horizontal` | `ricemath.sky.equatorial_to_horizontal(hour_angle, declination, latitude)` | `hour_angle, declination, latitude` | `azimuth, altitude` |
| `rm_sky_equinox_solstice` | `ricemath.sky.equinox_solstice(year, k)` | `year, k` | `double (TT Julian days)` |
| `rm_sky_galactic_to_equatorial` | `ricemath.sky.galactic_to_equatorial(longitude, latitude)` | `longitude, latitude` | `right_ascension, declination` |
| `rm_sky_geocentric_observer` | `ricemath.sky.geocentric_observer(latitude, height_m)` | `latitude, height_m` | `rho_sin, rho_cos` |
| `rm_sky_greenwich_apparent_sidereal_time` | `ricemath.sky.greenwich_apparent_sidereal_time(jd_ut1, jd_tt)` | `jd_ut1, jd_tt` | `double in radians` |
| `rm_sky_greenwich_mean_sidereal_time` | `ricemath.sky.greenwich_mean_sidereal_time(jd_ut1)` | `jd_ut1` | `double in radians` |
| `rm_sky_gregorian_easter` | `ricemath.sky.gregorian_easter(year)` | `year` | `month, day` |
| `rm_sky_horizontal_to_equatorial` | `ricemath.sky.horizontal_to_equatorial(azimuth, altitude, latitude)` | `azimuth, altitude, latitude` | `hour_angle, declination` |
| `rm_sky_illuminated_fraction` | `ricemath.sky.illuminated_fraction(phase_angle)` | `phase_angle` | `double in fraction` |
| `rm_sky_jd_from_unix` | `ricemath.sky.jd_from_unix(seconds)` | `seconds` | `double (Julian days)` |
| `rm_sky_julian_day` | `ricemath.sky.julian_day(year, month, day)` | `year, month, day` | `double in Julian days` |
| `rm_sky_lunar_shadow_radii` | `ricemath.sky.lunar_shadow_radii(jd_tt)` | `jd_tt` | `umbra, penumbra` |
| `rm_sky_mean_obliquity` | `ricemath.sky.mean_obliquity(jd_tt)` | `jd_tt` | `double in radians` |
| `rm_sky_moon_horizontal` | `ricemath.sky.moon_horizontal(jd_ut1, delta_t, latitude, longitude, height_m)` | `jd_ut1, delta_t, latitude, longitude, height_m` | `azimuth, altitude` |
| `rm_sky_moon_illumination` | `ricemath.sky.moon_illumination(jd_tt)` | `jd_tt` | `elongation, phase_angle, illuminated_fraction` |
| `rm_sky_moon_position` | `ricemath.sky.moon_position(jd_tt)` | `jd_tt` | `longitude, latitude, distance, parallax, apparent_longitude, right_ascension, declination` |
| `rm_sky_moon_rise_set` | `ricemath.sky.moon_rise_set(jd_ut1_start, delta_t, latitude, longitude)` | `jd_ut1_start, delta_t, latitude, longitude` | `rise, transit, set, has_rise, has_transit, has_set` |
| `rm_sky_moon_topocentric` | `ricemath.sky.moon_topocentric(jd_ut1, delta_t, latitude, longitude, height_m)` | `jd_ut1, delta_t, latitude, longitude, height_m` | `right_ascension, declination` |
| `rm_sky_next_lunar_eclipse` | `ricemath.sky.next_lunar_eclipse(jd_tt)` | `jd_tt` | `kind, jd_tt, separation, umbral_magnitude, penumbral_magnitude` |
| `rm_sky_next_moon_apsis` | `ricemath.sky.next_moon_apsis(jd_tt)` | `jd_tt` | `perigee, jd_tt, distance` |
| `rm_sky_next_moon_node` | `ricemath.sky.next_moon_node(jd_tt)` | `jd_tt` | `ascending, jd_tt` |
| `rm_sky_next_moon_quarter` | `ricemath.sky.next_moon_quarter(jd_tt)` | `jd_tt` | `quarter, jd_tt` |
| `rm_sky_next_solar_eclipse` | `ricemath.sky.next_solar_eclipse(jd_tt)` | `jd_tt` | `kind, jd_tt, axis_distance` |
| `rm_sky_next_solar_longitude` | `ricemath.sky.next_solar_longitude(jd_tt, longitude)` | `jd_tt, longitude` | `double (TT Julian days)` |
| `rm_sky_nutation` | `ricemath.sky.nutation(jd_tt)` | `jd_tt` | `longitude, obliquity` |
| `rm_sky_parallactic_angle` | `ricemath.sky.parallactic_angle(hour_angle, declination, latitude)` | `hour_angle, declination, latitude` | `double in radians` |
| `rm_sky_phase_angle` | `ricemath.sky.phase_angle(elongation, sun_distance_km, moon_distance_km)` | `elongation, sun_distance_km, moon_distance_km` | `double in radians` |
| `rm_sky_precess_equatorial` | `ricemath.sky.precess_equatorial(right_ascension, declination, jd_tt_from, jd_tt_to)` | `right_ascension, declination, jd_tt_from, jd_tt_to` | `right_ascension, declination` |
| `rm_sky_refraction_from_apparent` | `ricemath.sky.refraction_from_apparent(altitude, pressure_hpa, temperature_c)` | `altitude, pressure_hpa, temperature_c` | `double in radians` |
| `rm_sky_refraction_from_true` | `ricemath.sky.refraction_from_true(altitude, pressure_hpa, temperature_c)` | `altitude, pressure_hpa, temperature_c` | `double in radians` |
| `rm_sky_rise_transit_set` | `ricemath.sky.rise_transit_set(jd_ut1_start, delta_t, latitude, longitude, body)` | `jd_ut1_start, delta_t, latitude, longitude, body` | `rise, transit, set, has_rise, has_transit, has_set` |
| `rm_sky_sun_horizontal` | `ricemath.sky.sun_horizontal(jd_ut1, delta_t, latitude, longitude)` | `jd_ut1, delta_t, latitude, longitude` | `azimuth, altitude` |
| `rm_sky_sun_hour_angle` | `ricemath.sky.sun_hour_angle(jd_ut1, delta_t, longitude)` | `jd_ut1, delta_t, longitude` | `double in radians` |
| `rm_sky_sun_position` | `ricemath.sky.sun_position(jd_tt)` | `jd_tt` | `true_longitude, apparent_longitude, distance, right_ascension, declination` |
| `rm_sky_sun_rise_set` | `ricemath.sky.sun_rise_set(jd_ut1_start, delta_t, latitude, longitude)` | `jd_ut1_start, delta_t, latitude, longitude` | `rise, transit, set, has_rise, has_transit, has_set` |
| `rm_sky_topocentric_equatorial` | `ricemath.sky.topocentric_equatorial(right_ascension, declination, distance_km, latitude, height_m, local_sidereal_time)` | `right_ascension, declination, distance_km, latitude, height_m, local_sidereal_time` | `right_ascension, declination` |
| `rm_sky_tt_from_ut1` | `ricemath.sky.tt_from_ut1(jd_ut1, delta_t)` | `jd_ut1, delta_t` | `double in TT Julian days` |
| `rm_sky_twilight` | `ricemath.sky.twilight(jd_ut1_start, delta_t, latitude, longitude, kind)` | `jd_ut1_start, delta_t, latitude, longitude, kind` | `rise, transit, set, has_rise, has_transit, has_set` |
| `rm_sky_unix_from_jd` | `ricemath.sky.unix_from_jd(jd)` | `jd` | `double (Unix seconds)` |
| `rm_sky_ut1_from_tt` | `ricemath.sky.ut1_from_tt(jd_tt, delta_t)` | `jd_tt, delta_t` | `double in UT1 Julian days` |
| `rm_sky_version` | `ricemath.sky.version()` | none | `character vector (version)` |

Quarter codes are 0 new, 1 first quarter, 2 full, 3 last quarter; twilight
`kind` is 0 civil, 1 nautical, 2 astronomical. `equinox_solstice` uses `k`
0 March, 1 June, 2 September, 3 December. Apsis `perigee` and node `ascending`
are 0/1 flags. Lunar eclipse `kind` is 0 penumbral, 1 partial, 2 total;
solar eclipse `kind` is 0 partial, 1 annular, 2 total. Eclipse `jd_tt` is TT,
separation and shadow radii are radians, magnitudes are lunar diameters,
and solar `axis_distance` is in Earth equatorial radii. Galactic and ecliptic
conversions return angles; inverse horizontal conversion returns hour angle.

`rise_transit_set` takes a function handle `body` called with scalar TT days;
it returns three real scalars via
`[right_ascension, declination, standard_altitude] = body(jd_tt)`.
For example, `body = @(jd_tt) deal(0.3, 0.1, -0.01)` describes a fixed body.
Event fields `rise`, `transit`, `set` are UT1 days. Absent events have NaN
times and zero `has_*` flags, and are successful results. Event searches use
hourly samples; two crossings within one hour can be missed.

There are two output forms:

- `out = ricemath.sky.function_name(...)`: a failed C call throws with identifier
  `ricemath:sky:<kind_name>` and the core's error text.
- `[out, err] = ricemath.sky.function_name(...)`: success gives `err = []`;
  a failed C call gives `out = []` and a scalar error struct. No partial
  array result is returned. Processing stops at the first failed element.

The error fields are `status`, `kind_name`, `message`, `code`, `set`, `field`
and `reason`; `code` equals `status`. Optional fields `expected`, `found`,
`index` (uint64), `expected_value`, `found_value` (double) appear only when
the C presence mask sets their bits. The current core sets none of those bits.
C status encodes kind plus 256 times argument position plus one, as described
in the [C error details](c-api.md#status-and-error-details).

Identifiers use the suffixes `invalid_input`, `no_value`, `no_convergence`,
`null_pointer`, `panic`, `unknown_error` (or `unknown` for an unknown kind).
Binding validation errors, including incompatible shapes and invalid types,
still throw `ricemath:sky:invalid_input` in either form. Callback exceptions
throw their original identifier in the one-output form; in the two-output
form the guarded callback's failure is returned through C error detail.

## Bits

The binding adds no astronomy arithmetic. Every scalar numerical result has
the Rust core's double bits through the C ABI, including signed zeros and
absent-event NaNs. The gate replays the native fixture stream and the appended
function stream, checking bits, status codes and detail fields. Broadcasting
only arranges inputs; all transcendental operations remain in Rust `libm`.
This checks the stated models, not accuracy against an independent ephemeris.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the checkout. It checks generated wrappers
with `python3 -I tools/matlab/gen_mex.py --check`, runs `mh_style`, `mh_lint`,
`mh_metric --ci`, and lints the gateway C with GCC warnings as errors,
clang-tidy and cppcheck when those tools are available. It builds the MEX file,
creates the Rust fixture stream and calls `matlab/tests/run_tests.m` in Octave.
The runner executes every `test_*.m` file's `%!test` blocks. Tests cover scalar
bits, shapes, errors, callbacks, every fixture row, documentation and package
installation. The Octave test step must finish in under one minute.

The current gate calls an undefined `have` helper for its optional MATLAB
steps; it can print `GATE GREEN` while skipping those steps. Until the gate
is repaired, run the checks explicitly after the build above:

```sh
mh_style matlab
mh_lint matlab
mh_metric --ci matlab
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-sky-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_SKY_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

The existing assertion at `matlab/tests/test_shapes.m:30` exceeds the
100-character style limit; this document row does not change that file.

MATLAB lint exceptions use only `% mh:ignore_style -- <reason>` or
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` on the smallest item.
Generated files belong to `tools/matlab/gen_mex.py`; do not edit them by hand.
`test_docs.m` compares the following code and output byte for byte and reports
the first differing output line. `test_pkg.m` installs into a temporary prefix
and package list in a fresh Octave process, loads the package without checkout
paths, calls it, uninstalls it and removes temporary folders with `onCleanup`.

## Example

With the checkout paths above, run `matlab/examples/example.m`:

```matlab
% EXAMPLE Compute a date, Sun position, Moon illumination and refraction.
% Copyright (c) 2026 Kevin J. Rice
jd = ricemath.sky.julian_day(2024, 3, 20.5);
sun = ricemath.sky.sun_position(jd);
moon = ricemath.sky.moon_illumination(jd);
correction = ricemath.sky.refraction_from_true(0.1, 1010, 10);
[unused, err] = ricemath.sky.julian_day(2024, 13, 1);
fprintf('Julian day: %.12g\n', jd);
fprintf('Sun right ascension (rad): %.12g\n', sun.right_ascension);
fprintf('Moon illuminated fraction: %.12g\n', moon.illuminated_fraction);
fprintf('Refraction (rad): %.12g\n', correction);
fprintf('Invalid month: %s, status %.12g, field %s\n', err.kind_name, err.status, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
Julian day: 2460390
Sun right ascension (rad): 0.00591911101524
Moon illuminated fraction: 0.806942232874
Refraction (rad): 0.00253344568644
Invalid month: invalid_input, status 513, field month
```
