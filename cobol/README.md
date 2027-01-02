# ricemath sky, for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sky/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sky/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sky/blob/main/vb/README.md)

`ricemath-sky` is a library of astronomy math. You give it a date, a place on Earth, or the position of a star. It gives you back an answer that you can use in your own program. It can tell you when the Sun rises, how full the Moon is, and where the Sun and Moon are.

The library reads no data file and needs no network. It is a model of the sky, not a perfect copy. The Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds.

COBOL programs use the C library of `ricemath-sky` with `CALL`. You need GnuCOBOL 3 or later.

## Install

1. Get the source folder of the library.
2. Build the C library. You need Rust for this step:

```sh
cargo build --release -p ricemath-sky-capi
```

3. Compile your program with the copybooks in `cobol/copy` and link the library:

```sh
cobc -x -free -fstatic-call -I cobol/copy -o example cobol/examples/example.cob \
    target/release/libricemath_sky_capi.a -ldl -lpthread -lm
./example
```

`-fstatic-call` puts the library inside your program. You can use the shared library in its place: replace the `.a` file with `-L target/release -lricemath_sky_capi`, and set `LD_LIBRARY_PATH` to `target/release` when you run the program.

## Example

```cobol
      *> Sunrise and sunset in Denver, and how to read an error.
identification division.
program-id. example.
data division.
working-storage section.
copy "rmsky-constants.cpy".
copy "rmsky-types.cpy".
01 st usage binary-long.
01 i-year usage binary-long signed value 2026.
01 i-month usage binary-long unsigned value 12.
01 day-of-month usage comp-2 value 17.
01 jd usage comp-2.
01 delta-t usage comp-2.
01 mid-year usage comp-2 value 2026.96.
*> Radians in one degree.
01 one-degree usage comp-2 value 0.0174532925199433.
01 latitude usage comp-2.
01 longitude usage comp-2.
01 event-jd usage comp-2.
01 minutes-of-day pic 9(5).
01 hh pic 99.
01 mm pic 99.
01 label-text pic x(8).
01 field-name pic x(32).
01 code-out pic 9(5).
procedure division.
main-line.
    call "rm_sky_julian_day" using by value i-year i-month day-of-month
        by reference jd rm-sky-error-detail returning st
    perform stop-on-error
    call "rm_sky_delta_t" using by value mid-year
        by reference delta-t rm-sky-error-detail returning st
    perform stop-on-error
    move 39.7392 to latitude
    multiply one-degree by latitude
    move -104.9903 to longitude
    multiply one-degree by longitude
    call "rm_sky_sun_rise_set" using by value jd by value delta-t
        by value latitude by value longitude
        by reference rm-sky-day-events rm-sky-error-detail returning st
    perform stop-on-error
    display "Denver, 2026-12-17, times in UT"
    if day-events-has-rise = 1
        move "Sunrise" to label-text
        move day-events-rise to event-jd
        perform show-time
    end-if
    if day-events-has-set = 1
        move "Sunset" to label-text
        move day-events-set to event-jd
        perform show-time
    end-if

    move 2 to latitude
    call "rm_sky_sun_rise_set" using by value jd by value delta-t
        by value latitude by value longitude
        by reference rm-sky-day-events rm-sky-error-detail returning st
    if st not = RM-SKY-OK
        move spaces to field-name
        unstring error-detail-field delimited by x"00" into field-name
        compute code-out = function mod(st, 256)
        display "Error kind " code-out ", input " function trim(field-name)
    end-if
    move 0 to return-code
    stop run.

show-time.
    compute minutes-of-day rounded = (event-jd - jd) * 1440
    divide minutes-of-day by 60 giving hh remainder mm
    display function trim(label-text) " " hh ":" mm.

stop-on-error.
    if st not = RM-SKY-OK
        display "error " st
        move 1 to return-code
        stop run
    end-if.
end program example.
```

It prints:

<!-- expected output of cobol/examples/example.cob -->
```text
Denver, 2026-12-17, times in UT
Sunrise 14:15
Sunset 23:37
Error kind 00001, input latitude
```

## How to call a function

- `rmsky-constants.cpy` has the status codes and constants, for example `RM-SKY-OK`.
- `rmsky-types.cpy` has one record for each C struct. `rm_sky_day_events` is `rm-sky-day-events`, and its `has_rise` is `day-events-has-rise`. The records hold the same padding as C.
- A C `double` is `COMP-2`. A `float` is `COMP-1` (no function uses one today). An `int32_t` is `BINARY-LONG`. A `uint32_t` is `BINARY-LONG UNSIGNED`.
- Give number inputs `BY VALUE`. Give results and the error record `BY REFERENCE`.
- Angles are in radians. Times are Julian days.
- Take care with `COMPUTE` and `COMP-2`. In GnuCOBOL 3.2, an expression with long decimal numbers, such as `39.7392 * 3.14159265358979 / 180`, can give a wrong value. Change degrees to radians with `MOVE` and `MULTIPLY`, as in the example.
- In the lists below, `st` is a `BINARY-LONG` that you declare.

