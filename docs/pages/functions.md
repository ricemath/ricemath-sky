# ricemath-sky

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sky/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sky/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sky/blob/main/vb/README.md)

## In plain words

`ricemath-sky` is a library of astronomy math: it tells you where the Sun and the Moon are and when they rise and set. You give it a date and a place on Earth, and it gives back numbers that your own program can use.

**What you can do with it:**
- Turn a calendar date into a <abbr title="one number that counts the days since a fixed start day in the past, with a fraction for the time of day">[Julian day](https://en.wikipedia.org/wiki/Julian_day)</abbr> and back: [julian_day](#julian_day), [calendar_date](#calendar_date).
- Find where the Sun and the Moon are on the sky at one moment: [sun_position](#sun_position), [moon_position](#moon_position).
- Find the compass direction and the height of a body as you see it from the ground: [equatorial_to_horizontal](#equatorial_to_horizontal).
- Find when the Sun or the Moon rises, crosses the <abbr title="the line in the sky from north to south that goes straight over your head">meridian</abbr> and sets, at your house: [sun_rise_set](#sun_rise_set), [moon_rise_set](#moon_rise_set).
- Find when the sky gets light or dark: [twilight](#twilight).
- Find how much of the Moon is lit and when the next full Moon comes: [moon_illumination](#moon_illumination), [next_moon_quarter](#next_moon_quarter).
- Correct a height for the bending of light in the air: [refraction_from_true](#refraction_from_true).

**Who uses it:**
- Photographers plan a shoot at sunrise, at dusk or under a full Moon.
- Solar-panel and building designers need the height and direction of the Sun through the year.
- Hikers, sailors and pilots need to know when it gets dark.
- Teachers and students build sky charts and calendars of the Moon.
- Software developers add sunrise times or Moon phases to an app, with no network call.

**Main topics:**
- [Time scales](https://en.wikipedia.org/wiki/Terrestrial_Time): a date, a <abbr title="one number that counts the days since a fixed start day in the past, with a fraction for the time of day">[Julian day](https://en.wikipedia.org/wiki/Julian_day)</abbr> and two clocks, <abbr title="a time scale that follows the turning of the Earth">[UT1](https://en.wikipedia.org/wiki/Universal_Time)</abbr> and <abbr title="Terrestrial Time, a smooth time scale in which all seconds have the same length">[TT](https://en.wikipedia.org/wiki/Terrestrial_Time)</abbr>. [Delta T](https://en.wikipedia.org/wiki/%CE%94T_(timekeeping)) is the gap between them. See [Time](#time).
- [Sky coordinates](https://en.wikipedia.org/wiki/Celestial_coordinate_system): the same point on the sky given in [ecliptic](https://en.wikipedia.org/wiki/Ecliptic_coordinate_system), [equatorial](https://en.wikipedia.org/wiki/Equatorial_coordinate_system) or [horizontal](https://en.wikipedia.org/wiki/Horizontal_coordinate_system) coordinates. See [Frames](#frames).
- [Sidereal time](https://en.wikipedia.org/wiki/Sidereal_time): time that follows the stars. It tells you which part of the sky is overhead.
- [The Sun](https://en.wikipedia.org/wiki/Position_of_the_Sun): where the Sun is, from a short series of terms. See [Positions](#positions).
- [The Moon](https://en.wikipedia.org/wiki/Lunar_theory): where the Moon is, from a longer series. See [Positions](#positions).
- [Parallax](https://en.wikipedia.org/wiki/Parallax) and [refraction](https://en.wikipedia.org/wiki/Atmospheric_refraction): two small shifts that change where a body looks to be. See [Observer and atmosphere](#observer-and-atmosphere).
- [Sunrise and sunset](https://en.wikipedia.org/wiki/Sunrise) and [twilight](https://en.wikipedia.org/wiki/Twilight): when a body rises, crosses the <abbr title="the line in the sky from north to south that goes straight over your head">meridian</abbr> and sets. See [Events](#events).
- [Phases of the Moon](https://en.wikipedia.org/wiki/Lunar_phase): how much of the Moon is lit, and when each quarter comes. See [Illumination and phases](#illumination-and-phases).

**A small example.** The Julian day of 2000 January 1 at 12 h (noon, which is day 1.5 of the month) is `2451545.0`. In Rust: `julian_day(2000, 1, 1.5)` gives `Ok(2_451_545.0)`. At the horizon, with air pressure 1010 hPa and 10 degrees Celsius, `refraction_from_apparent(0.0, 1010.0, 10.0)` gives a lift of about 34 arcminutes. This is a little more than the width of the Sun.

The library reads no data file and needs no network. It gives the same answer on every computer. It is a model, not a perfect copy of the sky. The Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds. That is good enough for planning, for display and for teaching.

![Map of the main calls in the library: from a date to a TT time, to the Sun and Moon positions, to azimuth and altitude, and to rise, set and phase.](../images/call-map.svg)

## Words to know

- **Angle:** all angles in this library are in [radians](https://en.wikipedia.org/wiki/Radian). A radian is a unit of angle. A half circle is about 3.14159 radians (pi). A full circle is about 6.28318 radians (2 pi).
- **[Julian day](https://en.wikipedia.org/wiki/Julian_day) (JD):** one number that counts days from a fixed start in the past. It has a fraction for the time of day. It makes date math easy, because you only add and subtract.
- **[J2000.0](https://en.wikipedia.org/wiki/Epoch_(astronomy)):** the Julian day 2451545.0. It is noon on 1 January 2000. Most inputs must be within 365250 days (about 1000 years) of it.
- **[UT1](https://en.wikipedia.org/wiki/Universal_Time):** a time scale that follows the turning of the Earth. It is the time that clocks and sundials follow, on average.
- **[TT (Terrestrial Time)](https://en.wikipedia.org/wiki/Terrestrial_Time):** a smooth time scale. Its seconds are all the same length. The planets and the Moon move by this time.
- **[Delta T](https://en.wikipedia.org/wiki/%CE%94T_(timekeeping)):** the difference TT minus UT1, in seconds. The Earth turns a little unevenly, so this value changes slowly over the years.
- **[Latitude](https://en.wikipedia.org/wiki/Latitude):** how far north or south of the equator a place is. North is positive. It is in radians, from -pi/2 to pi/2.
- **[Longitude](https://en.wikipedia.org/wiki/Longitude):** how far east or west a place is. East is positive. It is in radians.
- **[Geodetic latitude](https://en.wikipedia.org/wiki/Geodetic_coordinates):** the latitude that a map or a GPS gives. It is measured against the real shape of the Earth, which is a little flat.
- **[Ecliptic](https://en.wikipedia.org/wiki/Ecliptic):** the path of the Sun across the sky during one year.
- **[Obliquity](https://en.wikipedia.org/wiki/Axial_tilt):** the tilt of the Earth's axis against the ecliptic. It is about 23.4 degrees.
- **[Nutation](https://en.wikipedia.org/wiki/Nutation):** a small, slow wobble of the Earth's axis. It changes the sky positions by a tiny amount.
- **[Equatorial coordinates](https://en.wikipedia.org/wiki/Equatorial_coordinate_system):** a way to give the place of a star on the sky. It uses right ascension and declination.
- **[Right ascension](https://en.wikipedia.org/wiki/Right_ascension):** the east-west position of a star on the sky. It is like a longitude on the sky.
- **[Declination](https://en.wikipedia.org/wiki/Declination):** the north-south position of a star on the sky. It is like a latitude on the sky.
- **[Hour angle](https://en.wikipedia.org/wiki/Hour_angle):** how far a body is west of the line that runs from north to south over your head. It is zero when the body is highest in the sky.
- **[Horizontal coordinates](https://en.wikipedia.org/wiki/Horizontal_coordinate_system):** a way to give the place of a body as you see it from the ground. It uses azimuth and altitude.
- **[Azimuth](https://en.wikipedia.org/wiki/Azimuth):** the compass direction of a body, from north towards east.
- **[Altitude](https://en.wikipedia.org/wiki/Horizontal_coordinate_system):** the height of a body above the horizon. Zero is at the horizon. Pi/2 is straight overhead.
- **[Sidereal time](https://en.wikipedia.org/wiki/Sidereal_time):** time that follows the stars, not the Sun. It tells you which part of the sky is on your meridian now.
- **[Meridian](https://en.wikipedia.org/wiki/Meridian_(astronomy)):** the line in the sky from north to south that goes straight over your head.
- **[Parallax](https://en.wikipedia.org/wiki/Parallax):** the small shift in the place of a near body, such as the Moon, when you look from the ground and not from the centre of the Earth.
- **[Refraction](https://en.wikipedia.org/wiki/Atmospheric_refraction):** the bending of light by the air. It makes a body look a little higher than it is.
- **[Twilight](https://en.wikipedia.org/wiki/Twilight):** the time before sunrise and after sunset when the sky is not yet dark. Civil, nautical and astronomical twilight are three levels of darkness.
- **[Elongation](https://en.wikipedia.org/wiki/Elongation_(astronomy)):** the angle in the sky between the Sun and the Moon.
- **[Phase angle](https://en.wikipedia.org/wiki/Phase_angle_(astronomy)):** the angle Sun-Moon-Earth, seen from the Moon. It is zero at full Moon.
- **[Astronomical unit (AU)](https://en.wikipedia.org/wiki/Astronomical_unit):** the average distance from the Earth to the Sun. It is about 149.6 million kilometres.
- **[Arcminute and arcsecond](https://en.wikipedia.org/wiki/Minute_and_second_of_arc):** a small angle unit. One degree has 60 arcminutes. One arcminute has 60 arcseconds.
- **[Hectopascal (hPa)](https://en.wikipedia.org/wiki/Pascal_(unit)):** a unit of air pressure. Air at sea level has about 1010 hectopascals.
- **[Bisection](https://en.wikipedia.org/wiki/Bisection_method):** a way to find a value by halving a search window again and again. The library uses it to find times.

## How the parts fit together

![Map of the main calls in the library.](../images/call-map.svg)

The usual order of calls:

1. **Time.** Start with [julian_day](#julian_day). Get Delta T from [delta_t](#delta_t). Change between the two clocks with [tt_from_ut1](#tt_from_ut1) and [ut1_from_tt](#ut1_from_tt). Use [calendar_date](#calendar_date) to show a result.
2. **Positions.** Give a TT time to [sun_position](#sun_position) or [moon_position](#moon_position). Each gives right ascension and declination, and a distance.
3. **Frames.** [mean_obliquity](#mean_obliquity) and [nutation](#nutation) give the tilt and the wobble of the axis. [ecliptic_to_equatorial](#ecliptic_to_equatorial) changes coordinates. [greenwich_mean_sidereal_time](#greenwich_mean_sidereal_time) or [greenwich_apparent_sidereal_time](#greenwich_apparent_sidereal_time) plus your longitude gives the local sidereal time. Subtract the right ascension to get the hour angle. [equatorial_to_horizontal](#equatorial_to_horizontal) then gives azimuth and altitude. [angular_separation](#angular_separation) gives the angle between two points.
4. **Observer and air.** For the Moon, call [geocentric_observer](#geocentric_observer) and [topocentric_equatorial](#topocentric_equatorial) to remove the parallax. After the horizontal step, use [refraction_from_true](#refraction_from_true) to add the lift by the air. Use [refraction_from_apparent](#refraction_from_apparent) to take it away.
5. **Events.** [sun_rise_set](#sun_rise_set), [twilight](#twilight) and [moon_rise_set](#moon_rise_set) all call [rise_transit_set](#rise_transit_set). Call `rise_transit_set` yourself only for another body.
6. **Moon phases.** [moon_illumination](#moon_illumination) calls [phase_angle](#phase_angle) and [illuminated_fraction](#illuminated_fraction) for you. Call those two yourself when you already know the distances. [bright_limb_angle](#bright_limb_angle) gives the tilt of the lit edge. [next_moon_quarter](#next_moon_quarter) gives the time of the next new, first quarter, full or last quarter Moon.

**Use this instead of that:**
- For one day of sunrise, sunset and twilight, use [sun_rise_set](#sun_rise_set) and [twilight](#twilight), not a loop over [sun_position](#sun_position).
- For the lit part of the Moon at a time you choose, use [moon_illumination](#moon_illumination). For the time of a phase, use [next_moon_quarter](#next_moon_quarter).
- Use [greenwich_apparent_sidereal_time](#greenwich_apparent_sidereal_time) with the apparent positions of the Sun and the Moon. Use the mean one for a mean position.

The next drawing shows what azimuth and altitude mean. [equatorial_to_horizontal](#equatorial_to_horizontal) gives both.

![Top view and side view of an observer. Azimuth is the angle from north towards east. Altitude is the angle above the horizon.](../images/horizontal-coordinates.svg)

The next drawing shows the two angles of the Moon. [moon_illumination](#moon_illumination) gives both.

![The Sun, the Earth and the Moon seen from above. Elongation is the angle at the Earth. Phase angle is the angle at the Moon.](../images/moon-phase-geometry.svg)

**Number types.** Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds one time. The form `name_u` takes measured numbers, which carry an uncertainty. The form `name_ratio` takes integers and exact ratios.

The ratio form is exact when the function is a formula of `+`, `-`, `*` and `/` only. Its inputs stay exact until the last step, which rounds once to `f64`. A function without such a formula gives the `f64` result of the plain function. A 64-bit integer that `f64` cannot hold, such as `9007199254740993`, is an error and gives no result.

Example of the `f64` form: `julian_day(2024, 3, 20.0)` gives `Ok(2460389.5)`. Example of the `f32` form: `julian_day_f32(2024, 3, 20.0)` gives `Ok(2460389.5)`, as an `f32`. Example of the ratio form: `julian_day_ratio(2024, 3, (41, 2))` gives `Ok(2460390.0)`, for the day 41/2.

The file `docs/number-forms.tsv` has the list of the forms of every function.

## Time

### `julian_day`

**In plain words:** Turns a calendar date into a Julian day number. You need it when you want to do math with dates. Use it first, before most other functions.

**Inputs:**
- `year`: whole number, from -9999 to 9999. Year 0 is 1 BC.
- `month`: whole number, from 1 to 12.
- `day`: day of the month, with the fraction of the day after the decimal point (0.5 is noon). From 1 up to, but not including, the number of days in the month plus 1.

**Result:** the Julian day, as a number of days. It has the same time scale as the date that you gave.

**It fails when:** the year is outside -9999 to 9999, the month is outside 1 to 12, or the day is not a number or is outside the days of that month.

**Method:** It counts the days with the rules of the Gregorian calendar, which the library also uses for years before 1582.

**More detail:** The Julian day counts days from the [Julian day](https://en.wikipedia.org/wiki/Julian_day) start, noon on -4713 November 24 of the proleptic Gregorian calendar. Each day starts at noon, so a calendar day at 12 h is a whole number plus 0.5. The code finds the day number of the date with integer math and then adds the fraction of the day. The calendar is the [proleptic Gregorian calendar](https://en.wikipedia.org/wiki/Proleptic_Gregorian_calendar) for all dates, also before 1582. The year 0 is 1 BC ([astronomical year numbering](https://en.wikipedia.org/wiki/Astronomical_year_numbering)). The result keeps the time scale of your date, so UTC stays UTC. Use `f64`: an `f32` resolves only 0.25 day near J2000.0.

**How it fits:** It is the usual first call. Feed the result to [tt_from_ut1](#tt_from_ut1) or to [sun_rise_set](#sun_rise_set). [calendar_date](#calendar_date) does the reverse.

**Sources:** textbook; works: meeus; method: `docs/methods/time.md#julian_day`; gap: the only named source (Meeus) was not read.

### `calendar_date`

**In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

**Inputs:**
- `jd`: Julian day, in days. It must give a year from -9999 to 9999.

**Result:** a `CalendarDate` with `year`, `month` and `day`. The day has the fraction of the day.

**It fails when:** `jd` is not a number, or it is outside the years -9999 to 9999.

**Method:** It reverses the day count of `julian_day`.

**More detail:** This function undoes [julian_day](#julian_day). It adds 1/2 to the Julian day and takes the whole part. It turns that number back into a year, a month and a day with integer math. The rest is the fraction of the day, so a result of 1.5 means the first of the month at noon. The date is in the [proleptic Gregorian calendar](https://en.wikipedia.org/wiki/Proleptic_Gregorian_calendar), with the same year numbers as `julian_day`. The time scale does not change.

**How it fits:** Use it last, to show a time that another function gave, such as the `jd_tt` of [next_moon_quarter](#next_moon_quarter). It is the inverse of [julian_day](#julian_day).

**Sources:** textbook; works: meeus; method: `docs/methods/time.md#calendar_date`; gap: the only named source (Meeus) was not read.

### `delta_t`

**In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

**Inputs:**
- `year`: year with a fraction (2026.5 is the middle of 2026). From -9999 to 9999.

**Result:** Delta T, in seconds (TT minus UT1).

**It fails when:** `year` is not a number, or it is outside -9999 to 9999.

**Method:** It uses a fixed rule that is stated in the crate documentation. It is an estimate, and it is less sure for years far from today.

**More detail:** The Earth turns a little unevenly, so [UT1](https://en.wikipedia.org/wiki/Universal_Time) and [TT](https://en.wikipedia.org/wiki/Terrestrial_Time) drift apart. Delta T is that gap, TT minus UT1, in seconds. For 2000.0 this function gives 63.86 s. From 1900 to 2050 it uses polynomial pieces of the year. After that it uses a parabola, `-20 + 32 u^2` with `u = (year - 1820) / 100`, with a straight-line term from 2050 to 2150. The rule is continuous to 0.05 s at each join, except at 1900, where it steps by 3.27 s. It is an estimate. Use a measured value when you have one.

**How it fits:** Pass the result to [tt_from_ut1](#tt_from_ut1) or [ut1_from_tt](#ut1_from_tt), or give it as the `delta_t` input of [sun_rise_set](#sun_rise_set) and the other event functions.

**Sources:** published; works: morrison2004; method: `docs/methods/time.md#delta_t`; gap: the only named source (Morrison and Stephenson 2004) was not read; fitted coefficients.

### `tt_from_ut1`

**In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.

**Result:** the Julian day in TT, in days.

**It fails when:** `jd_ut1` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size.

**Method:** It adds `delta_t`, changed to days, to the Julian day.

**More detail:** Clocks follow [UT1](https://en.wikipedia.org/wiki/Universal_Time), but the models of the Sun and the Moon use [TT](https://en.wikipedia.org/wiki/Terrestrial_Time). The two differ by Delta T seconds. This function adds `delta_t / 86400` days to the Julian day, because a day has 86400 seconds. It does no range check on the Julian day. It does not handle UTC or leap seconds.

**How it fits:** Call it after [julian_day](#julian_day) and [delta_t](#delta_t), and before [sun_position](#sun_position) or [moon_position](#moon_position). [ut1_from_tt](#ut1_from_tt) does the reverse.

**Sources:** definition; works: none; method: `docs/methods/time.md#tt_from_ut1`; complete.

### `ut1_from_tt`

**In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

**Inputs:**
- `jd_tt`: Julian day in TT, in days.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.

**Result:** the Julian day in UT1, in days.

**It fails when:** `jd_tt` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size.

**Method:** It subtracts `delta_t`, changed to days, from the Julian day.

**More detail:** This function is the reverse of [tt_from_ut1](#tt_from_ut1). It subtracts `delta_t / 86400` days from a [TT](https://en.wikipedia.org/wiki/Terrestrial_Time) Julian day to get the [UT1](https://en.wikipedia.org/wiki/Universal_Time) Julian day. Use it to turn a time from a model, such as the time of a quarter Moon, into a time that matches the turning Earth.

**How it fits:** Use it after [next_moon_quarter](#next_moon_quarter) and before [calendar_date](#calendar_date). The delta T comes from [delta_t](#delta_t).

**Sources:** definition; works: none; method: `docs/methods/time.md#ut1_from_tt`; complete.

## Frames

### `mean_obliquity`

**In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** the mean tilt of the axis, in radians. It is about 0.409 radians.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It evaluates a polynomial in time that gives the slow change of the tilt.

**More detail:** The [obliquity of the ecliptic](https://en.wikipedia.org/wiki/Axial_tilt) is the angle between the Earth's equator and the [ecliptic](https://en.wikipedia.org/wiki/Ecliptic). It is about 23.4 degrees (0.409 radians). It falls slowly, about 47 arcseconds each century. The code uses the IAU 1980 polynomial `84381.448 - 46.8150 T - 0.00059 T^2 + 0.001813 T^3` arcseconds. `T` counts Julian centuries of TT from [J2000.0](https://en.wikipedia.org/wiki/Epoch_(astronomy)). The word "mean" means the small wobble of [nutation](#nutation) is left out.

**How it fits:** Give the result to [ecliptic_to_equatorial](#ecliptic_to_equatorial). Add the obliquity part of [nutation](#nutation) for an apparent position.

**Sources:** published; works: lieske1977; method: `docs/methods/frames.md#mean_obliquity`; gap: the only named source (Lieske et al. 1977) was not read; fitted coefficients.

### `nutation`

**In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `Nutation` with `longitude` and `obliquity`, both small angles in radians.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It adds the terms of a short series of the wobble.

**More detail:** [Nutation](https://en.wikipedia.org/wiki/Nutation) is a small wobble of the Earth's axis. The pull of the Moon and the Sun on the bulge of the Earth causes it. The result has two parts. `longitude` shifts positions along the ecliptic by up to about 17 arcseconds. `obliquity` changes the tilt by up to about 9 arcseconds. The code sums four sine and cosine terms. Their arguments depend on the Moon's node and on the mean longitudes of the Sun and the Moon. The error is about 0.5 arcsecond in longitude and 0.1 arcsecond in obliquity.

**How it fits:** It feeds [greenwich_apparent_sidereal_time](#greenwich_apparent_sidereal_time) and is added to [mean_obliquity](#mean_obliquity) for the true tilt. [sun_position](#sun_position) and [moon_position](#moon_position) already use it.

**Sources:** textbook; works: meeus; method: `docs/methods/frames.md#nutation`; gap: the only named source (Meeus) was not read; fitted coefficients.

### `ecliptic_to_equatorial`

**In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

**Inputs:**
- `longitude`: ecliptic longitude, in radians. Any finite number.
- `latitude`: ecliptic latitude, in radians. From -pi/2 to pi/2.
- `obliquity`: tilt of the axis, in radians. From -pi/2 to pi/2. Use `mean_obliquity`.

**Result:** an `Equatorial` with `right_ascension` (0 up to 2 pi) and `declination`, in radians.

**It fails when:** an input is not a number, `latitude` is outside -pi/2 to pi/2, or `obliquity` is outside -pi/2 to pi/2.

**Method:** It turns the coordinates about the axis by the angle of the tilt.

**More detail:** The [ecliptic](https://en.wikipedia.org/wiki/Ecliptic_coordinate_system) system measures along the path of the Sun. The [equatorial](https://en.wikipedia.org/wiki/Equatorial_coordinate_system) system measures from the Earth's equator. The two differ by one turn of the angle `obliquity` about the point where the Sun crosses the equator in spring. The code builds a unit vector from the ecliptic angles, turns it by that angle, and reads the new angles back with `atan2`. This is a standard [spherical trigonometry](https://en.wikipedia.org/wiki/Spherical_trigonometry) rotation. The right ascension is in 0 up to 2 pi. The declination comes from `atan2(z, hypot(x, y))`, which stays exact near the poles.

**How it fits:** Get the obliquity from [mean_obliquity](#mean_obliquity). Go on to [equatorial_to_horizontal](#equatorial_to_horizontal) to see the point from your place.

**Sources:** derived; works: none; method: `docs/methods/frames.md#ecliptic_to_equatorial`; complete.

### `equatorial_to_horizontal`

**In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

**Inputs:**
- `hour_angle`: hour angle of the body, in radians. Any finite number.
- `declination`: declination of the body, in radians. From -pi/2 to pi/2.
- `latitude`: latitude of the observer, in radians. From -pi/2 to pi/2.

**Result:** a `Horizontal` with `azimuth` (0 up to 2 pi, from the north to the east) and `altitude`, in radians.

**It fails when:** an input is not a number, or `declination` or `latitude` is outside -pi/2 to pi/2.

**Method:** It turns the equatorial coordinates into the local frame of the observer with spherical trigonometry.

**More detail:** This function answers: where do I look? The [hour angle](https://en.wikipedia.org/wiki/Hour_angle) says how far west of your [meridian](https://en.wikipedia.org/wiki/Meridian_(astronomy)) the body is. With the declination and your latitude, a rotation of the unit vector gives the [horizontal](https://en.wikipedia.org/wiki/Horizontal_coordinate_system) direction. The azimuth runs from north towards east, from 0 up to 2 pi. The altitude is the height above the horizon, from -pi/2 to pi/2. The altitude has no air bending in it. Add [refraction_from_true](#refraction_from_true) if you want the height that you see.

**How it fits:** Get the hour angle as local sidereal time minus right ascension. The sidereal time comes from [greenwich_mean_sidereal_time](#greenwich_mean_sidereal_time) plus your longitude. Right ascension and declination come from [sun_position](#sun_position), [moon_position](#moon_position) or [topocentric_equatorial](#topocentric_equatorial).

**Sources:** derived; works: none; method: `docs/methods/frames.md#equatorial_to_horizontal`; complete.

### `greenwich_mean_sidereal_time`

**In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days. Within 365250 days of J2000.0.

**Result:** the mean sidereal time at Greenwich, in radians, from 0 up to 2 pi.

**It fails when:** `jd_ut1` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It evaluates a polynomial in time that gives the angle of the Earth.

**More detail:** [Sidereal time](https://en.wikipedia.org/wiki/Sidereal_time) counts the turn of the Earth against the stars, not against the Sun. One sidereal day is about 4 minutes shorter than a solar day. This function gives the angle at Greenwich, from 0 up to 2 pi radians (not hours). The code uses the IAU 1982 polynomial `280.46061837 + 360.98564736629 d + 0.000387933 T^2 - T^3 / 38710000` degrees, with `d` the days and `T` the centuries since [J2000.0](https://en.wikipedia.org/wiki/Epoch_(astronomy)). Add your east-positive longitude to get the local sidereal time. It needs a UT1 time, not TT.

**How it fits:** Subtract the right ascension of a body from the local sidereal time to get its hour angle for [equatorial_to_horizontal](#equatorial_to_horizontal). For the most exact answer use [greenwich_apparent_sidereal_time](#greenwich_apparent_sidereal_time).

**Sources:** published; works: aoki1982; method: `docs/methods/frames.md#greenwich_mean_sidereal_time`; gap: the only named source (Aoki et al. 1982) was not read; fitted coefficients.

### `greenwich_apparent_sidereal_time`

**In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days. Within 365250 days of J2000.0.
- `jd_tt`: the same instant in TT, in days. Within 365250 days of J2000.0.

**Result:** the apparent sidereal time at Greenwich, in radians, from 0 up to 2 pi.

**It fails when:** `jd_ut1` or `jd_tt` is not a number, or is more than 365250 days from J2000.0.

**Method:** It adds the effect of the nutation to the mean sidereal time.

**More detail:** The mean sidereal time follows a smooth Earth. The apparent sidereal time follows the true axis, which wobbles. The difference is the "equation of the equinoxes": `dpsi cos(eps0 + deps)`, where `dpsi` and `deps` come from [nutation](#nutation) and `eps0` from [mean_obliquity](#mean_obliquity). It is at most about 1 second of time. The two inputs must be the same instant, once in UT1 and once in TT. The result is in 0 up to 2 pi radians. Method: see [sidereal time](https://en.wikipedia.org/wiki/Sidereal_time).

**How it fits:** Use it with apparent right ascensions, such as those of [sun_position](#sun_position) and [moon_position](#moon_position). [rise_transit_set](#rise_transit_set) uses it inside. For a mean position use [greenwich_mean_sidereal_time](#greenwich_mean_sidereal_time).

**Sources:** textbook; works: meeus; method: `docs/methods/frames.md#greenwich_apparent_sidereal_time`; gap: the only named source (Meeus) was not read.

### `angular_separation`

**In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

**Inputs:**
- `ra1`, `ra2`: right ascensions of the two points, in radians. Any finite number.
- `dec1`, `dec2`: declinations of the two points, in radians. From -pi/2 to pi/2.

**Result:** the angle between the two points, in radians, from 0 to pi.

**It fails when:** an input is not a number, or a declination is outside -pi/2 to pi/2.

**Method:** It uses a formula of spherical trigonometry that stays exact for very small angles.

**More detail:** Two points on the sky are two directions from you. The angle between them is the [angular distance](https://en.wikipedia.org/wiki/Angular_distance). It is the same on the sky as the great-circle distance on a globe. The code uses an `atan2` form of the formula. A formula that uses `acos` loses digits for angles near 0 or near pi. The `atan2` form stays exact for points that are very close and for points that are opposite. The result is in 0 to pi.

**How it fits:** Feed it right ascensions and declinations from [sun_position](#sun_position) and [moon_position](#moon_position). The elongation that [phase_angle](#phase_angle) needs is this angle between the Sun and the Moon.

**Sources:** derived; works: none; method: `docs/methods/frames.md#angular_separation`; complete.

## Positions

### `sun_position`

**In plain words:** Tells you where the Sun is on the sky at a given time. You need it for sunrise, shadows and solar panels.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `SunPosition` with `true_longitude`, `apparent_longitude`, `distance` (in astronomical units), `right_ascension` and `declination`. Angles are in radians. The error is about 0.01 degree.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It sums a short series for the orbit of the Earth and corrects the result for the wobble and for the speed of light.

**More detail:** The Sun seems to circle the Earth once a year. The code finds its place from a short series. The mean longitude and the mean anomaly give the true longitude. The [equation of the centre](https://en.wikipedia.org/wiki/Equation_of_the_center) (three sine terms of the anomaly) adds the effect of the oval orbit. The apparent longitude corrects for nutation and for [the finite speed of light](https://en.wikipedia.org/wiki/Aberration_of_light). The distance comes from the orbit shape, in [astronomical units](https://en.wikipedia.org/wiki/Astronomical_unit). The right ascension and declination follow from the apparent longitude. The error is about 0.01 degree for the years 1900 to 2100.

**How it fits:** Convert your clock time first with [tt_from_ut1](#tt_from_ut1). Pass the right ascension and declination to [equatorial_to_horizontal](#equatorial_to_horizontal). For rise and set times call [sun_rise_set](#sun_rise_set) instead.

**Sources:** published; works: meeus; method: `docs/methods/sun.md#sun_position`; gap: the only named source (Meeus) was not read; fitted coefficients.

### `moon_position`

**In plain words:** Tells you where the Moon is on the sky at a given time, and how far away it is. You need it for moonrise, eclipses and tides.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `MoonPosition` with ecliptic `longitude`, `latitude` and `apparent_longitude`, `right_ascension`, `declination`, `parallax` (all in radians) and `distance` (in kilometres). The error is about 10 arcseconds.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It sums the terms of a shortened lunar series.

**More detail:** The Moon is hard to model, because the Sun and the Earth pull on it. The code sums a truncated [lunar series](https://en.wikipedia.org/wiki/Lunar_theory): 60 terms for longitude and distance, and 60 for latitude. Each term is a sine or cosine of a combination of four angles of the orbit. The error is about 10 arcseconds. The distance is in kilometres, and the [parallax](https://en.wikipedia.org/wiki/Parallax) is `asin(6378.14 / distance)`. The mean longitude has no nutation. The apparent longitude and the equatorial coordinates include it.

**How it fits:** Use it like [sun_position](#sun_position). For your own place, pass the result to [topocentric_equatorial](#topocentric_equatorial) to remove the parallax. [moon_illumination](#moon_illumination) and [moon_rise_set](#moon_rise_set) call it inside.

**Sources:** published; works: meeus; method: `docs/methods/moon.md#moon_position`; gap: the only named source (Meeus) was not read; fitted coefficients.

## Observer and atmosphere

### `geocentric_observer`

**In plain words:** Tells you where an observer stands, as seen from the centre of the Earth. The Earth is a little flat, so this takes more than the latitude. You need it before `topocentric_equatorial`.

**Inputs:**
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `height_m`: height above sea level, in metres. From -10000 to 100000.

**Result:** an `ObserverPosition` with `rho_sin` and `rho_cos`. They are lengths in units of the equatorial radius of the Earth.

**It fails when:** an input is not a number, `latitude` is outside -pi/2 to pi/2, or `height_m` is outside -10000 to 100000.

**Method:** It uses the flattened shape of the Earth to find the distances from the equator plane and from the polar axis.

**More detail:** The Earth is a little flat, so a place at latitude 45 degrees is not exactly 45 degrees from the centre. The code uses the [ellipsoid shape](https://en.wikipedia.org/wiki/Earth_ellipsoid) of the Earth: the flattening is 1/298.257 and the equatorial radius is 6378.14 km. It finds the reduced latitude `u` and adds the effect of the height. `rho_sin` is the distance from the equator plane and `rho_cos` is the distance from the polar axis, both in Earth radii. At the equator at sea level they are 0 and 1.

**How it fits:** It supplies the observer vector that [topocentric_equatorial](#topocentric_equatorial) uses. You rarely need to call it alone.

**Sources:** textbook; works: meeus; method: `docs/methods/parallax.md#geocentric_observer`; gap: the only named source (Meeus) was not read; no derivation yet.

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

**Method:** It subtracts the parallax shift that the position of the observer causes.

**More detail:** From the surface of the Earth you see a near body from a point that is up to one Earth radius away from the centre. The Moon seems to shift by up to about one degree. This is the [parallax](https://en.wikipedia.org/wiki/Parallax). The code builds the vector of the body and subtracts the vector of the observer, using the hour-angle frame. It then reads off the new right ascension and declination. A far body, such as a star, shifts by almost nothing.

**How it fits:** Take the observer from [geocentric_observer](#geocentric_observer) and the body from [moon_position](#moon_position). Then call [equatorial_to_horizontal](#equatorial_to_horizontal).

**Sources:** textbook; works: meeus; method: `docs/methods/parallax.md#topocentric_equatorial`; gap: the only named source (Meeus) was not read; no derivation yet.

### `refraction_from_apparent`

**In plain words:** Tells you how much the air lifts a body that you see at a given height. Use it to find the true height from the height that you see.

**Inputs:**
- `altitude`: the height that you see above the horizon, in radians. From -2 degrees to pi/2.
- `pressure_hpa`: air pressure, in hectopascals. Zero or more.
- `temperature_c`: air temperature, in degrees Celsius. Above -273.

**Result:** the lift by the air, in radians.

**It fails when:** an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273.

**Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

**More detail:** Air bends light, so a body seems higher than it is. At the horizon the lift is about 34 arcminutes, which is more than the width of the Sun. The code uses [Bennett](https://en.wikipedia.org/wiki/Atmospheric_refraction)'s cotangent form. It multiplies it by a factor `(P / 1010) * (283 / (273 + T))` for pressure `P` in hPa and temperature `T` in degrees Celsius. Near the zenith the formula would go slightly below 0, so the result is cut to 0. The true altitude is the apparent altitude minus this result.

**How it fits:** Use it when you measured a height and want the true one. [refraction_from_true](#refraction_from_true) goes the other way. [equatorial_to_horizontal](#equatorial_to_horizontal) gives the true (airless) height.

**Sources:** published; works: bennett1982; method: `docs/methods/refraction.md#refraction_from_apparent`; gap: the only named source (Bennett 1982) was not read; fitted constants.

### `refraction_from_true`

**In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

**Inputs:**
- `altitude`: the true height above the horizon, in radians. From -2 degrees to pi/2.
- `pressure_hpa`: air pressure, in hectopascals. Zero or more.
- `temperature_c`: air temperature, in degrees Celsius. Above -273.

**Result:** the lift by the air, in radians.

**It fails when:** an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273.

**Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

**More detail:** This function is the twin of [refraction_from_apparent](#refraction_from_apparent). It starts from the true height, which is the height with no air. It uses [Saemundsson](https://en.wikipedia.org/wiki/Atmospheric_refraction)'s cotangent form and the same pressure and temperature factor. The apparent altitude is the true altitude plus this result. At 1010 hPa and 10 degrees Celsius, the two forms agree to 0.1 arcminute.

**How it fits:** Call it after [equatorial_to_horizontal](#equatorial_to_horizontal) to add the lift of the air. Use [refraction_from_apparent](#refraction_from_apparent) for the reverse.

**Sources:** published; works: saemundsson1986; method: `docs/methods/refraction.md#refraction_from_true`; gap: the only named source (Saemundsson 1986) was not read; fitted constants.

## Events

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

**Method:** It samples the height of the body through the day and refines each crossing of the standard altitude.

**More detail:** A body rises when its altitude passes up through a chosen "standard altitude", and it sets when it passes down. It transits when its hour angle is zero. The code takes 25 hourly samples through the UT1 day. It then halves each bracket by [bisection](https://en.wikipedia.org/wiki/Bisection_method) until it is shorter than 2^-30 day (about 80 microseconds). Two crossings inside one hour can be missed. The result is `None` for an event that does not happen, such as the Sun in polar night. It is not an error.

**How it fits:** It is the engine under [sun_rise_set](#sun_rise_set), [twilight](#twilight) and [moon_rise_set](#moon_rise_set). It uses [greenwich_apparent_sidereal_time](#greenwich_apparent_sidereal_time) inside. Call it yourself only for a body that has no ready function.

**Sources:** algorithm; works: none; method: `docs/methods/riseset.md#rise_transit_set`; gap: no source named; no derivation yet.

### `sun_rise_set`

**In plain words:** Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place.

**Inputs:**
- `jd_ut1_start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `longitude`: longitude, in radians. East is positive. At most 2 pi in size.

**Result:** a `DayEvents` with `rise`, `transit` and `set` as UT1 Julian days. Near the poles, in polar day or night, `rise` and `set` can be `None`.

**It fails when:** an input is not a number or is outside its range, or the Sun position has no value.

**Method:** It calls `rise_transit_set` with the Sun and the standard altitude of -50 arcminutes.

**More detail:** The [sunrise and sunset](https://en.wikipedia.org/wiki/Sunrise) of the Sun is the moment when its upper edge meets the horizon. The standard altitude is -50 arcminutes. It is made of about 34 arcminutes of [refraction](https://en.wikipedia.org/wiki/Atmospheric_refraction) and about 16 arcminutes for the radius of the Sun. The transit is solar noon, when the Sun is highest. Near the poles the Sun may stay up or down all day ([polar night](https://en.wikipedia.org/wiki/Polar_night)). Then `rise` and `set` are `None`.

**How it fits:** It calls [rise_transit_set](#rise_transit_set) with the Sun from [sun_position](#sun_position). For dawn and dusk use [twilight](#twilight). For the Moon use [moon_rise_set](#moon_rise_set).

**Sources:** algorithm; works: meeus; method: `docs/methods/sun_events.md#sun_rise_set`; gap: the only named source (Meeus) was not read.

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

**Method:** It calls `rise_transit_set` with the Sun, at the depression that you chose.

**More detail:** [Twilight](https://en.wikipedia.org/wiki/Twilight) is the light of the sky when the Sun is just below the horizon. The kind sets how far below. Civil is 6 degrees: you can still read outside. Nautical is 12 degrees: the horizon at sea is hard to see. Astronomical is 18 degrees: the sky is fully dark. The function finds the moments when the centre of the Sun crosses that depression. `rise` is dawn and `set` is dusk. At high latitudes in summer the sky may not get that dark, and the events are `None`.

**How it fits:** It is like [sun_rise_set](#sun_rise_set) with a deeper altitude. Both call [rise_transit_set](#rise_transit_set).

**Sources:** algorithm; works: none; method: `docs/methods/sun_events.md#twilight`; gap: no source named; no derivation yet.

### `moon_rise_set`

**In plain words:** Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. The Moon can rise late, so a day can have no moonrise.

**Inputs:**
- `jd_ut1_start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `longitude`: longitude, in radians. East is positive. At most 2 pi in size.

**Result:** a `DayEvents` with `rise`, `transit` and `set`. A missing event is `None`.

**It fails when:** an input is not a number or is outside its range, or the Moon state is not finite.

**Method:** It calls `rise_transit_set` with the position of the Moon.

**More detail:** The Moon moves east against the stars, so it rises about 50 minutes later each day. Some days have no moonrise or no moonset. The standard altitude is not fixed. It is `0.7275 parallax - 0.5667 degree`, with the parallax of the Moon at that time. This covers the [parallax](https://en.wikipedia.org/wiki/Parallax) of the Moon and the [refraction](https://en.wikipedia.org/wiki/Atmospheric_refraction) of the air, and the size of the disc. The parallax changes with the distance of the Moon.

**How it fits:** It calls [rise_transit_set](#rise_transit_set) with the Moon from [moon_position](#moon_position). [sun_rise_set](#sun_rise_set) is the Sun version.

**Sources:** algorithm; works: meeus; method: `docs/methods/moon_events.md#moon_rise_set`; gap: the only named source (Meeus) was not read.

### `sun_times`

**In plain words:** Gives sunrise, solar noon, sunset, the three kinds of dawn and dusk, and the length of the day for one date and place, in one record. In Rust it is `ricemath_sky::whole_task::sun_times`, not at the crate root. C, WebAssembly, Python, Go (`sky.SunTimes`), Perl (`sun_times`), R (`sun_times`) and MATLAB/Octave (`ricemath.sky.sun_times`) have it too. C, WebAssembly and Python take plain numbers: a caller with measured inputs uses `sun_rise_set_u` and `twilight_u`.

**Inputs:**
- `year`, `month`, `day`: a real calendar date.
- `utc_offset_hours`: the clock offset from UTC, with summer time in it (London in June: 1). From -14 to 14.
- `latitude_deg`: latitude in degrees, north positive. From -90 to 90.
- `longitude_deg`: longitude in degrees, east positive. From -180 to 180.

**Result:** a `SunTimes` with `sunrise`, `noon`, `sunset`, `civil_dawn`, `civil_dusk`, `nautical_dawn`, `nautical_dusk`, `astronomical_dawn` and `astronomical_dusk` as local clock hours from 0 to 24 (`None` when the event does not happen), `day_length` in hours, `kind` (`Normal`, `PolarDay` or `PolarNight`) and `delta_t` in seconds. `sun_times_u` takes a `Measured` latitude and longitude.

**It fails when:** the date does not exist, or an input is NaN, infinite or outside its range. The error names the argument.

**Method:** It calls `sun_rise_set` and `twilight` and changes the Julian days to local hours. UTC is used as UT1; the difference is less than 1 second.

**More detail:** The horizon is flat and the refraction is normal. Mountains and weather change the real time by minutes.

**How it fits:** It joins [sun_rise_set](#sun_rise_set) and [twilight](#twilight) so that no one must select and join them.

**Sources:** definition; works: none; method: `docs/methods/whole_task.md#sun_times`; complete.

## Illumination and phases

### `phase_angle`

**In plain words:** Tells you the angle Sun-Moon-Earth, seen from the Moon. It is small when the Moon looks full and large when it looks new.

**Inputs:**
- `elongation`: angle between the Sun and the Moon in the sky, in radians. From 0 to pi.
- `sun_distance_km`: distance from the Earth to the Sun, in kilometres. Above 0.
- `moon_distance_km`: distance from the Earth to the Moon, in kilometres. Above 0.

**Result:** the phase angle, in radians, from 0 to pi.

**It fails when:** an input is not a number, `elongation` is outside 0 to pi, or a distance is not above 0.

**Method:** It solves the triangle Earth-Moon-Sun.

**More detail:** The phase angle is the angle at the Moon between the Sun and the Earth. At full Moon you look at the Moon with the Sun behind you, and the angle is near 0. At new Moon the Sun is behind the Moon, and the angle is near pi. The code solves the triangle Earth-Moon-Sun: `atan2(R sin(psi), Delta - R cos(psi))`. Here `psi` is the [elongation](https://en.wikipedia.org/wiki/Elongation_(astronomy)), `R` is the Sun distance and `Delta` is the Moon distance. Both distances must be in kilometres.

**How it fits:** Get the elongation from [angular_separation](#angular_separation). Pass the result to [illuminated_fraction](#illuminated_fraction). [moon_illumination](#moon_illumination) does all of it from a date.

**Sources:** derived; works: none; method: `docs/methods/illumination.md#phase_angle`; complete.

### `illuminated_fraction`

**In plain words:** Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). You need it to draw the Moon or to say how bright the night is.

**Inputs:**
- `phase_angle`: phase angle, in radians. From 0 to pi.

**Result:** the lit fraction, from 0 to 1.

**It fails when:** `phase_angle` is not a number, or it is outside 0 to pi.

**Method:** It evaluates (1 + cos of the phase angle) divided by 2.

**More detail:** The lit part of the disc is the [phase angle](https://en.wikipedia.org/wiki/Phase_angle_(astronomy)) seen from the Moon. The fraction is `(1 + cos i) / 2`. The code uses the equal form `cos(i / 2)^2`, because the first form loses digits when `i` is near pi. At phase angle 0 the fraction is 1 (full Moon). At pi it is 0 (new Moon). At pi/2 it is one half.

**How it fits:** Feed it the output of [phase_angle](#phase_angle). [moon_illumination](#moon_illumination) gives the same number from a date.

**Sources:** derived; works: none; method: `docs/methods/illumination.md#illuminated_fraction`; complete.

### `bright_limb_angle`

**In plain words:** Tells you which way the lit edge of the Moon points in the sky. You need it to draw the Moon with the right tilt.

**Inputs:**
- `sun_right_ascension`: right ascension of the Sun, in radians.
- `sun_declination`: declination of the Sun, in radians. From -pi/2 to pi/2.
- `moon_right_ascension`: right ascension of the Moon, in radians.
- `moon_declination`: declination of the Moon, in radians. From -pi/2 to pi/2.

**Result:** the angle of the lit edge, in radians. It is measured from the north point of the Moon to the east.

**It fails when:** an input is not a number, or a declination is outside -pi/2 to pi/2.

**Method:** It uses a formula of spherical trigonometry on the positions of the Sun and the Moon.

**More detail:** The bright limb is the lit edge of the Moon. This angle says where on the disc the lit edge points. It is the [position angle](https://en.wikipedia.org/wiki/Position_angle) of the middle of the lit part, from the north point of the disc towards the east, in 0 up to 2 pi. The code uses a formula of spherical trigonometry on the right ascensions and declinations of the Sun and the Moon. When the two directions coincide or are opposite, the angle has no single value.

**How it fits:** Take the positions from [sun_position](#sun_position) and [moon_position](#moon_position). For the amount of light, use [illuminated_fraction](#illuminated_fraction).

**Sources:** textbook; works: meeus; method: `docs/methods/illumination.md#bright_limb_angle`; gap: the only named source (Meeus) was not read; no derivation yet.

### `moon_illumination`

**In plain words:** Tells you how lit the Moon is at a given time. It gives the elongation, the phase angle and the lit fraction in one call.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `MoonIllumination` with `elongation`, `phase_angle` (both in radians) and `illuminated_fraction` (from 0 to 1).

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It finds the Sun and the Moon with `sun_position` and `moon_position`, then it finds the phase from the angle between them.

**More detail:** It gives the three numbers that describe the lit Moon at one TT time. The code finds the Sun and the Moon with [sun_position](#sun_position) and [moon_position](#moon_position). The [elongation](https://en.wikipedia.org/wiki/Elongation_(astronomy)) is the angle between them. The phase angle follows from the distances, and the lit fraction from the phase angle. All angles are in radians. The fraction is in 0 to 1.

**How it fits:** It combines [angular_separation](#angular_separation), [phase_angle](#phase_angle) and [illuminated_fraction](#illuminated_fraction). To find when a phase happens, use [next_moon_quarter](#next_moon_quarter).

**Sources:** algorithm; works: meeus; method: `docs/methods/phases.md#moon_illumination`; gap: the only named source (Meeus) was not read.

### `next_moon_quarter`

**In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0. The search needs up to ten more days inside that range.

**Result:** a `MoonQuarter` with `quarter` (`New`, `FirstQuarter`, `Full` or `LastQuarter`) and `jd_tt`, the time of the event in TT.

**It fails when:** `jd_tt` is not a number, the search leaves the range, or the search finds no quarter in ten days.

**Method:** It steps forward in time and then bisects, which means it halves the search window, until the Moon and Sun longitudes have the angle of the quarter.

**More detail:** The principal phases are set by the angle between the Sun and the Moon along the ecliptic. It is 0 at new Moon, pi/2 at first quarter, pi at full Moon and 3 pi/2 at last quarter. The code steps forward in steps of one day until the angle crosses the next multiple of pi/2. It then halves the window by [bisection](https://en.wikipedia.org/wiki/Bisection_method) until it is shorter than 2^-30 day. The search covers up to ten days. The time is in TT.

**How it fits:** Pass the TT time to [ut1_from_tt](#ut1_from_tt) and then to [calendar_date](#calendar_date) to show it. [moon_illumination](#moon_illumination) tells you how lit the Moon is at a time you choose.

**Sources:** algorithm; works: meeus; method: `docs/methods/phases.md#next_moon_quarter`; gap: the only named source (Meeus) was not read.

## The uncertain form of each function

This table lists, for each function, the uncertain form, the limits that give a `near_limit` warning and the jumps where an output is unavailable. A function in this table with "plain numbers only" has no uncertain form. The way to call it is in the [guide](../guide/numbers-with-an-uncertainty.md).

| Function | Uncertain form | Limits that give a warning | Corners and unavailable outputs |
|---|---|---|---|
| julian_day | `julian_day_u`: only `day` takes a standard deviation; `year` and `month` stay plain. | `day` near its range. | none. |
| calendar_date | none: plain numbers only (integer year and month). | none. | none. |
| delta_t | `delta_t_u`. | `year` near -9999 or 9999. | corners at 1900, 1920, 1941, 1961, 1986, 2005, 2050 and 2150: a small step gives a warning, a larger step makes the only output unavailable (an error). |
| tt_from_ut1 | `tt_from_ut1_u`. | finite inputs only. | none (linear). |
| ut1_from_tt | `ut1_from_tt_u`. | finite inputs only. | none (linear). |
| mean_obliquity, nutation | `mean_obliquity_u`, `nutation_u`. | `jd_tt` beyond 365250 days from J2000. | none. |
| ecliptic_to_equatorial, equatorial_to_ecliptic, equatorial_to_horizontal, horizontal_to_equatorial, parallactic_angle | `_u` forms with the same names. | a latitude or declination within 2 standard deviations of pi/2. | azimuth and hour angle at the zenith or a pole: unavailable when an input has a standard deviation above 0. |
| greenwich_mean_sidereal_time, greenwich_apparent_sidereal_time | `_u` forms with the same names. | `jd_ut1` beyond its range. | none; a wrapped angle changes by a whole turn only. |
| angular_separation | `angular_separation_u`. | latitudes near pi/2. | a separation of 0: unavailable when an input has a standard deviation above 0. |
| sun_position, equation_of_time, sun_hour_angle, sun_horizontal | `_u` forms with the same names, in module `sun`. | `jd_tt`, `jd_ut1`, `delta_t` and `latitude` near their ranges. | none; the azimuth is unavailable at the zenith. |
| moon_position, moon_topocentric, moon_horizontal | `_u` forms with the same names. | `jd_tt`, `jd_ut1`, `delta_t`, `latitude` and `height_m` near their ranges. | none; the azimuth is unavailable at the zenith. |
| geocentric_observer, topocentric_equatorial | `_u` forms with the same names. | `declination`, `distance_km`, `latitude` and `height_m` near their ranges. | none. |
| refraction_from_apparent, refraction_from_true | `_u` forms with the same names. | altitude, pressure and temperature near their ranges. | corner where the raw refraction crosses 0 near the zenith; the step is 0, so the result has a warning. |
| moon_rise_set, sun_rise_set, twilight | `_u` forms with the same names. | `jd_ut1_start`, `delta_t`, `latitude` and `longitude` near their ranges. | an event within 2 standard deviations of the edge of the day: that output is unavailable. |
| next_solar_longitude, next_moon_quarter | `_u` forms with the same names. | `jd_tt` near its range. | an event within 2 standard deviations of the start day: unavailable. |
| next_moon_apsis, next_moon_node, next_lunar_eclipse, next_solar_eclipse | `_u` forms with the same names. | `jd_tt` near its range. | an event within 2 standard deviations of the start day: an error. The standard deviation is 0 otherwise. |
| moon_illumination, lunar_shadow_radii, illuminated_fraction, phase_angle, bright_limb_angle | `_u` forms with the same names. | `jd_tt`, distances and angles near their ranges. | none; the elongation has no slope at a lunar latitude of 0 with equal longitudes. |
| next_apsis_kepler | `next_apsis_kepler_u`. | orbit elements near their ranges. | the time jumps by one period within 2 standard deviations of the apsis: unavailable. |
| precess_equatorial, equatorial_to_galactic, galactic_to_equatorial | `_u` forms with the same names. | a declination near pi/2. | none. |

JavaScript, Excel and Fortran have the form with an uncertainty for each function in this table. In JavaScript, call the same name with `{ value, stdDev }` records. In Excel, use the function with the ending `_U`. In Fortran, call the same `sky_` name with `measured` arguments; the subroutine `sky_<name>_m` is the specific form. For the event functions (`next_moon_quarter`, `next_moon_apsis`, `next_moon_node`, `next_lunar_eclipse`, `next_solar_eclipse`, `next_apsis_kepler`), the result of a call with an uncertainty is the event time (`next_apsis_kepler` also gives the distance). The kind, the node direction and the other whole-number fields are not in that result. A function that takes a callback has no form with an uncertainty in these languages and is not in this table.
| local_solar_eclipse, day_of_week, rise_transit_set, constellation_at, constellation_at_b1875 | none: plain numbers only. | none. | none. |

All other functions take plain numbers only.

## Numbers with an uncertainty (Rust)

The types `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` are shared by the ricemath libraries: they come from `ricemath-core` and are exported again at `ricemath_sky::uncertain`.

Each function below has a form that takes a number with a standard deviation for each input and gives a result with a standard deviation. The plain call does not change. In Rust, `name_u` takes one `Measured` for each input, in the same order, and `name_propagate` takes arrays and an optional correlation matrix and also gives the gradient. The value of the result is the plain result, bit for bit. A standard deviation of 0 is an exact input.

```rust
use ricemath_sky::uncertain::Measured;
let m = |v, s| Measured::new(v, s).unwrap();
let separation = ricemath_sky::frames::angular_separation_u(m(1.0, 1e-6), m(0.2, 1e-6), m(1.3, 1e-6), m(0.4, 1e-6)).unwrap();
println!("{separation}");
```

Functions with this form: mean_obliquity, nutation, ecliptic_to_equatorial, equatorial_to_ecliptic, equatorial_to_horizontal, horizontal_to_equatorial, parallactic_angle, greenwich_mean_sidereal_time, greenwich_apparent_sidereal_time, angular_separation, precess_equatorial, equatorial_to_galactic, galactic_to_equatorial, phase_angle, illuminated_fraction, bright_limb_angle, next_apsis_kepler, moon_position, moon_topocentric, moon_horizontal.

**Java:** the Java package has the same form: each in-scope method has an overload with `Measured` arguments that returns a `MeasuredResult`. The plain Java calls do not change.

**Warning near a limit:** when the value plus or minus 2 standard deviations leaves the range of an input (a declination or latitude beyond pi/2, a phase angle outside 0 to pi, a distance below 0, a Julian day beyond 365250 days from J2000), the result is complete and has a `near_limit` warning that names the input.

**Sun:** sun_position, equation_of_time, sun_hour_angle and sun_horizontal also have this form, in the module `sun`. They have no seam. The azimuth is unavailable at the zenith when an input has a standard deviation above 0. 

**Rise and set, phases:** moon_rise_set (module `moon_events`), sun_rise_set, twilight and next_solar_longitude (module `sun_events`), and moon_illumination, next_moon_quarter, next_moon_apsis, next_moon_node, next_lunar_eclipse, next_solar_eclipse and lunar_shadow_radii (module `phases`) also have this form. An event time from a search has the implicit derivative of the equation that the search solves. The start day only selects the event, so its slope is 0. A rise, transit or set within 2 standard deviations of the edge of the day, and a quarter or a solar longitude within 2 standard deviations of the start day, is a jump: that output is unavailable, with a reason. For the apsis, the node and the two eclipses the start day only selects the event, so every standard deviation is 0, and an event within 2 standard deviations of the start day is a jump (an error). local_solar_eclipse is not in this form yet.

**Corners:** these functions have no seam. Every piece is smooth, and a wrapped angle jumps by a whole turn only.

**Outputs that are unavailable:** at a point where an output has no single slope (the zenith for azimuth and altitude, a separation of 0, a pole for an angle of longitude) an output with an input of standard deviation above 0 is unavailable, with a reason that names the input. A function with one output gives an error.

## New in Fortran and COBOL: constellations and the local solar eclipse

Three functions of the C library are now in the Fortran and COBOL folders: `constellation_at`, `constellation_at_b1875` and `local_solar_eclipse`. Angles are in radians, times are TT Julian days, `delta_t` is in seconds and `height_m` is in metres. An invalid input gives an error that names it (`declination`, `latitude`, `height_m`, `boundaries`). The inputs, results and errors are on `fortran/README.md` and `cobol/README.md`.

Example (Fortran), with the real output:

```fortran
call sky_constellation_at_b1875(1.0_c_double, 0.5_c_double, rows, c, err)
print *, sky_constellation_label(c)
```

For a table of one row, `0.0, 6.0, -1.5, Nea`, this prints `Nea`. A declination of 2.0 gives an error with `err%field` equal to `declination`.

## Numbers with an uncertainty (COBOL)

In COBOL, each function that has the Rust form above has a program with the ending `-U`, for example `sky-delta-t-u` for `rm_sky_delta_t`. It takes the values and the standard deviations as two tables, in the order of the plain inputs, and gives a table of values, standard deviations and slopes. The plain call does not change. A note field for each output is empty, shows `near_limit: <input>` (the status is still 0 and the result is complete) or `unavailable: <reason>`. A bad standard deviation gives an error that names `std_dev`. See `cobol/README.md` and `cobol/examples/uncertain.cob`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
