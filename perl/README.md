# Math::RiceMath::Sky

Math::RiceMath::Sky calculates positions in the sky. It has coordinate
conversions, sidereal time, Sun and Moon positions, rise and set times,
refraction, eclipses and calendar functions. It calls a native C library
with FFI::Platypus.

Planet apsides and transits are in `Math::RiceMath::Sky::PlanetEvents`.

## Install

Get the prebuilt C archive for your system from
<https://github.com/ricemath/ricemath-sky/releases>. Then install the module:

    cpanm Math::RiceMath::Sky

Set `RICEMATH_SKY_LIB` to the path of the C library file. The file is
`libricemath_sky_capi.so` on Linux, `libricemath_sky_capi.dylib` on macOS and
`ricemath_sky_capi.dll` on Windows.

    export RICEMATH_SKY_LIB=/path/to/libricemath_sky_capi.so

## Example

    use strict;
    use warnings;
    use Math::RiceMath::Sky qw(julian_day mean_obliquity);

    my $jd = julian_day( 2000, 1, 1.5 );
    printf "JD %.1f, obliquity %.6f\n", $jd, mean_obliquity($jd);

## Documents

See [docs/perl.md](https://github.com/ricemath/ricemath-sky/blob/HEAD/docs/perl.md).

License: MIT OR Apache-2.0.

## Calendar-day Sun times

`sun_times(year, month, day, utc_offset_hours, latitude_deg, longitude_deg)`
returns sunrise, solar noon, sunset and civil, nautical and astronomical dawn
and dusk for one local calendar day. The UTC offset includes summer time and
must be in [-14, 14] hours. Latitude is in [-90, 90] degrees north; longitude
is in [-180, 180] degrees east. The date must exist and be within the model
range (years 1000 to 3000). UTC approximates UT1; the horizon is flat with
normal refraction.

Event fields are local clock hours from 0 to 24. Each has a matching `has_`
flag; an absent event has flag 0 and value NaN. `day_length` is in hours,
`delta_t` in seconds, and `kind` is 0 for a normal day, 1 for polar day or 2
for polar night. Invalid dates and non-finite or out-of-range inputs report
an input error. Other model errors propagate.
