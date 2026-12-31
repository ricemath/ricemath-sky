# ricemath-sky for MATLAB and Octave

Functions in `ricemath.sky` call the C library through one MEX gateway.
Add `matlab/src`, `matlab/generated` and the directory holding the built MEX
gateway to the path. The generated functions and the handwritten `sun_times`
wrapper share the same gateway and support numeric array broadcasting.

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

```matlab
out = ricemath.sky.sun_times(2026, 6, 21, 1, 51.5, -0.1);
```

One output raises an error on failure. Two outputs return `[out, err]`,
where `err` contains error details and is empty on success.
