# Ada library: tests

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sky/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sky/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sky/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sky/blob/main/docs/pages/under-construction.md#vb)

The gate builds the AUnit tests in `ada/tests` in a new folder and runs them from `ada/` (`ada/run_tests.sh`). It needs `gprbuild` and `aunit.gpr` on `GPR_PROJECT_PATH`; the default folders `/usr/share/gpr`, `/usr/local/share/gpr` and `$HOME/.local/share/gpr` are added when they are not there. A missing tool, a build error or a failed test fails the gate step.

Float (f32) event times: the spacing of a Julian day in f32 is 0.125 to 0.25 day, so a Float event time is checked against `2*epsilon*abs(o)` only for rows whose Julian-day input (a1) is exact in f32; the latitude and longitude inputs are rounded to f32 and are not tested for exactness.

Float event times resolve to the f32 spacing at their value (about 0.25 day near Julian day 2.46 million, so the bound 2*epsilon*abs(o) is larger than that step); Long_Float keeps the f64 bounds of every row.

The Float search samples each hour, but these sample times round to steps of 0.25 day. When a rise and a set are closer than one step (a very short night or a very short day), Float can report no event. Use `Long_Float` for these dates.

## Use from source

The package is not on the Alire index yet. Use the library from a clone of the repository:

1. Add `with "/path/to/ricemath-sky/ada/ricemath_sky.gpr";` to your own project file.
2. Build with `gprbuild -P your_project.gpr`.

When the package is on the Alire index, `alr with ricemath_sky` adds it.

## Plain call

```ada
R : constant Refr.Result := Refr.Refraction_From_Apparent (0.1, 1010.0, 10.0);
```

## Numbers with an uncertainty

Each input becomes one `Measured` number `(value, std_dev)`, in the same order as the plain call.

```ada
P : constant Refr.Propagated :=
  Refr.Refraction_From_Apparent ((0.1, 0.001), (1010.0, 1.0), (10.0, 0.5));
V : constant Long_Float := Refr.U.Value (P);   --  same bits as the plain call
S : constant Long_Float := P.Std_Dev;
```

Read the note with `Refr.U.Image (P.Note)`: an empty text, `near_limit: <input>` (the result is complete and no exception is raised), or `unavailable: <reason>` (`Value` raises `Binding_Error`). A bad std_dev (negative, infinite or NaN) or an error of the core raises `Binding_Error`; the message names std_dev. Plain calls do not change.

