# Perl

## Status

`Math::RiceMath::Sky` in `perl/` binds all 50 current C calculation functions.
The distribution is not on CPAN. Nothing has been published.

## Why this route

The binding uses FFI::Platypus 2.00 or later to call the shared C library.
It adds no astronomy formulas: the Rust core does the numerical work through
C, with the same result bits. Perl callers receive numbers and hash references,
without managing C pointers or error-detail storage.

## Setup

Perl 5.020 or later and FFI::Platypus are required at runtime. Tests use
Test2::V0; lint checks use perlcritic and perltidy. From the repository root,
with those prerequisites installed:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-sky-capi
perl -Iperl/lib perl/examples/example.pl
```

The binding loads the library on its first numerical call. By default it looks
in this checkout's `target/release/` for `libricemath_sky_capi.so` on Linux or
`libricemath_sky_capi.dylib` on macOS. Set `RICEMATH_SKY_LIB` to the absolute
path of another compatible shared library before calling a function:

```sh
RICEMATH_SKY_LIB=/absolute/path/libricemath_sky_capi.so perl -Iperl/lib perl/examples/example.pl
```

An explicit path overrides the default; an invalid path raises
`Math::RiceMath::Sky::Error::LibraryNotFound`. The current loader has no Windows
DLL default. `-Iperl/lib` selects the source package, independently of the C
library path. To prepare the Perl distribution locally:

```sh
cd perl
perl Makefile.PL
make distcheck
make dist
```

The tarball contains the Perl binding, tests and example; it does not bundle
the C library or the repository-level documentation and oracle data. Run the
full validation from a checkout with its built library and generated replay
results, using the gate below.

## API

Import only the functions you use, for example
`use Math::RiceMath::Sky qw(julian_day sun_position);`. Nothing is exported by
default; all names below are in `@Math::RiceMath::Sky::EXPORT_OK`.
Arguments are positional and listed in order. Results are Perl numbers or
plain hash references, with the keys described below. Each call requires the
exact argument count. The package version is `$Math::RiceMath::Sky::VERSION`.

Angles are radians; longitude is positive east. Right ascension, azimuth
(from north towards east) and sidereal time lie in `[0, 2*pi)`.
`jd_tt` and `jd_ut1` are Julian days in TT and UT1, respectively, not UTC;
`delta_t` is TT minus UT1 in seconds. Dates use the proleptic Gregorian
calendar with astronomical year numbering (year zero exists). See the
[C API](c-api.md) and [function guides](guide/index.md) for input domains and
model limits. Numerical inputs must be finite and within the core domains;
FFI conversion is not a replacement for input validation by the caller.

| Function | Arguments in order | Result |
|---|---|---|
| `julian_day` | year, month, fractional day | Julian day |
| `calendar_date` | jd | CalendarDate |
| `delta_t` | decimal year | seconds |
| `tt_from_ut1` | jd_ut1, delta_t | TT Julian day |
| `ut1_from_tt` | jd_tt, delta_t | UT1 Julian day |
| `day_of_week` | jd | integer, Sunday = 0 through Saturday = 6 |
| `day_of_year` | year, month, integer day | integer, 1 through 366 |
| `gregorian_easter` | year (1583–9999) | MonthDay |
| `jd_from_unix` | seconds (Unix, excluding leap seconds) | Julian day |
| `unix_from_jd` | jd | Unix seconds |
| `mean_obliquity` | jd_tt | radians |
| `nutation` | jd_tt | Nutation |
| `ecliptic_to_equatorial` | longitude, latitude, obliquity | Equatorial |
| `equatorial_to_ecliptic` | right_ascension, declination, obliquity | Ecliptic |
| `equatorial_to_horizontal` | hour_angle, declination, latitude | Horizontal |
| `horizontal_to_equatorial` | azimuth, altitude, latitude | HourAngleDeclination |
| `parallactic_angle` | hour_angle, declination, latitude | radians |
| `greenwich_mean_sidereal_time` | jd_ut1 | radians |
| `greenwich_apparent_sidereal_time` | jd_ut1, jd_tt | radians |
| `angular_separation` | ra1, dec1, ra2, dec2 | radians |
| `precess_equatorial` | right_ascension, declination, jd_tt_from, jd_tt_to | Equatorial |
| `equatorial_to_galactic` | right_ascension, declination | Galactic |
| `galactic_to_equatorial` | longitude, latitude | Equatorial |
| `sun_position` | jd_tt | SunPosition |
| `equation_of_time` | jd_tt | radians, apparent minus mean solar time |
| `sun_hour_angle` | jd_ut1, delta_t, longitude | radians, westward in [0, 2*pi) |
| `sun_horizontal` | jd_ut1, delta_t, latitude, longitude | Horizontal, no refraction |
| `moon_position` | jd_tt | MoonPosition |
| `moon_topocentric` | jd_ut1, delta_t, latitude, longitude, height_m | Equatorial |
| `moon_horizontal` | jd_ut1, delta_t, latitude, longitude, height_m | Horizontal, no refraction |
| `geocentric_observer` | latitude, height_m | Observer |
| `topocentric_equatorial` | right_ascension, declination, distance_km, latitude, height_m, local_sidereal_time | Equatorial |
| `refraction_from_apparent` | altitude, pressure_hpa, temperature_c | radians, subtract from apparent altitude |
| `refraction_from_true` | altitude, pressure_hpa, temperature_c | radians, add to true altitude |
| `phase_angle` | elongation, sun_distance_km, moon_distance_km | radians |
| `illuminated_fraction` | phase_angle | fraction, 0 through 1 |
| `bright_limb_angle` | sun_right_ascension, sun_declination, moon_right_ascension, moon_declination | radians |
| `rise_transit_set` | jd_ut1_start, delta_t, latitude, longitude, body | DayEvents |
| `sun_rise_set` | jd_ut1_start, delta_t, latitude, longitude | DayEvents |
| `moon_rise_set` | jd_ut1_start, delta_t, latitude, longitude | DayEvents |
| `twilight` | jd_ut1_start, delta_t, latitude, longitude, kind | DayEvents |
| `moon_illumination` | jd_tt | MoonIllumination |
| `next_moon_quarter` | jd_tt | MoonQuarter |
| `next_moon_apsis` | jd_tt | MoonApsis |
| `next_moon_node` | jd_tt | MoonNode |
| `lunar_shadow_radii` | jd_tt | ShadowRadii |
| `next_lunar_eclipse` | jd_tt | LunarEclipse |
| `next_solar_eclipse` | jd_tt | SolarEclipse |
| `next_solar_longitude` | jd_tt, longitude | TT Julian day |
| `equinox_solstice` | year, k (0 March, 1 June, 2 September, 3 December) | TT Julian day |

The result names in the table describe hashes, not public Perl classes:

| Result | Hash keys and units |
|---|---|
| CalendarDate | `year`, `month`, `day` (fractional day of month) |
| MonthDay | `month`, `day` (integers) |
| Nutation | `longitude`, `obliquity` (rad) |
| Equatorial | `right_ascension`, `declination` (rad) |
| Ecliptic, Galactic | `longitude`, `latitude` (rad) |
| Horizontal | `azimuth`, `altitude` (rad) |
| HourAngleDeclination | `hour_angle`, `declination` (rad) |
| Observer | `rho_sin`, `rho_cos` (Earth equatorial radii) |
| SunPosition | `true_longitude`, `apparent_longitude`, `right_ascension`, `declination` (rad), `distance` (au) |
| MoonPosition | `longitude`, `latitude`, `parallax`, `apparent_longitude`, `right_ascension`, `declination` (rad), `distance` (km) |
| DayEvents | `rise`, `transit`, `set` (UT1 days), `has_rise`, `has_transit`, `has_set` (0/1 flags) |
| MoonIllumination | `elongation`, `phase_angle` (rad), `illuminated_fraction` (dimensionless) |
| MoonQuarter | `quarter` (0 new, 1 first quarter, 2 full, 3 last quarter), `jd_tt` (TT days) |
| MoonApsis | `perigee` (0/1 flag), `jd_tt` (TT days), `distance` (km) |
| MoonNode | `ascending` (0/1 flag), `jd_tt` (TT days) |
| ShadowRadii | `umbra`, `penumbra` (rad) |
| LunarEclipse | `kind` (0 penumbral, 1 partial, 2 total), `jd_tt` (TT days), `separation` (rad), `umbral_magnitude`, `penumbral_magnitude` (lunar diameters) |
| SolarEclipse | `kind` (0 partial, 1 annular, 2 total), `jd_tt` (TT days), `axis_distance` (Earth equatorial radii) |

`height_m` is ellipsoid height in metres; distances named `*_km` are kilometres,
pressure is hPa and temperature is degrees Celsius. Twilight `kind` is an
integer: 0 civil (-6 degrees), 1 nautical (-12), 2 astronomical (-18).

For DayEvents, check `has_rise`, `has_transit` and `has_set` before using the
corresponding time. An absent event is a successful result with flag 0 and NaN
time, including polar day or night. Searches sample hourly over one UT1 day;
two crossings within one hour may be missed. Supply measured delta T when
available; `delta_t` provides a fixed estimate.

The `body` argument of `rise_transit_set` is a code reference that receives a
TT Julian day and returns a three-element list
`(right_ascension, declination, standard_altitude)`, all in radians. A callback
exception is caught and rethrown unchanged after the C call. A malformed list
fails the search. No callback pointers or error state are retained after a call.

## Errors

A failed C call throws an object derived from `Math::RiceMath::Sky::Error`.
Catch it with `eval`, save `$@` immediately, and check `ref` and `->isa` as in
the example. Subclasses, under `Math::RiceMath::Sky::Error::`, are
`InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic`,
`UnknownError` and `LibraryNotFound`. Wrong argument counts and a non-code
`body` produce ordinary Perl exceptions instead.

Error methods include `status` (the C code), `kind`, `kind_name`, `position`
(zero-based C argument position or undef), `field` (core input name), `reason`
and `message`. Objects stringify to the message. `expected`, `found`, `index`,
`expected_value` and `found_value` return undef unless their presence bit is
set; current core errors provide no optional numeric values. Loader errors
have a `kind_name` and `reason`, without a C status or position. Details are
per call; the library has no global last-error state.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the checkout. It must exit zero with final
line `GATE GREEN`. The Perl steps are:

- `perl -Iperl/lib -c` for every `.pm`, `.t`, `.pl` and `Makefile.PL`;
  `podchecker -warnings -warnings` for module POD.
- `perlcritic --profile perl/.perlcriticrc --severity 3` over those Perl files.
  Any justified exception uses `## no critic (Policy::Name) -- reason` on
  the smallest applicable item.
