# Methods: time (src/time.rs)

Julian days are `f64`. Errors are `Error::InvalidInput` with the input name (order in the rustdoc). The
`julian_day_u` and `julian_day_propagate` forms are `same-as` entries of `julian_day`.

## julian_day

Calculates the Julian day of a calendar date of the proleptic Gregorian calendar. Equation:
`JD = JDN(year, month, floor(day)) - 1/2 + (day - floor(day))`, with the Julian day number `JDN` computed
with integer arithmetic and floor division. Range: `year` in `-9999 ..= 9999`, `month` in `1 ..= 12`, `day`
finite, at least 1 and below the number of days of the month plus 1. Source: the standard day-number
algorithm of the textbook (Meeus, named in the spec); not read.

## calendar_date

Calculates the calendar date and day fraction of a Julian day. Steps: `z = floor(jd + 1/2)`, the fraction
`jd + 1/2 - z`, and the inverse of the Julian day number by integer arithmetic with floor division. Source:
the textbook inverse (Meeus, named in the spec); not read.

## delta_t

Calculates `TT - UT1` in seconds at a decimal year, by the fixed rule of the crate (design point C5 of
`PLAN.md`): polynomial segments from 1900 to 2050, then `-20 + 32 u^2 - 0.5628 (2150 - year)` to 2150, and
the parabola `-20 + 32 u^2` with `u = (year - 1820) / 100` before 1900 and from 2150 on. The rule is
continuous to 0.05 s at each join except at 1900 (a step of 3.27 s). It is an estimate. Source: the
long-term parabola of Morrison and Stephenson (2004), as the spec names it, and the polynomials of Espenak
and Meeus (NASA, 2006); the coefficients were written from memory in the seed session and neither work was
read. Fitted coefficients cannot be derived.

## tt_from_ut1

Definition: `delta_t` is defined as `TT - UT1`, in seconds, so the TT Julian day of a UT1 Julian day is
`jd_tt = jd_ut1 + delta_t / 86400`, because a day has 86400 seconds. Both inputs must be finite (the
`delta_t` limit is in the rustdoc). The function does exactly this sum.

## ut1_from_tt

Definition: from `delta_t = TT - UT1`, the UT1 Julian day of a TT Julian day is
`jd_ut1 = jd_tt - delta_t / 86400`. The function does exactly this difference.

## day_of_week

Definition: the calendar day with the Julian day number `N` (the integer that is its Julian day at
noon) has the weekday index `(N + 1) mod 7`, with Sunday = 0 through Saturday = 6. Any `jd` inside that
day (from `N - 1/2` up to, not including, `N + 1/2`) has `floor(jd + 1.5) = N + 1`, so the code returns
`floor(jd + 1.5)` modulo 7, taken as a Euclidean remainder so that a negative `jd` also gives `0 ..= 6`.
The code first checks that `jd` converts to a calendar date. Check: `jd = 2451545.0` (2000-01-01 noon, a
Saturday) gives `floor(2451546.5) = 2451546`, and `2451546 mod 7 = 6`.

## day_of_year

Definition: the ordinal day of a proleptic Gregorian date is the number of days from 1 January of the year
to the date, counting 1 January as 1: the sum of the lengths of the months before `month`, plus `day`, with
February of 29 days in a leap year (divisible by 4, but not by 100 unless by 400). Result in `1 ..= 366`.

## gregorian_easter

Calculates the Gregorian Easter Sunday `(month, day)` of a year by an integer computus. The steps are the
integer divisions and remainders of the code on the year; no source is named by the spec, so the gap
stays open.

## jd_from_unix

Definition: Unix time counts seconds from 1970-01-01 00:00:00 UTC. The Julian day of that instant is
`2440587.5` (the Julian day number 2440588 at noon, less one half day). One day is 86400 seconds, so
`jd = 2440587.5 + seconds / 86400`.

## unix_from_jd

Definition: the inverse of `jd_from_unix`: `seconds = (jd - 2440587.5) * 86400`.