Written so far: the refraction pair, the six `Time` functions, the `Frames` functions (all in the C header's first group), `Sun.Sun_Position` (a record of five `Propagated` outputs), `Illumination` (`Phase_Angle`, `Illuminated_Fraction`, `Bright_Limb_Angle`) and `Galactic_To_Equatorial`. `Bright_Limb_Angle` raises `Binding_Error` (unavailable) when the Sun and the Moon are in the same or the opposite direction and an input has std_dev > 0. Part 1 of the rest: `Sun.Equation_Of_Time`, `Sun.Sun_Hour_Angle`, `Sun.Sun_Horizontal`, `Moon.Moon_Position` (a record of seven `Propagated` outputs), `Moon.Moon_Topocentric`, `Moon.Moon_Horizontal`, `Parallax.Geocentric_Observer`, `Parallax.Topocentric_Equatorial` and `Phases.Moon_Illumination` (three outputs). The value has the bits of the plain call. These functions have no closed gradient in Ada: the gradient is a central difference with one Richardson step of the plain call (`Uncertain.Num_Propagate`), with the whole-turn jump of an angle removed. The std_dev uses the full gradient and the correlation matrix. The horizontal functions raise `Binding_Error` (unavailable) at the zenith when an input has std_dev > 0.

Done in part 2: `Phases.Lunar_Shadow_Radii`, `Next_Moon_Apsis`, `Next_Moon_Node`, `Next_Lunar_Eclipse`, `Next_Solar_Eclipse` (the start day only selects the event, so the slope is 0; unavailable when the event changes within 2 standard deviations of it), and `Planet_Events.Next_Apsis_Kepler` with a `Measured` for the time and for each orbit element (`Orbit_Measured`); the time has the note Unavailable where it jumps by one period within 2 standard deviations of the apsis (the seam of the Rust core).

The user page `docs/pages/ada-uncertainty.md` lists every function with a `Measured` overload, each with a plain call and a call with an uncertainty. `tools/gen_ada_uncertainty_docs.py` writes it; do not edit it by hand.

## Functions

Each function below is in a generic package. Make the packages once, as in this setup. Every function returns a result record with `Ok`, `Value` and `Fault`.

```ada
with Ricemath_Sky.Types;
with Ricemath_Sky.Time;
with Ricemath_Sky.Frames;
with Ricemath_Sky.Refraction;
with Ricemath_Sky.Sun_Events;
with Ricemath_Sky.Moon_Events;
with Ricemath_Sky.Phases;

package Sky is new Ricemath_Sky.Types (Long_Float);
package Clock is new Ricemath_Sky.Time (Long_Float, Sky);
package F is new Ricemath_Sky.Frames (Long_Float, Sky);
package Refr is new Ricemath_Sky.Refraction (Long_Float, Sky);
package Sun_Ev is new Ricemath_Sky.Sun_Events (Long_Float, Sky);
package Rs renames Sun_Ev.Rs;
package Moon_Ev is new Ricemath_Sky.Moon_Events (Long_Float, Sky);
package Ph is new Ricemath_Sky.Phases (Long_Float, Sky);
```

In the examples, `Put (Name, V)` writes `Name = V` with six digits after the point. `Jd` is `2_461_024.5`, `Dt` is `69.0` seconds, `Lat` is `0.8988` and `Lon` is `-0.0017` radians (51.5 degrees north, 0.1 degrees west).

### `Calendar_Date`

**In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

**Call:**

```ada
R : constant Clock.Date_Results.Result := Clock.Calendar_Date (Jd);
```

**Inputs:**
- `Jd`: Julian day, in days. It must give a year from -9999 to 9999.

**Result:** a `CalendarDate` with `Year`, `month` and `day`. The day has the fraction of the day. In Ada, `R.Ok` is `True` and `R.Value` has the result. `Value` is a `Sky.Calendar_Date` (`Year`, `Month`, `Day`).

**It fails when:** `Jd` is not a number, or it is outside the years -9999 to 9999. Then `R.Ok` is `False` and `R.Fault` holds the error. Read it with `Ricemath_Sky.Error_Text (R.Fault)`. No exception is raised.

### `Delta_T`

**In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

**Call:**

```ada
R : constant Clock.Real_Results.Result := Clock.Delta_T (Year);
```

**Inputs:**
- `Year`: year with a fraction (2026.5 is the middle of 2026). From -9999 to 9999.

**Result:** Delta T, in seconds (TT minus UT1). In Ada, `R.Ok` is `True` and `R.Value` has the result. `Value` is a `Long_Float`.

**It fails when:** `Year` is not a number, or it is outside -9999 to 9999. Then `R.Ok` is `False` and `R.Fault` holds the error. Read it with `Ricemath_Sky.Error_Text (R.Fault)`. No exception is raised.

### `Tt_From_Ut1`

**In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

**Call:**

```ada
R : constant Clock.Real_Results.Result := Clock.Tt_From_Ut1 (Jd_Ut1, Delta_T);
```

**Inputs:**
- `Jd_Ut1`: Julian day in UT1, in days.
- `Delta_T`: TT minus UT1, in seconds. At most 1000000 in size.

**Result:** the Julian day in TT, in days. In Ada, `R.Ok` is `True` and `R.Value` has the result. `Value` is a `Long_Float`.

**It fails when:** `Jd_Ut1` is not a number, or `Delta_T` is not a number or is larger than 1000000 seconds in size. Then `R.Ok` is `False` and `R.Fault` holds the error. Read it with `Ricemath_Sky.Error_Text (R.Fault)`. No exception is raised.

### `Ut1_From_Tt`

**In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

**Call:**

```ada
R : constant Clock.Real_Results.Result := Clock.Ut1_From_Tt (Jd_Tt, Delta_T);
```

**Inputs:**
- `Jd_Tt`: Julian day in TT, in days.
- `Delta_T`: TT minus UT1, in seconds. At most 1000000 in size.

**Result:** the Julian day in UT1, in days. In Ada, `R.Ok` is `True` and `R.Value` has the result. `Value` is a `Long_Float`.

**It fails when:** `Jd_Tt` is not a number, or `Delta_T` is not a number or is larger than 1000000 seconds in size. Then `R.Ok` is `False` and `R.Fault` holds the error. Read it with `Ricemath_Sky.Error_Text (R.Fault)`. No exception is raised.

Example:

```ada
D  : constant Clock.Date_Results.Result := Clock.Calendar_Date (Jd);
T  : constant Clock.Real_Results.Result := Clock.Delta_T (2026.5);
Tt : constant Clock.Real_Results.Result := Clock.Tt_From_Ut1 (Jd, Dt);
Ut : constant Clock.Real_Results.Result := Clock.Ut1_From_Tt (Tt.Value, Dt);
```

Output:

```text
year = 2025 month = 12
day = 15.000000
delta_t = 75.382380
jd_tt = 2461024.500799
jd_ut1 = 2461024.500000
```

### `Mean_Obliquity`

**In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

**Call:**

```ada
R : constant F.Real_Results.Result := F.Mean_Obliquity (Jd_Tt);
```

**Inputs:**
- `Jd_Tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** the mean tilt of the axis, in radians. It is about 0.409 radians. In Ada, `R.Ok` is `True` and `R.Value` has the result. `Value` is a `Long_Float`.

**It fails when:** `Jd_Tt` is not a number, or it is more than 365250 days from J2000.0. Then `R.Ok` is `False` and `R.Fault` holds the error. Read it with `Ricemath_Sky.Error_Text (R.Fault)`. No exception is raised.

### `Nutation`

**In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

**Call:**

```ada
R : constant F.Nutation_Results.Result := F.Nutation (Jd_Tt);
```

**Inputs:**
- `Jd_Tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `Nutation` with `Longitude` and `Obliquity`, both small angles in radians. In Ada, `R.Ok` is `True` and `R.Value` has the result. `Value` is a `Sky.Nutation` (`Longitude`, `Obliquity`).

**It fails when:** `Jd_Tt` is not a number, or it is more than 365250 days from J2000.0. Then `R.Ok` is `False` and `R.Fault` holds the error. Read it with `Ricemath_Sky.Error_Text (R.Fault)`. No exception is raised.

### `Ecliptic_To_Equatorial`

**In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

**Call:**

```ada
R : constant F.Equatorial_Results.Result := F.Ecliptic_To_Equatorial (Longitude, Latitude, Obliquity);
```

**Inputs:**
- `Longitude`: ecliptic longitude, in radians. Any finite number.
- `Latitude`: ecliptic latitude, in radians. From -pi/2 to pi/2.
- `Obliquity`: tilt of the axis, in radians. From -pi/2 to pi/2. Use `mean_obliquity`.

**Result:** an `Equatorial` with `right_ascension` (0 up to 2 pi) and `Declination`, in radians. In Ada, `R.Ok` is `True` and `R.Value` has the result. `Value` is a `Sky.Equatorial` (`Right_Ascension`, `Declination`).

**It fails when:** an input is not a number, `Latitude` is outside -pi/2 to pi/2, or `Obliquity` is outside -pi/2 to pi/2. Then `R.Ok` is `False` and `R.Fault` holds the error. Read it with `Ricemath_Sky.Error_Text (R.Fault)`. No exception is raised.

### `Equatorial_To_Horizontal`

**In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

**Call:**

```ada
R : constant F.Horizontal_Results.Result := F.Equatorial_To_Horizontal (Hour_Angle, Declination, Latitude);
```

**Inputs:**
- `Hour_Angle`: hour angle of the body, in radians. Any finite number.
- `Declination`: declination of the body, in radians. From -pi/2 to pi/2.
- `Latitude`: latitude of the observer, in radians. From -pi/2 to pi/2.

**Result:** a `Horizontal` with `azimuth` (0 up to 2 pi, from the north to the east) and `Altitude`, in radians. In Ada, `R.Ok` is `True` and `R.Value` has the result. `Value` is a `Sky.Horizontal` (`Azimuth`, `Altitude`).

**It fails when:** an input is not a number, or `Declination` or `Latitude` is outside -pi/2 to pi/2. Then `R.Ok` is `False` and `R.Fault` holds the error. Read it with `Ricemath_Sky.Error_Text (R.Fault)`. No exception is raised.

### `Greenwich_Mean_Sidereal_Time`

**In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

**Call:**

```ada
R : constant F.Real_Results.Result := F.Greenwich_Mean_Sidereal_Time (Jd_Ut1);
```

**Inputs:**
- `Jd_Ut1`: Julian day in UT1, in days. Within 365250 days of J2000.0.

**Result:** the mean sidereal time at Greenwich, in radians, from 0 up to 2 pi. In Ada, `R.Ok` is `True` and `R.Value` has the result. `Value` is a `Long_Float`.

**It fails when:** `Jd_Ut1` is not a number, or it is more than 365250 days from J2000.0. Then `R.Ok` is `False` and `R.Fault` holds the error. Read it with `Ricemath_Sky.Error_Text (R.Fault)`. No exception is raised.

### `Greenwich_Apparent_Sidereal_Time`

**In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

**Call:**

```ada
R : constant F.Real_Results.Result := F.Greenwich_Apparent_Sidereal_Time (Jd_Ut1, Jd_Tt);
```

**Inputs:**
- `Jd_Ut1`: Julian day in UT1, in days. Within 365250 days of J2000.0.
- `Jd_Tt`: the same instant in TT, in days. Within 365250 days of J2000.0.

**Result:** the apparent sidereal time at Greenwich, in radians, from 0 up to 2 pi. In Ada, `R.Ok` is `True` and `R.Value` has the result. `Value` is a `Long_Float`.

**It fails when:** `Jd_Ut1` or `Jd_Tt` is not a number, or is more than 365250 days from J2000.0. Then `R.Ok` is `False` and `R.Fault` holds the error. Read it with `Ricemath_Sky.Error_Text (R.Fault)`. No exception is raised.

### `Angular_Separation`

**In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

**Call:**

```ada
R : constant F.Real_Results.Result := F.Angular_Separation (Ra1, Dec1, Ra2, Dec2);
```

**Inputs:**
- `Ra1`, `Ra2`: right ascensions of the two points, in radians. Any finite number.
- `Dec1`, `Dec2`: declinations of the two points, in radians. From -pi/2 to pi/2.

**Result:** the angle between the two points, in radians, from 0 to pi. In Ada, `R.Ok` is `True` and `R.Value` has the result. `Value` is a `Long_Float`.

**It fails when:** an input is not a number, or a declination is outside -pi/2 to pi/2. Then `R.Ok` is `False` and `R.Fault` holds the error. Read it with `Ricemath_Sky.Error_Text (R.Fault)`. No exception is raised.

Example:

```ada
Eps : constant F.Real_Results.Result := F.Mean_Obliquity (Jd);
N   : constant F.Nutation_Results.Result := F.Nutation (Jd);
Eq  : constant F.Equatorial_Results.Result :=
  F.Ecliptic_To_Equatorial (1.0, 0.1, Eps.Value);
Hz  : constant F.Horizontal_Results.Result :=
  F.Equatorial_To_Horizontal (0.5, 0.2, Lat);
G   : constant F.Real_Results.Result := F.Greenwich_Mean_Sidereal_Time (Jd);
A   : constant F.Real_Results.Result :=
  F.Greenwich_Apparent_Sidereal_Time (Jd, Jd + Dt / 86_400.0);
S   : constant F.Real_Results.Result := F.Angular_Separation (0.0, 0.0, 0.5, 0.5);
```

Output:

```text
mean_obliquity = 0.409034
nutation longitude = 0.000022
nutation obliquity = 0.000040
right_ascension = 0.935040
declination = 0.438518
azimuth = 3.849114
altitude = 0.762765
gmst = 1.464416
gast = 1.464436
separation = 0.691718
```

### `Refraction_From_True`

**In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

**Call:**

```ada
R : constant Refr.Result := Refr.Refraction_From_True (Altitude, Pressure_Hpa, Temperature_C);
```

**Inputs:**
- `Altitude`: the true height above the horizon, in radians. From -2 degrees to pi/2.
- `Pressure_Hpa`: air pressure, in hectopascals. Zero or more.
- `Temperature_C`: air temperature, in degrees Celsius. Above -273.

**Result:** the lift by the air, in radians. In Ada, `R.Ok` is `True` and `R.Value` has the result. `Value` is a `Long_Float`.

**It fails when:** an input is not a number, `Altitude` is outside its range, `Pressure_Hpa` is below 0, or `Temperature_C` is not above -273. Then `R.Ok` is `False` and `R.Fault` holds the error. Read it with `Ricemath_Sky.Error_Text (R.Fault)`. No exception is raised.

Example:

```ada
R : constant Refr.Result := Refr.Refraction_From_True (0.1, 1010.0, 10.0);
```

Output:

```text
refraction = 0.002533
```

### `Rise_Transit_Set`

**In plain words:** Finds when any body rises, crosses the meridian and sets in one day at one place. You need it for a body that the library has no ready function for. You give the body as a small function.

**Call:**

```ada
R : constant Rs.Events_Results.Result := Rs.Rise_Transit_Set (Jd_Ut1_Start, Delta_T, Latitude, Longitude, Body_At);
```

**Inputs:**
- `Jd_Ut1_Start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `Delta_T`: TT minus UT1, in seconds. At most 1000000 in size.
- `Latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `Longitude`: longitude, in radians. East is positive. At most 2 pi in size.
- `Body_At`: a function that gives a `BodyState` (right ascension, declination and the standard altitude of the event) for a TT time.

**Result:** a `DayEvents` with `rise`, `transit` and `set`. Each is a time or an `Optional_Time` that is not `Present` when the event does not happen that day. an `Optional_Time` that is not `Present` is not an error. In Ada, `R.Ok` is `True` and `R.Value` has the result. `Value` is a `Sky.Day_Events` with `Rise`, `Transit` and `The_Set`. Each is an `Optional_Time`: test `Present`, then read `Jd`. `Body_At` is a `not null access function (Jd_Tt : Long_Float) return Rs.Body_Results.Result`; the `Body_State` has `Right_Ascension`, `Declination` and `Standard_Altitude`.

**It fails when:** an input is not a number or is outside its range. It also fails when `Body` gives a value that is not finite or a declination above pi/2 in size, or when `Body` itself fails. Then `R.Ok` is `False` and `R.Fault` holds the error. Read it with `Ricemath_Sky.Error_Text (R.Fault)`. No exception is raised.

### `Sun_Rise_Set`

**In plain words:** Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place.

**Call:**

```ada
R : constant Sun_Ev.Rs.Events_Results.Result := Sun_Ev.Sun_Rise_Set (Jd_Ut1_Start, Delta_T, Latitude, Longitude);
```

**Inputs:**
- `Jd_Ut1_Start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `Delta_T`: TT minus UT1, in seconds. At most 1000000 in size.
- `Latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `Longitude`: longitude, in radians. East is positive. At most 2 pi in size.

**Result:** a `DayEvents` with `rise`, `transit` and `set` as UT1 Julian days. Near the poles, in polar day or night, `rise` and `set` can be an `Optional_Time` that is not `Present`. In Ada, `R.Ok` is `True` and `R.Value` has the result. `Value` is a `Sky.Day_Events` with `Rise`, `Transit` and `The_Set`. Each is an `Optional_Time`: test `Present`, then read `Jd`.

**It fails when:** an input is not a number or is outside its range, or the Sun position has no value. Then `R.Ok` is `False` and `R.Fault` holds the error. Read it with `Ricemath_Sky.Error_Text (R.Fault)`. No exception is raised.

### `Twilight`

**In plain words:** Tells you when the sky becomes light in the morning and dark in the evening. You choose how dark: civil, nautical or astronomical.

**Call:**

```ada
R : constant Sun_Ev.Rs.Events_Results.Result := Sun_Ev.Twilight (Jd_Ut1_Start, Delta_T, Latitude, Longitude, Kind);
```

**Inputs:**
- `Jd_Ut1_Start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `Delta_T`: TT minus UT1, in seconds. At most 1000000 in size.
- `Latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `Longitude`: longitude, in radians. East is positive. At most 2 pi in size.
- `Kind`: `Civil` (Sun 6 degrees below the horizon), `Nautical` (12 degrees) or `Astronomical` (18 degrees).

**Result:** a `DayEvents`. `rise` is dawn, `transit` is solar noon and `set` is dusk. A missing event is an `Optional_Time` that is not `Present`. In Ada, `R.Ok` is `True` and `R.Value` has the result. `Value` is a `Sky.Day_Events` (`Rise` is dawn, `The_Set` is dusk). `Kind` is `Sky.Civil`, `Sky.Nautical` or `Sky.Astronomical`.

**It fails when:** an input is not a number or is outside its range, or the Sun position has no value. Then `R.Ok` is `False` and `R.Fault` holds the error. Read it with `Ricemath_Sky.Error_Text (R.Fault)`. No exception is raised.

### `Moon_Rise_Set`

**In plain words:** Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. The Moon can rise late, so a day can have no moonrise.

**Call:**

```ada
R : constant Moon_Ev.Rs.Events_Results.Result := Moon_Ev.Moon_Rise_Set (Jd_Ut1_Start, Delta_T, Latitude, Longitude);
```

**Inputs:**
- `Jd_Ut1_Start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `Delta_T`: TT minus UT1, in seconds. At most 1000000 in size.
- `Latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `Longitude`: longitude, in radians. East is positive. At most 2 pi in size.

**Result:** a `DayEvents` with `rise`, `transit` and `set`. A missing event is an `Optional_Time` that is not `Present`. In Ada, `R.Ok` is `True` and `R.Value` has the result. `Value` is a `Sky.Day_Events` with `Rise`, `Transit` and `The_Set`. Each is an `Optional_Time`: test `Present`, then read `Jd`.

**It fails when:** an input is not a number or is outside its range, or the Moon state is not finite. Then `R.Ok` is `False` and `R.Fault` holds the error. Read it with `Ricemath_Sky.Error_Text (R.Fault)`. No exception is raised.

Example:

```ada
function Star (Jd_Tt : Long_Float) return Rs.Body_Results.Result is
  (Ok => True,
   Value => (Right_Ascension => 1.0, Declination => 0.3, Standard_Altitude => 0.0));

Sun   : constant Rs.Events_Results.Result := Sun_Ev.Sun_Rise_Set (Jd, Dt, Lat, Lon);
Civil : constant Rs.Events_Results.Result :=
  Sun_Ev.Twilight (Jd, Dt, Lat, Lon, Sky.Civil);
Moon  : constant Moon_Ev.Rs.Events_Results.Result :=
  Moon_Ev.Moon_Rise_Set (Jd, Dt, Lat, Lon);
Fixed : constant Rs.Events_Results.Result :=
  Rs.Rise_Transit_Set (Jd, Dt, Lat, Lon, Star'Access);
```

Each event is written with `Put` when its `Present` is `True`.

Output:

```text
sun rise = 2461024.833110
sun transit = 2461024.996966
sun set = 2461025.160747
civil rise = 2461024.805193
civil transit = 2461024.996966
civil set = 2461025.188662
moon rise = 2461024.644587
moon transit = 2461024.845848
moon set = 2461025.039322
star rise = 2461025.111116
star transit = 2461025.423824
star set = 2461024.739263
```

### `Next_Moon_Quarter`

**In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

**Call:**

```ada
R : constant Ph.Quarter_Results.Result := Ph.Next_Moon_Quarter (Jd_Tt);
```

**Inputs:**
- `Jd_Tt`: Julian day in TT, in days. Within 365250 days of J2000.0. The search needs up to ten more days inside that range.

**Result:** a `MoonQuarter` with `quarter` (`New`, `FirstQuarter`, `Full` or `LastQuarter`) and `Jd_Tt`, the time of the event in TT. In Ada, `R.Ok` is `True` and `R.Value` has the result. `Value` is a `Sky.Moon_Quarter`: `Phase` (`New_Moon`, `First_Quarter`, `Full` or `Last_Quarter`) and `Jd_Tt`.

**It fails when:** `Jd_Tt` is not a number, the search leaves the range, or the search finds no quarter in ten days. Then `R.Ok` is `False` and `R.Fault` holds the error. Read it with `Ricemath_Sky.Error_Text (R.Fault)`. No exception is raised.

Example:

```ada
Q : constant Ph.Quarter_Results.Result := Ph.Next_Moon_Quarter (Jd + Dt / 86_400.0);
```

Output:

```text
quarter = NEW_MOON
jd_tt = 2461029.572681
```

## Release notes

The Ada package has the version in `Ricemath_Sky.Version` (0.1.2 in this release).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