- `perltidy --profile=perl/.perltidyrc -st` for each Perl file; its output
  must equal the file.
- Build the release C library and generate native replay results with
  `cargo run --offline --locked -j 2 --quiet -p ricemath-sky-wasm --example fixture_results`.
- With `RICEMATH_SKY_LIB` and `RICEMATH_SKY_RESULTS` set to those absolute
  paths, run `prove -I perl/lib -r perl/t`.

`perl/t/20-docs.t` checks every exported function name in this API table,
the example's source and its output, with numbered output-line assertions.
`perl/t/21-dist.t` copies only MANIFEST entries to a temporary directory
outside the checkout, then runs `perl Makefile.PL`, `make distcheck` and
`make dist`. It checks that the example and documentation tests are included
and a nonempty tarball is made. It skips with a reason if make is absent;
temporary packaging files are removed automatically.

## Example

Run `perl -Iperl/lib perl/examples/example.pl` from the repository root.
This uses a supplied delta T of 69 seconds and prints fixed decimal precision.
The following block is checked byte for byte against the script:

```perl
package main;

use strict;
use warnings;
use Carp                qw(croak);
use Math::RiceMath::Sky qw(julian_day mean_obliquity sun_position moon_illumination sun_rise_set);

my $jd = julian_day( 2024, 3, 20.0 );
printf "UT1 start: %.1f\n",                      $jd;
printf "Mean obliquity at TT start: %.6f rad\n", mean_obliquity( $jd + 69.0 / 86400 );
my $sun = sun_position( $jd + 69.0 / 86400 );
printf "Sun distance: %.6f au\n", $sun->{distance};
my $moon = moon_illumination( $jd + 69.0 / 86400 );
printf "Moon illuminated fraction: %.6f\n", $moon->{illuminated_fraction};
my $events = sun_rise_set( $jd, 69.0, 0.9, 0.0 );

if ( $events->{has_rise} ) {
    printf "Sunrise: %.6f UT1 JD\n", $events->{rise};
}
else {
    print "Sunrise: absent\n";
}

my $ok = eval { julian_day( 2024, 13, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Sky::Error::InvalidInput') ) {
        printf "Caught %s: %s at argument %d\n", $error->kind_name, $error->field, $error->position;
    }
    else {
        croak $error;
    }
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
UT1 start: 2460389.5
Mean obliquity at TT start: 0.409038 rad
Sun distance: 0.995848 au
Moon illuminated fraction: 0.767678
Sunrise: 2460389.751237 UT1 JD
Caught invalid_input: month at argument 1
```