## How to read an error

Each function returns a status. `RM-SKY-OK` (0) means success. Any other value is an error. The program does not stop, and the results are not written.

`FUNCTION MOD(st, 256)` gives the kind of the error: 1 invalid input, 2 no value, 3 no convergence, 4 null pointer, 5 internal fault, 6 unknown error. In `rm-sky-error-detail`, `error-detail-field` is the name of the wrong input and `error-detail-reason` is a short text. Both end at the first `X"00"` byte. You can give `OMITTED` in place of the error record.

## Batch calls

Five functions have a batch call that works on a whole table in one C call:
`rm_sky_mean_obliquity_batch`, `rm_sky_greenwich_mean_sidereal_time_batch`,
`rm_sky_illuminated_fraction_batch`, `rm_sky_tt_from_ut1_batch` and `rm_sky_ut1_from_tt_batch`.
Declare each table as a group with `COMP-2 OCCURS n`. Give each table `BY REFERENCE`, followed by its
length `BY VALUE` as a `BINARY-DOUBLE UNSIGNED`. The output table has the length of the input tables.

```cobol
CALL "rm_sky_tt_from_ut1_batch" USING
    BY REFERENCE jd-table BY VALUE count-c
    BY REFERENCE delta-table BY VALUE count-c
    BY REFERENCE out-table BY VALUE count-c
    BY REFERENCE rm-sky-error-detail
    RETURNING st
```

An element with an invalid input is NaN in the output table; the other elements are still computed.
The status is not `RM-SKY-OK` and `error-detail-index` is the position of the first invalid element,
counted from 0. A length of 0 is valid. The test `cobol/tests/batch_test.cob` compares the bits of each
result with the scalar call for lengths 0, 1, 64 and 65 and for one invalid element.

## Functions that need your own program

Some C functions ask you for a function of your own. Write it as a COBOL program. Then `SET my-pointer TO ENTRY "my-program"` and give `my-pointer` `BY VALUE`. The `ctx` pointer is given back to your program unchanged. Your program ends with `MOVE 0 TO RETURN-CODE`; another number reports a failure.

Every function of the C library can be called from COBOL. There is no function that cannot be called this way.

| Function | Your program is declared with |
|---|---|
| `rm_sky_rise_transit_set` | `USING ctx BY VALUE jd BY REFERENCE rm-sky-body-state` |
| `rm_sky_next_apsis_search` | `USING BY VALUE ctx BY VALUE jd BY REFERENCE distance` |
| `rm_sky_planet_transit_search` (two programs) | `USING BY VALUE ctx BY VALUE jd BY REFERENCE rm-sky-sky-position` |

In the first row, `ctx` in the `LINKAGE SECTION` is your own record. In the other rows it is `USAGE POINTER`. See `cobol/tests/callbacks.cob` for four complete programs.

Important: if your program has a `CALL` inside, that `CALL` must pass at least three items. Repeat the last item if you need to. With fewer items, GnuCOBOL 3 loses the result pointer the next time your program runs, and the program stops.

GnuCOBOL may warn that `BY VALUE` parameters are "unfinished". The programs here work with GnuCOBOL 3.2.

## Functions

### `sun_times`

Returns sunrise, noon, sunset and three dawn/dusk pairs for a local clock date.
The date is Gregorian; year, month and day are signed `BINARY-LONG` values.
The UTC offset includes summer time and is in [-14, 14] hours. Latitude is in
[-90, 90] degrees north and longitude in [-180, 180] degrees east.
Invalid dates and out-of-range or nonfinite inputs return an invalid-input error.
The result is `rm-sky-sun-times-values` from `rmsky-types.cpy`.
Its nine times are local hours; each `sun-times-has-...` flag is 1 when present
and 0 when absent (the corresponding numeric field is zero).
`sun-times-day-length` is hours, `sun-times-kind` is 0 normal, 1 polar day or
2 polar night, and `sun-times-delta-t` is seconds.

```cobol
CALL "rm_sky_sun_times" USING
    BY VALUE year month day
        utc-offset-hours latitude-deg longitude-deg
    BY REFERENCE rm-sky-sun-times-values rm-sky-error-detail
    RETURNING st
```


### `julian_day`

**In plain words:** Turns a calendar date into a Julian day number. You need it when you want to do math with dates. Use it first, before most other functions.

**Inputs:**
- `year`: whole number, from -9999 to 9999. Year 0 is 1 BC.
- `month`: whole number, from 1 to 12.
- `day`: day of the month, with the fraction of the day after the decimal point (0.5 is noon). From 1 up to, but not including, the number of days in the month plus 1.

