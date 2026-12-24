# Fortran binding of ricemath-sky

Build the C library (`cargo build --release -p ricemath-sky-capi`), then use `fpm` with the link flag `-L<folder of the library>`.

## Plain call

```fortran
use ricemath_sky
real(c_double) :: sep
type(sky_error) :: err
call sky_angular_separation(1.0_c_double, 0.3_c_double, 1.4_c_double, -0.2_c_double, sep, err)
if (err%code /= 0) print *, trim(err%field), ' ', trim(err%reason)
```

## Numbers with an uncertainty

Each input becomes one `measured(value, std_dev)`, in the same order as the plain call. The generic interface has the same name as the plain procedure. The result is a `sky_measured_result` with `value`, `std_dev`, `gradient` (one entry for each input) and a `note`.

```fortran
type(sky_measured_result) :: r
call sky_angular_separation(measured(1.0_c_double, 0.01_c_double), measured(0.3_c_double, 0.01_c_double), &
  measured(1.4_c_double, 0.01_c_double), measured(-0.2_c_double, 0.01_c_double), r, err)
! r%value has the same bits as the plain call.
```

A function with several outputs (for example `sky_sun_position`) takes an array `type(sky_measured_result) :: out(5)`.

The last, optional argument is the correlation matrix (`corr`, n by n). When it is absent, the matrix is the identity: `call sky_angular_separation(..., r, err, corr)`.

How to read the note: `sky_note_text(r)` gives an empty text, `near_limit: <input>` (the result is complete and `err%code` is 0), or `unavailable: <reason>`. A bad std_dev (negative, infinite or NaN) or an error of the core sets `err%code` and names the reason in `err%field` and `err%reason`.

Plain calls do not change.

Written so far: `sky_julian_day`, `sky_delta_t`, `sky_sun_position`, `sky_moon_illumination`, `sky_illuminated_fraction`, `sky_angular_separation` (the functions that the C library has with the ending `_propagate`). The other in-scope functions of docs/uncertainty-scope.md follow in a continuation task, after the C library has their `_propagate` exports.
