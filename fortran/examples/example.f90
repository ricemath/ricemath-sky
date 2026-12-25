! Julian day of 2026-12-17 12:00, the angle between two stars, and how to read an error.
program example
  use, intrinsic :: iso_c_binding
  use ricemath_sky
  implicit none
  real(c_double) :: jd, sep
  type(sky_error) :: err

  call sky_julian_day(2026, 12, 17.5_c_double, jd, err)
  if (err%code /= 0) stop 1
  print '(a,f12.2)', 'Julian day: ', jd

  call sky_angular_separation(1.0_c_double, 0.3_c_double, 1.4_c_double, -0.2_c_double, sep, err)
  if (err%code /= 0) stop 1
  print '(a,f10.6)', 'Separation (radians): ', sep

  ! Month 13 does not exist: the call gives an error, and writes no result.
  call sky_julian_day(2026, 13, 1.0_c_double, jd, err)
  if (err%code /= 0) print '(4a)', 'Error in ', trim(err%field), ': ', trim(err%reason)
end program example