**Result:** the Julian day, as a number of days. It has the same time scale as the date that you gave.

**It fails when:** the year is outside -9999 to 9999, the month is outside 1 to 12, or the day is not a number or is outside the days of that month.

**COBOL:**

```cobol
CALL "rm_sky_julian_day" USING
    BY VALUE year (BINARY-LONG)
        month (BINARY-LONG UNSIGNED)
        day (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `calendar_date`

**In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

**Inputs:**
- `jd`: Julian day, in days. It must give a year from -9999 to 9999.

**Result:** a `CalendarDate` with `year`, `month` and `day`. The day has the fraction of the day.

**It fails when:** `jd` is not a number, or it is outside the years -9999 to 9999.

**COBOL:**

```cobol
CALL "rm_sky_calendar_date" USING
    BY VALUE jd (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `delta_t`

**In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

**Inputs:**
- `year`: year with a fraction (2026.5 is the middle of 2026). From -9999 to 9999.

**Result:** Delta T, in seconds (TT minus UT1).

**It fails when:** `year` is not a number, or it is outside -9999 to 9999.

**COBOL:**

```cobol
CALL "rm_sky_delta_t" USING
    BY VALUE year (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `tt_from_ut1`

**In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.

**Result:** the Julian day in TT, in days.

**It fails when:** `jd_ut1` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size.

**COBOL:**

```cobol
CALL "rm_sky_tt_from_ut1" USING
    BY VALUE jd-ut1 (COMP-2)
        delta-t (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `ut1_from_tt`

**In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

**Inputs:**
- `jd_tt`: Julian day in TT, in days.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.

**Result:** the Julian day in UT1, in days.

**It fails when:** `jd_tt` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size.

**COBOL:**

```cobol
CALL "rm_sky_ut1_from_tt" USING
    BY VALUE jd-tt (COMP-2)
        delta-t (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `mean_obliquity`

**In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** the mean tilt of the axis, in radians. It is about 0.409 radians.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**COBOL:**

```cobol
CALL "rm_sky_mean_obliquity" USING
    BY VALUE jd-tt (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `nutation`

**In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `Nutation` with `longitude` and `obliquity`, both small angles in radians.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**COBOL:**

```cobol
CALL "rm_sky_nutation" USING
    BY VALUE jd-tt (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `ecliptic_to_equatorial`

**In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

**Inputs:**
- `longitude`: ecliptic longitude, in radians. Any finite number.
- `latitude`: ecliptic latitude, in radians. From -pi/2 to pi/2.
- `obliquity`: tilt of the axis, in radians. From -pi/2 to pi/2. Use `mean_obliquity`.

**Result:** an `Equatorial` with `right_ascension` (0 up to 2 pi) and `declination`, in radians.

**It fails when:** an input is not a number, `latitude` is outside -pi/2 to pi/2, or `obliquity` is outside -pi/2 to pi/2.

**COBOL:**

```cobol
CALL "rm_sky_ecliptic_to_equatorial" USING
    BY VALUE longitude (COMP-2)
        latitude (COMP-2)
        obliquity (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `equatorial_to_horizontal`

**In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

**Inputs:**
- `hour_angle`: hour angle of the body, in radians. Any finite number.
- `declination`: declination of the body, in radians. From -pi/2 to pi/2.
- `latitude`: latitude of the observer, in radians. From -pi/2 to pi/2.

**Result:** a `Horizontal` with `azimuth` (0 up to 2 pi, from the north to the east) and `altitude`, in radians.

**It fails when:** an input is not a number, or `declination` or `latitude` is outside -pi/2 to pi/2.

**COBOL:**

```cobol
CALL "rm_sky_equatorial_to_horizontal" USING
    BY VALUE hour-angle (COMP-2)
        declination (COMP-2)
        latitude (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `greenwich_mean_sidereal_time`

**In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days. Within 365250 days of J2000.0.

**Result:** the mean sidereal time at Greenwich, in radians, from 0 up to 2 pi.

**It fails when:** `jd_ut1` is not a number, or it is more than 365250 days from J2000.0.

**COBOL:**

```cobol
CALL "rm_sky_greenwich_mean_sidereal_time" USING
    BY VALUE jd-ut1 (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `greenwich_apparent_sidereal_time`

**In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days. Within 365250 days of J2000.0.
- `jd_tt`: the same instant in TT, in days. Within 365250 days of J2000.0.

**Result:** the apparent sidereal time at Greenwich, in radians, from 0 up to 2 pi.

**It fails when:** `jd_ut1` or `jd_tt` is not a number, or is more than 365250 days from J2000.0.

**COBOL:**

```cobol
CALL "rm_sky_greenwich_apparent_sidereal_time" USING
    BY VALUE jd-ut1 (COMP-2)
        jd-tt (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `angular_separation`

**In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

**Inputs:**
- `ra1`, `ra2`: right ascensions of the two points, in radians. Any finite number.
- `dec1`, `dec2`: declinations of the two points, in radians. From -pi/2 to pi/2.

**Result:** the angle between the two points, in radians, from 0 to pi.

**It fails when:** an input is not a number, or a declination is outside -pi/2 to pi/2.

**COBOL:**

```cobol
CALL "rm_sky_angular_separation" USING
    BY VALUE ra1 (COMP-2)
        dec1 (COMP-2)
        ra2 (COMP-2)
        dec2 (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `sun_position`

**In plain words:** Tells you where the Sun is on the sky at a given time. You need it for sunrise, shadows and solar panels.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `SunPosition` with `true_longitude`, `apparent_longitude`, `distance` (in astronomical units), `right_ascension` and `declination`. Angles are in radians. The error is about 0.01 degree.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**COBOL:**

```cobol
CALL "rm_sky_sun_position" USING
    BY VALUE jd-tt (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `moon_position`

**In plain words:** Tells you where the Moon is on the sky at a given time, and how far away it is. You need it for moonrise, eclipses and tides.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `MoonPosition` with ecliptic `longitude`, `latitude` and `apparent_longitude`, `right_ascension`, `declination`, `parallax` (all in radians) and `distance` (in kilometres). The error is about 10 arcseconds.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**COBOL:**

```cobol
CALL "rm_sky_moon_position" USING
    BY VALUE jd-tt (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `geocentric_observer`

**In plain words:** Tells you where an observer stands, as seen from the centre of the Earth. The Earth is a little flat, so this takes more than the latitude. You need it before `topocentric_equatorial`.

**Inputs:**
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `height_m`: height above sea level, in metres. From -10000 to 100000.

**Result:** an `ObserverPosition` with `rho_sin` and `rho_cos`. They are lengths in units of the equatorial radius of the Earth.

**It fails when:** an input is not a number, `latitude` is outside -pi/2 to pi/2, or `height_m` is outside -10000 to 100000.

**COBOL:**

```cobol
CALL "rm_sky_geocentric_observer" USING
    BY VALUE latitude (COMP-2)
        height-m (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `topocentric_equatorial`

**In plain words:** Tells you where a near body, such as the Moon, appears from your place, and not from the centre of the Earth. You need it when a body is close enough that your position matters.

**Inputs:**
- `right_ascension`: right ascension seen from the centre of the Earth, in radians.
- `declination`: declination seen from the centre of the Earth, in radians. From -pi/2 to pi/2.
- `distance_km`: distance of the body, in kilometres. It must be above 0.
- `latitude`: geodetic latitude of the observer, in radians. From -pi/2 to pi/2.
- `height_m`: height of the observer, in metres. From -10000 to 100000.
- `local_sidereal_time`: sidereal time at the observer, in radians.

**Result:** an `Equatorial` with the new `right_ascension` and `declination`, in radians.

**It fails when:** an input is not a number or is outside its range. The error names the first input that fails.

**COBOL:**

```cobol
CALL "rm_sky_topocentric_equatorial" USING
    BY VALUE right-ascension (COMP-2)
        declination (COMP-2)
        distance-km (COMP-2)
        latitude (COMP-2)
        height-m (COMP-2)
        local-sidereal-time (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `refraction_from_apparent`

**In plain words:** Tells you how much the air lifts a body that you see at a given height. Use it to find the true height from the height that you see.

**Inputs:**
- `altitude`: the height that you see above the horizon, in radians. From -2 degrees to pi/2.
- `pressure_hpa`: air pressure, in hectopascals. Zero or more.
- `temperature_c`: air temperature, in degrees Celsius. Above -273.

**Result:** the lift by the air, in radians.

**It fails when:** an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273.

**COBOL:**

```cobol
CALL "rm_sky_refraction_from_apparent" USING
    BY VALUE altitude (COMP-2)
        pressure-hpa (COMP-2)
        temperature-c (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `refraction_from_true`

**In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

**Inputs:**
- `altitude`: the true height above the horizon, in radians. From -2 degrees to pi/2.
- `pressure_hpa`: air pressure, in hectopascals. Zero or more.
- `temperature_c`: air temperature, in degrees Celsius. Above -273.

**Result:** the lift by the air, in radians.

**It fails when:** an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273.

**COBOL:**

```cobol
CALL "rm_sky_refraction_from_true" USING
    BY VALUE altitude (COMP-2)
        pressure-hpa (COMP-2)
        temperature-c (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rise_transit_set`

**In plain words:** Finds when any body rises, crosses the meridian and sets in one day at one place. You need it for a body that the library has no ready function for. You give the body as a small function.

**Inputs:**
- `jd_ut1_start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `longitude`: longitude, in radians. East is positive. At most 2 pi in size.
- `body`: a function that gives a `BodyState` (right ascension, declination and the standard altitude of the event) for a TT time.

**Result:** a `DayEvents` with `rise`, `transit` and `set`. Each is a time or `None` when the event does not happen that day. `None` is not an error.

**It fails when:** an input is not a number or is outside its range. It also fails when `body` gives a value that is not finite or a declination above pi/2 in size, or when `body` itself fails.

**COBOL:**

```cobol
CALL "rm_sky_rise_transit_set" USING
    BY VALUE jd-ut1-start (COMP-2)
        delta-t (COMP-2)
        latitude (COMP-2)
        longitude (COMP-2)
        body (PROCEDURE-POINTER)
    BY REFERENCE ctx out detail
    RETURNING st
```

### `sun_rise_set`

**In plain words:** Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place.

**Inputs:**
- `jd_ut1_start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `longitude`: longitude, in radians. East is positive. At most 2 pi in size.

**Result:** a `DayEvents` with `rise`, `transit` and `set` as UT1 Julian days. Near the poles, in polar day or night, `rise` and `set` can be `None`.

**It fails when:** an input is not a number or is outside its range, or the Sun position has no value.

**COBOL:**

```cobol
CALL "rm_sky_sun_rise_set" USING
    BY VALUE jd-ut1-start (COMP-2)
        delta-t (COMP-2)
        latitude (COMP-2)
        longitude (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `twilight`

**In plain words:** Tells you when the sky becomes light in the morning and dark in the evening. You choose how dark: civil, nautical or astronomical.

**Inputs:**
- `jd_ut1_start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `longitude`: longitude, in radians. East is positive. At most 2 pi in size.
- `kind`: `Civil` (Sun 6 degrees below the horizon), `Nautical` (12 degrees) or `Astronomical` (18 degrees).

**Result:** a `DayEvents`. `rise` is dawn, `transit` is solar noon and `set` is dusk. A missing event is `None`.

**It fails when:** an input is not a number or is outside its range, or the Sun position has no value.

**COBOL:**

```cobol
CALL "rm_sky_twilight" USING
    BY VALUE jd-ut1-start (COMP-2)
        delta-t (COMP-2)
        latitude (COMP-2)
        longitude (COMP-2)
        kind (BINARY-LONG)
    BY REFERENCE out detail
    RETURNING st
```

### `moon_rise_set`

**In plain words:** Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. The Moon can rise late, so a day can have no moonrise.

**Inputs:**
- `jd_ut1_start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `longitude`: longitude, in radians. East is positive. At most 2 pi in size.

**Result:** a `DayEvents` with `rise`, `transit` and `set`. A missing event is `None`.

**It fails when:** an input is not a number or is outside its range, or the Moon state is not finite.

**COBOL:**

```cobol
CALL "rm_sky_moon_rise_set" USING
    BY VALUE jd-ut1-start (COMP-2)
        delta-t (COMP-2)
        latitude (COMP-2)
        longitude (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `phase_angle`

**In plain words:** Tells you the angle Sun-Moon-Earth, seen from the Moon. It is small when the Moon looks full and large when it looks new.

**Inputs:**
- `elongation`: angle between the Sun and the Moon in the sky, in radians. From 0 to pi.
- `sun_distance_km`: distance from the Earth to the Sun, in kilometres. Above 0.
- `moon_distance_km`: distance from the Earth to the Moon, in kilometres. Above 0.

**Result:** the phase angle, in radians, from 0 to pi.

**It fails when:** an input is not a number, `elongation` is outside 0 to pi, or a distance is not above 0.

**COBOL:**

```cobol
CALL "rm_sky_phase_angle" USING
    BY VALUE elongation (COMP-2)
        sun-distance-km (COMP-2)
        moon-distance-km (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `illuminated_fraction`

**In plain words:** Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). You need it to draw the Moon or to say how bright the night is.

**Inputs:**
- `phase_angle`: phase angle, in radians. From 0 to pi.

**Result:** the lit fraction, from 0 to 1.

**It fails when:** `phase_angle` is not a number, or it is outside 0 to pi.

**COBOL:**

```cobol
CALL "rm_sky_illuminated_fraction" USING
    BY VALUE phase-angle (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `bright_limb_angle`

**In plain words:** Tells you which way the lit edge of the Moon points in the sky. You need it to draw the Moon with the right tilt.

**Inputs:**
- `sun_right_ascension`: right ascension of the Sun, in radians.
- `sun_declination`: declination of the Sun, in radians. From -pi/2 to pi/2.
- `moon_right_ascension`: right ascension of the Moon, in radians.
- `moon_declination`: declination of the Moon, in radians. From -pi/2 to pi/2.

**Result:** the angle of the lit edge, in radians. It is measured from the north point of the Moon to the east.

**It fails when:** an input is not a number, or a declination is outside -pi/2 to pi/2.

**COBOL:**

```cobol
CALL "rm_sky_bright_limb_angle" USING
    BY VALUE sun-right-ascension (COMP-2)
        sun-declination (COMP-2)
        moon-right-ascension (COMP-2)
        moon-declination (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `moon_illumination`

**In plain words:** Tells you how lit the Moon is at a given time. It gives the elongation, the phase angle and the lit fraction in one call.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `MoonIllumination` with `elongation`, `phase_angle` (both in radians) and `illuminated_fraction` (from 0 to 1).

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**COBOL:**

```cobol
CALL "rm_sky_moon_illumination" USING
    BY VALUE jd-tt (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `next_moon_quarter`

**In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0. The search needs up to ten more days inside that range.

**Result:** a `MoonQuarter` with `quarter` (`New`, `FirstQuarter`, `Full` or `LastQuarter`) and `jd_tt`, the time of the event in TT.

**It fails when:** `jd_tt` is not a number, the search leaves the range, or the search finds no quarter in ten days.

**COBOL:**

```cobol
CALL "rm_sky_next_moon_quarter" USING
    BY VALUE jd-tt (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

## More functions

These are also in the C library. Their inputs and results are in [the C page](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) and in the header `capi/include/ricemath_sky.h`.

### `rm_sky_next_apsis_kepler`

**COBOL:**

```cobol
CALL "rm_sky_next_apsis_kepler" USING
    BY VALUE jd-tt (COMP-2)
        apsis (BINARY-LONG)
        epoch-jd-tt (COMP-2)
        mean-anomaly (COMP-2)
        mean-motion (COMP-2)
        semi-major-axis (COMP-2)
        eccentricity (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_next_apsis_search`

**COBOL:**

```cobol
CALL "rm_sky_next_apsis_search" USING
    BY VALUE jd-tt (COMP-2)
        apsis (BINARY-LONG)
        step-days (COMP-2)
        distance (PROCEDURE-POINTER)
    BY REFERENCE ctx out detail
    RETURNING st
```

### `rm_sky_planet_transit_search`

**COBOL:**

```cobol
CALL "rm_sky_planet_transit_search" USING
    BY VALUE jd-tt-start (COMP-2)
        jd-tt-end (COMP-2)
        sun-radius-km (COMP-2)
        planet-radius-km (COMP-2)
        sun (PROCEDURE-POINTER)
        planet (PROCEDURE-POINTER)
    BY REFERENCE ctx out detail
    RETURNING st
```

### `rm_sky_day_of_year`

**COBOL:**

```cobol
CALL "rm_sky_day_of_year" USING
    BY VALUE year (BINARY-LONG)
        month (BINARY-LONG UNSIGNED)
        day (BINARY-LONG UNSIGNED)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_gregorian_easter`

**COBOL:**

```cobol
CALL "rm_sky_gregorian_easter" USING
    BY VALUE year (BINARY-LONG)
    BY REFERENCE month day detail
    RETURNING st
```

### `rm_sky_day_of_week`

**COBOL:**

```cobol
CALL "rm_sky_day_of_week" USING
    BY VALUE jd (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_jd_from_unix`

**COBOL:**

```cobol
CALL "rm_sky_jd_from_unix" USING
    BY VALUE seconds (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_moon_topocentric`

**COBOL:**

```cobol
CALL "rm_sky_moon_topocentric" USING
    BY VALUE jd-ut1 (COMP-2)
        delta-t (COMP-2)
        latitude (COMP-2)
        longitude (COMP-2)
        height-m (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_equation_of_time`

**COBOL:**

```cobol
CALL "rm_sky_equation_of_time" USING
    BY VALUE jd-tt (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_sun_hour_angle`

**COBOL:**

```cobol
CALL "rm_sky_sun_hour_angle" USING
    BY VALUE jd-ut1 (COMP-2)
        delta-t (COMP-2)
        longitude (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_sun_horizontal`

**COBOL:**

```cobol
CALL "rm_sky_sun_horizontal" USING
    BY VALUE jd-ut1 (COMP-2)
        delta-t (COMP-2)
        latitude (COMP-2)
        longitude (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_next_moon_apsis`

**COBOL:**

```cobol
CALL "rm_sky_next_moon_apsis" USING
    BY VALUE jd-tt (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_next_moon_node`

**COBOL:**

```cobol
CALL "rm_sky_next_moon_node" USING
    BY VALUE jd-tt (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_next_lunar_eclipse`

**COBOL:**

```cobol
CALL "rm_sky_next_lunar_eclipse" USING
    BY VALUE jd-tt (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_next_solar_eclipse`

**COBOL:**

```cobol
CALL "rm_sky_next_solar_eclipse" USING
    BY VALUE jd-tt (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_constellation_at`

**In plain words:** Tells you in which constellation a direction on the sky lies, for a date. You give the table of boundaries yourself. The library has no table of its own.

**Inputs:**
- `right_ascension`: radians, 0 up to 2 pi (a value outside this is wrapped).
- `declination`: radians, from -pi/2 to pi/2.
- `jd_tt`: TT Julian day of the date of the direction, within 365250 days of J2000.0.
- `boundaries` and `count`: a table of `rm-sky-constellation-boundary` rows (`boundary-ra-low`, `boundary-ra-high`, `boundary-dec-low` in radians in the B1875.0 frame, and `boundary-abbreviation`, 3 characters). The rows go from north to south, with `boundary-dec-low` falling. The table must stay in memory during the call.

**Result:** `rm-sky-constellation`. `constellation-has-match` is 0 when no row holds the direction. Else `constellation-abbreviation` is the 3 characters.

**It fails when:** an angle is not a number, the declination is outside -pi/2 to pi/2, `jd_tt` is outside its range, the rows are not in order, or `boundaries` is a null pointer with a `count` above 0. `error-detail-field` names the input.

**COBOL:**

```cobol
CALL "rm_sky_constellation_at" USING
    BY VALUE right-ascension (COMP-2)
        declination (COMP-2)
        jd-tt (COMP-2)
        rows-pointer (POINTER)
        row-count (BINARY-DOUBLE UNSIGNED)
    BY REFERENCE rm-sky-constellation detail
    RETURNING st
```

### `rm_sky_constellation_at_b1875`

**In plain words:** Tells you in which constellation a direction lies, when the direction is already in the B1875.0 frame. It is the same as `rm_sky_constellation_at` without the date.

**Inputs:** the same as `rm_sky_constellation_at`, without `jd_tt`.

**Result:** the same as `rm_sky_constellation_at`.

**It fails when:** the same as `rm_sky_constellation_at`, without the date.

**COBOL:**

```cobol
CALL "rm_sky_constellation_at_b1875" USING
    BY VALUE right-ascension (COMP-2)
        declination (COMP-2)
        rows-pointer (POINTER)
        row-count (BINARY-DOUBLE UNSIGNED)
    BY REFERENCE rm-sky-constellation detail
    RETURNING st
```

### `rm_sky_local_solar_eclipse`

**In plain words:** Tells you what a solar eclipse looks like from one place: its kind, its size, and the times of its contacts. You give a time near the eclipse.

**Inputs:**
- `jd_tt`: TT Julian day near the eclipse, within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds, at most 1000000 in size.
- `latitude`: radians, from -pi/2 to pi/2.
- `longitude`: radians, east is positive.
- `height_m`: height above the sea, in metres, from -10000 to 100000.

**Result:** `rm-sky-local-eclipse`. `local-eclipse-has-eclipse` is 0 when the place sees no eclipse. Else `local-eclipse-kind` is 0 partial, 1 annular or 2 total, with `local-eclipse-magnitude`, `local-eclipse-moon-sun-ratio`, and `local-eclipse-maximum-jd-tt` with `local-eclipse-maximum-altitude` (radians, the height of the Sun). The four contacts have `local-eclipse-first-jd-tt` to `local-eclipse-fourth-jd-tt`, each with an altitude. `local-eclipse-has-second` and `local-eclipse-has-third` are 0 when the eclipse is partial.

**It fails when:** an input is not a number or is outside its range. `error-detail-field` names it, for example `latitude`.

**COBOL:**

```cobol
CALL "rm_sky_local_solar_eclipse" USING
    BY VALUE jd-tt (COMP-2)
        delta-t (COMP-2)
        latitude (COMP-2)
        longitude (COMP-2)
        height-m (COMP-2)
    BY REFERENCE rm-sky-local-eclipse detail
    RETURNING st
```

### `rm_sky_next_solar_longitude`

**COBOL:**

```cobol
CALL "rm_sky_next_solar_longitude" USING
    BY VALUE jd-tt (COMP-2)
        longitude (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_equinox_solstice`

**COBOL:**

```cobol
CALL "rm_sky_equinox_solstice" USING
    BY VALUE year (BINARY-LONG)
        k (BINARY-LONG UNSIGNED)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_lunar_shadow_radii`

**COBOL:**

```cobol
CALL "rm_sky_lunar_shadow_radii" USING
    BY VALUE jd-tt (COMP-2)
    BY REFERENCE umbra penumbra detail
    RETURNING st
```

### `rm_sky_parallactic_angle`

**COBOL:**

```cobol
CALL "rm_sky_parallactic_angle" USING
    BY VALUE hour-angle (COMP-2)
        declination (COMP-2)
        latitude (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_unix_from_jd`

**COBOL:**

```cobol
CALL "rm_sky_unix_from_jd" USING
    BY VALUE jd (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_moon_horizontal`

**COBOL:**

```cobol
CALL "rm_sky_moon_horizontal" USING
    BY VALUE jd-ut1 (COMP-2)
        delta-t (COMP-2)
        latitude (COMP-2)
        longitude (COMP-2)
        height-m (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_equatorial_to_ecliptic`

**COBOL:**

```cobol
CALL "rm_sky_equatorial_to_ecliptic" USING
    BY VALUE right-ascension (COMP-2)
        declination (COMP-2)
        obliquity (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_horizontal_to_equatorial`

**COBOL:**

```cobol
CALL "rm_sky_horizontal_to_equatorial" USING
    BY VALUE azimuth (COMP-2)
        altitude (COMP-2)
        latitude (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_precess_equatorial`

**COBOL:**

```cobol
CALL "rm_sky_precess_equatorial" USING
    BY VALUE right-ascension (COMP-2)
        declination (COMP-2)
        jd-tt-from (COMP-2)
        jd-tt-to (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_equatorial_to_galactic`

**COBOL:**

```cobol
CALL "rm_sky_equatorial_to_galactic" USING
    BY VALUE right-ascension (COMP-2)
        declination (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

### `rm_sky_galactic_to_equatorial`

**COBOL:**

```cobol
CALL "rm_sky_galactic_to_equatorial" USING
    BY VALUE longitude (COMP-2)
        latitude (COMP-2)
    BY REFERENCE out detail
    RETURNING st
```

`rm_sky_error_kind` takes a status `BY VALUE` and returns its kind. `rm_sky_error_kind_name` and `rm_sky_version` return a `USAGE POINTER` to a text that ends with `X"00"`.

## Numbers with an uncertainty (optional)

This part is for people who know the standard deviation of their inputs. Plain calls do not change: you do not need it, and the plain calls above keep their names, arguments and results.

Each function has a second program with the ending `-U`: `sky-delta-t-u` for `rm_sky_delta_t`. It takes the values and the standard deviations as two tables, in the order of the plain inputs (the integer inputs of `julian_day` and `next_apsis_kepler` come first, as in the plain call). `cobol/copy/rmsky-uncertain.cpy` has the tables. Two names are short: `sky-gmst-u` and `sky-gast-u` (a program name has at most 31 characters). Compile the source files `cobol/src/rmsky-u.cob` and `cobol/src/rmsky-u-finish.cob` with your program.

```cobol
      *> The plain call, then the same call with a standard deviation.
call "rm_sky_delta_t" using by value plain-year by reference plain-delta-t
    rm-sky-error-detail returning st
move 2026.9 to rmsky-u-value(1)
move 0.1 to rmsky-u-std(1)
call "sky-delta-t-u" using rmsky-u-values rmsky-u-stds rmsky-u-out-values
    rmsky-u-out-stds rmsky-u-out-grad rmsky-u-notes rmsky-u-status rmsky-u-error
```

The value of the uncertain result has the same bits as the plain result. `rmsky-u-out-std(k)` is its standard deviation, and `rmsky-u-grad((k - 1) * inputs + i)` is the slope of output k for input i.

How to read the note: `rmsky-u-note(k)` is empty when there is nothing to report. `near_limit: latitude` means that the input is within 2 standard deviations of the end of its range, or a corner is near; the status is still 0 and the full result is there. `unavailable: ...` means that this output has no single slope; its value and standard deviation are NaN and the other outputs are normal. When no output is left, the status is 8. After an error, `rmsky-u-error` names the reason, and names `std_dev` for a standard deviation that is negative, infinite or NaN.

The program `cobol/examples/uncertain.cob` shows all of this. Build it with:

```sh
cobc -x -free -fstatic-call -I cobol/copy -o uncertain cobol/examples/uncertain.cob \
    cobol/src/rmsky-u.cob cobol/src/rmsky-u-finish.cob \
    target/release/libricemath_sky_capi.a -ldl -lpthread -lm
```

<!-- expected output of cobol/examples/uncertain.cob -->
```text
Plain call
status +0000000000 delta_t  5.6306292899
Uncertain call
status +0000000000 value  5.6306292899
std_dev  0.0622858199
note []
Near the pole
status +0000000000
note [near_limit: latitude]
A bad standard deviation
status +0000000257
error: std_dev: std_dev is negative, infinite or NaN
```

## Release notes

- First COBOL release: copybooks for the C header, one example and `CALL` lines for the functions.

## Source

The source folder is [cobol/](https://github.com/ricemath/ricemath-sky/tree/main/cobol).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
