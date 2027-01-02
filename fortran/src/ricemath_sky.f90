! Fortran binding of the ricemath-sky C library.
! Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0.
module ricemath_sky
  use, intrinsic :: iso_c_binding
  use ricemath_sky_c
  use ricemath_sky_u
  implicit none
  private
  public :: sky_sun_times, sky_sun_times_values
  public :: measured, sky_measured_result, sky_note_text
  public :: SKY_NOTE_NONE, SKY_NOTE_NEAR_LIMIT, SKY_NOTE_UNAVAILABLE
  public :: sky_error, sky_version, sky_error_kind_name, sky_body_fn, sky_position_fn, sky_distance_fn
  public :: SKY_OK, SKY_INVALID_INPUT, SKY_NO_VALUE, SKY_NO_CONVERGENCE, SKY_NULL_POINTER
  public :: SKY_PANIC, SKY_UNKNOWN_ERROR
  public :: SKY_QUARTER_NEW, SKY_QUARTER_FIRST_QUARTER, SKY_QUARTER_FULL, SKY_QUARTER_LAST_QUARTER
  public :: SKY_TWILIGHT_CIVIL, SKY_TWILIGHT_NAUTICAL, SKY_TWILIGHT_ASTRONOMICAL
  public :: sky_calendar_date_values
  public :: sky_equatorial
  public :: sky_horizontal
  public :: sky_nutation_values
  public :: sky_sun_position_values
  public :: sky_moon_position_values
  public :: sky_observer_position
  public :: sky_moon_illumination_values
  public :: sky_moon_quarter
  public :: sky_body_state
  public :: sky_day_events
  public :: sky_ecliptic
  public :: sky_hour_angle_declination
  public :: sky_galactic
  public :: sky_sky_position
  public :: sky_apsis_event
  public :: sky_transit
  public :: sky_moon_apsis
  public :: sky_moon_node
  public :: sky_lunar_eclipse
  public :: sky_solar_eclipse
  public :: sky_constellation_boundary, sky_constellation, sky_local_eclipse
  public :: sky_constellation_at, sky_constellation_at_b1875, sky_local_solar_eclipse
  public :: sky_constellation_label
  public :: sky_calendar_date
  public :: sky_delta_t
  public :: sky_tt_from_ut1
  public :: sky_ut1_from_tt
  public :: sky_mean_obliquity
  public :: sky_mean_obliquity_batch
  public :: sky_greenwich_mean_sidereal_time_batch
  public :: sky_illuminated_fraction_batch
  public :: sky_tt_from_ut1_batch
  public :: sky_ut1_from_tt_batch
  public :: sky_nutation
  public :: sky_ecliptic_to_equatorial
  public :: sky_equatorial_to_horizontal
  public :: sky_greenwich_mean_sidereal_time
  public :: sky_greenwich_apparent_sidereal_time
  public :: sky_angular_separation
  public :: sky_sun_position
  public :: sky_moon_position
  public :: sky_geocentric_observer
  public :: sky_topocentric_equatorial
  public :: sky_refraction_from_apparent
  public :: sky_phase_angle
  public :: sky_illuminated_fraction
  public :: sky_bright_limb_angle
  public :: sky_moon_illumination
  public :: sky_next_moon_quarter
  public :: sky_sun_rise_set
  public :: sky_moon_rise_set
  public :: sky_twilight
  public :: sky_rise_transit_set
  public :: sky_next_apsis_kepler
  public :: sky_next_apsis_search
  public :: sky_planet_transit_search
  public :: sky_julian_day
  public :: sky_day_of_year
  public :: sky_gregorian_easter
  public :: sky_day_of_week
  public :: sky_jd_from_unix
  public :: sky_moon_topocentric
  public :: sky_equation_of_time
  public :: sky_sun_hour_angle
  public :: sky_sun_horizontal
  public :: sky_next_moon_apsis
  public :: sky_next_moon_node
  public :: sky_next_lunar_eclipse
  public :: sky_next_solar_eclipse
  public :: sky_next_solar_longitude
  public :: sky_equinox_solstice
  public :: sky_lunar_shadow_radii
  public :: sky_parallactic_angle
  public :: sky_unix_from_jd
  public :: sky_moon_horizontal
  public :: sky_refraction_from_true
  public :: sky_equatorial_to_ecliptic
  public :: sky_horizontal_to_equatorial
  public :: sky_precess_equatorial
  public :: sky_equatorial_to_galactic
  public :: sky_galactic_to_equatorial

  integer, parameter :: SKY_OK = 0, SKY_INVALID_INPUT = 1, SKY_NO_VALUE = 2
  integer, parameter :: SKY_NO_CONVERGENCE = 3, SKY_NULL_POINTER = 4, SKY_PANIC = 5
  integer, parameter :: SKY_UNKNOWN_ERROR = 6
  integer, parameter :: SKY_QUARTER_NEW = 0, SKY_QUARTER_FIRST_QUARTER = 1
  integer, parameter :: SKY_QUARTER_FULL = 2, SKY_QUARTER_LAST_QUARTER = 3
  integer, parameter :: SKY_TWILIGHT_CIVIL = 0, SKY_TWILIGHT_NAUTICAL = 1
  integer, parameter :: SKY_TWILIGHT_ASTRONOMICAL = 2

  !> What a failed call reports. code is 0 after a good call.
  type :: sky_error
    integer :: code = 0
    integer :: kind = 0
    character(len=32) :: field = ' '
    character(len=128) :: reason = ' '
    !> Position of the first invalid element of a batch call, counted from 1; 0 when none.
    integer(c_int64_t) :: index = 0
  end type sky_error

  interface sky_julian_day
    module procedure sky_julian_day
    module procedure sky_julian_day_m
  end interface sky_julian_day

  interface sky_delta_t
    module procedure sky_delta_t
    module procedure sky_delta_t_m
  end interface sky_delta_t

  interface sky_sun_position
    module procedure sky_sun_position
    module procedure sky_sun_position_m
  end interface sky_sun_position

  interface sky_moon_illumination
    module procedure sky_moon_illumination
    module procedure sky_moon_illumination_m
  end interface sky_moon_illumination

  interface sky_illuminated_fraction
    module procedure sky_illuminated_fraction
    module procedure sky_illuminated_fraction_m
  end interface sky_illuminated_fraction

  interface sky_angular_separation
    module procedure sky_angular_separation
    module procedure sky_angular_separation_m
  end interface sky_angular_separation

! BEGIN GENERATED MEASURED (tools/fortran/gen_measured.py)
  interface sky_mean_obliquity
    module procedure sky_mean_obliquity
    module procedure sky_mean_obliquity_m
  end interface sky_mean_obliquity

  interface sky_nutation
    module procedure sky_nutation
    module procedure sky_nutation_m
  end interface sky_nutation

  interface sky_ecliptic_to_equatorial
    module procedure sky_ecliptic_to_equatorial
    module procedure sky_ecliptic_to_equatorial_m
  end interface sky_ecliptic_to_equatorial

  interface sky_equatorial_to_ecliptic
    module procedure sky_equatorial_to_ecliptic
    module procedure sky_equatorial_to_ecliptic_m
  end interface sky_equatorial_to_ecliptic

  interface sky_equatorial_to_horizontal
    module procedure sky_equatorial_to_horizontal
    module procedure sky_equatorial_to_horizontal_m
  end interface sky_equatorial_to_horizontal

  interface sky_horizontal_to_equatorial
    module procedure sky_horizontal_to_equatorial
    module procedure sky_horizontal_to_equatorial_m
  end interface sky_horizontal_to_equatorial

  interface sky_parallactic_angle
    module procedure sky_parallactic_angle
    module procedure sky_parallactic_angle_m
  end interface sky_parallactic_angle

  interface sky_greenwich_mean_sidereal_time
    module procedure sky_greenwich_mean_sidereal_time
    module procedure sky_greenwich_mean_sidereal_time_m
  end interface sky_greenwich_mean_sidereal_time

  interface sky_greenwich_apparent_sidereal_time
    module procedure sky_greenwich_apparent_sidereal_time
    module procedure sky_greenwich_apparent_sidereal_time_m
  end interface sky_greenwich_apparent_sidereal_time

  interface sky_precess_equatorial
    module procedure sky_precess_equatorial
    module procedure sky_precess_equatorial_m
  end interface sky_precess_equatorial

  interface sky_equatorial_to_galactic
    module procedure sky_equatorial_to_galactic
    module procedure sky_equatorial_to_galactic_m
  end interface sky_equatorial_to_galactic

  interface sky_galactic_to_equatorial
    module procedure sky_galactic_to_equatorial
    module procedure sky_galactic_to_equatorial_m
  end interface sky_galactic_to_equatorial

  interface sky_phase_angle
    module procedure sky_phase_angle
    module procedure sky_phase_angle_m
  end interface sky_phase_angle

  interface sky_bright_limb_angle
    module procedure sky_bright_limb_angle
    module procedure sky_bright_limb_angle_m
  end interface sky_bright_limb_angle

  interface sky_moon_topocentric
    module procedure sky_moon_topocentric
    module procedure sky_moon_topocentric_m
  end interface sky_moon_topocentric

  interface sky_moon_horizontal
    module procedure sky_moon_horizontal
    module procedure sky_moon_horizontal_m
  end interface sky_moon_horizontal

  interface sky_geocentric_observer
    module procedure sky_geocentric_observer
    module procedure sky_geocentric_observer_m
  end interface sky_geocentric_observer

  interface sky_topocentric_equatorial
    module procedure sky_topocentric_equatorial
    module procedure sky_topocentric_equatorial_m
  end interface sky_topocentric_equatorial

  interface sky_refraction_from_apparent
    module procedure sky_refraction_from_apparent
    module procedure sky_refraction_from_apparent_m
  end interface sky_refraction_from_apparent

  interface sky_refraction_from_true
    module procedure sky_refraction_from_true
    module procedure sky_refraction_from_true_m
  end interface sky_refraction_from_true

  interface sky_equation_of_time
    module procedure sky_equation_of_time
    module procedure sky_equation_of_time_m
  end interface sky_equation_of_time

  interface sky_sun_hour_angle
    module procedure sky_sun_hour_angle
    module procedure sky_sun_hour_angle_m
  end interface sky_sun_hour_angle

  interface sky_sun_horizontal
    module procedure sky_sun_horizontal
    module procedure sky_sun_horizontal_m
  end interface sky_sun_horizontal

  interface sky_tt_from_ut1
    module procedure sky_tt_from_ut1
    module procedure sky_tt_from_ut1_m
  end interface sky_tt_from_ut1

  interface sky_ut1_from_tt
    module procedure sky_ut1_from_tt
    module procedure sky_ut1_from_tt_m
  end interface sky_ut1_from_tt

  interface sky_jd_from_unix
    module procedure sky_jd_from_unix
    module procedure sky_jd_from_unix_m
  end interface sky_jd_from_unix

  interface sky_unix_from_jd
    module procedure sky_unix_from_jd
    module procedure sky_unix_from_jd_m
  end interface sky_unix_from_jd

  interface sky_moon_position
    module procedure sky_moon_position
    module procedure sky_moon_position_m
  end interface sky_moon_position

  interface sky_lunar_shadow_radii
    module procedure sky_lunar_shadow_radii
    module procedure sky_lunar_shadow_radii_m
  end interface sky_lunar_shadow_radii

  interface sky_next_moon_quarter
    module procedure sky_next_moon_quarter
    module procedure sky_next_moon_quarter_m
  end interface sky_next_moon_quarter

  interface sky_next_moon_apsis
    module procedure sky_next_moon_apsis
    module procedure sky_next_moon_apsis_m
  end interface sky_next_moon_apsis

  interface sky_next_moon_node
    module procedure sky_next_moon_node
    module procedure sky_next_moon_node_m
  end interface sky_next_moon_node

  interface sky_next_lunar_eclipse
    module procedure sky_next_lunar_eclipse
    module procedure sky_next_lunar_eclipse_m
  end interface sky_next_lunar_eclipse

  interface sky_next_solar_eclipse
    module procedure sky_next_solar_eclipse
    module procedure sky_next_solar_eclipse_m
  end interface sky_next_solar_eclipse

  interface sky_next_solar_longitude
    module procedure sky_next_solar_longitude
    module procedure sky_next_solar_longitude_m
  end interface sky_next_solar_longitude

  interface sky_next_apsis_kepler
    module procedure sky_next_apsis_kepler
    module procedure sky_next_apsis_kepler_m
  end interface sky_next_apsis_kepler

! END GENERATED MEASURED

contains
  !> Sun times in local clock hours; has_* flags distinguish absent events.
  subroutine sky_sun_times(year, month, day, utc_offset_hours, latitude_deg, longitude_deg, out, err)
    integer(c_int32_t), intent(in) :: year, month, day
    real(c_double), intent(in) :: utc_offset_hours, latitude_deg, longitude_deg
    type(sky_sun_times_values), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    code = c_sun_times(year, month, day, utc_offset_hours, latitude_deg, longitude_deg, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_sun_times

  function from_c_string(pointer) result(text)
    type(c_ptr), intent(in) :: pointer
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    integer :: n
    text = ''
    if (.not. c_associated(pointer)) return
    call c_f_pointer(pointer, chars, [256])
    n = 0
    do while (n < 256)
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: text)
    do n = 1, len(text)
      text(n:n) = chars(n)
    end do
  end function from_c_string

  !> The version text of the C library.
  function sky_version() result(text)
    character(len=:), allocatable :: text
    text = from_c_string(c_version())
  end function sky_version

  !> The name of the error kind of a code.
  function sky_error_kind_name(code) result(text)
    integer, intent(in) :: code
    character(len=:), allocatable :: text
    text = from_c_string(c_error_kind_name(int(code, c_int32_t)))
  end function sky_error_kind_name

  subroutine fill_error(code, detail, err)
    integer(c_int32_t), intent(in) :: code
    type(c_error_detail), intent(in) :: detail
    type(sky_error), intent(out) :: err
    integer :: k
    err%code = int(code)
    if (code == 0) return
    err%kind = int(c_error_kind(code))
    do k = 1, len(err%field)
      if (detail%field(k) == c_null_char) exit
      err%field(k:k) = detail%field(k)
    end do
    do k = 1, len(err%reason)
      if (detail%reason(k) == c_null_char) exit
      err%reason(k:k) = detail%reason(k)
    end do
    if (iand(detail%set, 4_c_int32_t) /= 0) err%index = detail%index + 1
  end subroutine fill_error

  subroutine sky_calendar_date(jd, out, err)
    real(c_double), intent(in) :: jd
    type(sky_calendar_date_values), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_calendar_date(jd, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_calendar_date

  subroutine sky_delta_t(year, out, err)
    real(c_double), intent(in) :: year
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_delta_t(year, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_delta_t

  subroutine sky_tt_from_ut1(jd_ut1, delta_t, out, err)
    real(c_double), intent(in) :: jd_ut1
    real(c_double), intent(in) :: delta_t
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_tt_from_ut1(jd_ut1, delta_t, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_tt_from_ut1

  subroutine sky_ut1_from_tt(jd_tt, delta_t, out, err)
    real(c_double), intent(in) :: jd_tt
    real(c_double), intent(in) :: delta_t
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_ut1_from_tt(jd_tt, delta_t, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_ut1_from_tt

  subroutine sky_mean_obliquity(jd_tt, out, err)
    real(c_double), intent(in) :: jd_tt
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_mean_obliquity(jd_tt, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_mean_obliquity

  ! Batch calls: one call of the C batch function. out has the size of the inputs. An element with an
  ! invalid input is NaN; err%index is the position (from 1) of the first one. Length mismatches set
  ! err%code to the C status and leave out untouched.
  subroutine sky_mean_obliquity_batch(jd_tt, out, err)
    real(c_double), intent(in) :: jd_tt(:)
    real(c_double), intent(out) :: out(:)
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_mean_obliquity_batch(jd_tt, int(size(jd_tt), c_size_t), out, int(size(out), c_size_t), detail)
    call fill_error(code, detail, err)
  end subroutine sky_mean_obliquity_batch

  subroutine sky_greenwich_mean_sidereal_time_batch(jd_ut1, out, err)
    real(c_double), intent(in) :: jd_ut1(:)
    real(c_double), intent(out) :: out(:)
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_greenwich_mean_sidereal_time_batch(jd_ut1, int(size(jd_ut1), c_size_t), out, int(size(out), c_size_t), detail)
    call fill_error(code, detail, err)
  end subroutine sky_greenwich_mean_sidereal_time_batch

  subroutine sky_illuminated_fraction_batch(phase_angle, out, err)
    real(c_double), intent(in) :: phase_angle(:)
    real(c_double), intent(out) :: out(:)
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_illuminated_fraction_batch(phase_angle, int(size(phase_angle), c_size_t), out, int(size(out), c_size_t), detail)
    call fill_error(code, detail, err)
  end subroutine sky_illuminated_fraction_batch

  subroutine sky_tt_from_ut1_batch(jd_ut1, delta_t, out, err)
    real(c_double), intent(in) :: jd_ut1(:)
    real(c_double), intent(in) :: delta_t(:)
    real(c_double), intent(out) :: out(:)
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_tt_from_ut1_batch(jd_ut1, int(size(jd_ut1), c_size_t), delta_t, int(size(delta_t), c_size_t), &
      out, int(size(out), c_size_t), detail)
    call fill_error(code, detail, err)
  end subroutine sky_tt_from_ut1_batch

  subroutine sky_ut1_from_tt_batch(jd_tt, delta_t, out, err)
    real(c_double), intent(in) :: jd_tt(:)
    real(c_double), intent(in) :: delta_t(:)
    real(c_double), intent(out) :: out(:)
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_ut1_from_tt_batch(jd_tt, int(size(jd_tt), c_size_t), delta_t, int(size(delta_t), c_size_t), &
      out, int(size(out), c_size_t), detail)
    call fill_error(code, detail, err)
  end subroutine sky_ut1_from_tt_batch

  subroutine sky_nutation(jd_tt, out, err)
    real(c_double), intent(in) :: jd_tt
    type(sky_nutation_values), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_nutation(jd_tt, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_nutation

  subroutine sky_ecliptic_to_equatorial(longitude, latitude, obliquity, out, err)
    real(c_double), intent(in) :: longitude
    real(c_double), intent(in) :: latitude
    real(c_double), intent(in) :: obliquity
    type(sky_equatorial), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_ecliptic_to_equatorial(longitude, latitude, obliquity, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_ecliptic_to_equatorial

  subroutine sky_equatorial_to_horizontal(hour_angle, declination, latitude, out, err)
    real(c_double), intent(in) :: hour_angle
    real(c_double), intent(in) :: declination
    real(c_double), intent(in) :: latitude
    type(sky_horizontal), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_equatorial_to_horizontal(hour_angle, declination, latitude, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_equatorial_to_horizontal

  subroutine sky_greenwich_mean_sidereal_time(jd_ut1, out, err)
    real(c_double), intent(in) :: jd_ut1
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_greenwich_mean_sidereal_time(jd_ut1, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_greenwich_mean_sidereal_time

  subroutine sky_greenwich_apparent_sidereal_time(jd_ut1, jd_tt, out, err)
    real(c_double), intent(in) :: jd_ut1
    real(c_double), intent(in) :: jd_tt
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_greenwich_apparent_sidereal_time(jd_ut1, jd_tt, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_greenwich_apparent_sidereal_time

  subroutine sky_angular_separation(ra1, dec1, ra2, dec2, out, err)
    real(c_double), intent(in) :: ra1
    real(c_double), intent(in) :: dec1
    real(c_double), intent(in) :: ra2
    real(c_double), intent(in) :: dec2
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_angular_separation(ra1, dec1, ra2, dec2, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_angular_separation

  subroutine sky_sun_position(jd_tt, out, err)
    real(c_double), intent(in) :: jd_tt
    type(sky_sun_position_values), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_sun_position(jd_tt, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_sun_position

  subroutine sky_moon_position(jd_tt, out, err)
    real(c_double), intent(in) :: jd_tt
    type(sky_moon_position_values), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_moon_position(jd_tt, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_moon_position

  subroutine sky_geocentric_observer(latitude, height_m, out, err)
    real(c_double), intent(in) :: latitude
    real(c_double), intent(in) :: height_m
    type(sky_observer_position), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_geocentric_observer(latitude, height_m, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_geocentric_observer

  subroutine sky_topocentric_equatorial(right_ascension, declination, distance_km, latitude,  &
      height_m, local_sidereal_time, out, err)
    real(c_double), intent(in) :: right_ascension
    real(c_double), intent(in) :: declination
    real(c_double), intent(in) :: distance_km
    real(c_double), intent(in) :: latitude
    real(c_double), intent(in) :: height_m
    real(c_double), intent(in) :: local_sidereal_time
    type(sky_equatorial), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_topocentric_equatorial(right_ascension, declination, distance_km, latitude,  &
      height_m, local_sidereal_time, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_topocentric_equatorial

  subroutine sky_refraction_from_apparent(altitude, pressure_hpa, temperature_c, out, err)
    real(c_double), intent(in) :: altitude
    real(c_double), intent(in) :: pressure_hpa
    real(c_double), intent(in) :: temperature_c
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_refraction_from_apparent(altitude, pressure_hpa, temperature_c, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_refraction_from_apparent

  subroutine sky_phase_angle(elongation, sun_distance_km, moon_distance_km, out, err)
    real(c_double), intent(in) :: elongation
    real(c_double), intent(in) :: sun_distance_km
    real(c_double), intent(in) :: moon_distance_km
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_phase_angle(elongation, sun_distance_km, moon_distance_km, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_phase_angle

  subroutine sky_illuminated_fraction(phase_angle, out, err)
    real(c_double), intent(in) :: phase_angle
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_illuminated_fraction(phase_angle, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_illuminated_fraction

  subroutine sky_bright_limb_angle(sun_right_ascension, sun_declination, moon_right_ascension,  &
      moon_declination, out, err)
    real(c_double), intent(in) :: sun_right_ascension
    real(c_double), intent(in) :: sun_declination
    real(c_double), intent(in) :: moon_right_ascension
    real(c_double), intent(in) :: moon_declination
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_bright_limb_angle(sun_right_ascension, sun_declination, moon_right_ascension,  &
      moon_declination, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_bright_limb_angle

  subroutine sky_moon_illumination(jd_tt, out, err)
    real(c_double), intent(in) :: jd_tt
    type(sky_moon_illumination_values), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_moon_illumination(jd_tt, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_moon_illumination

  subroutine sky_next_moon_quarter(jd_tt, out, err)
    real(c_double), intent(in) :: jd_tt
    type(sky_moon_quarter), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_next_moon_quarter(jd_tt, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_next_moon_quarter

  subroutine sky_sun_rise_set(jd_ut1_start, delta_t, latitude, longitude, out, err)
    real(c_double), intent(in) :: jd_ut1_start
    real(c_double), intent(in) :: delta_t
    real(c_double), intent(in) :: latitude
    real(c_double), intent(in) :: longitude
    type(sky_day_events), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_sun_rise_set(jd_ut1_start, delta_t, latitude, longitude, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_sun_rise_set

  subroutine sky_moon_rise_set(jd_ut1_start, delta_t, latitude, longitude, out, err)
    real(c_double), intent(in) :: jd_ut1_start
    real(c_double), intent(in) :: delta_t
    real(c_double), intent(in) :: latitude
    real(c_double), intent(in) :: longitude
    type(sky_day_events), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_moon_rise_set(jd_ut1_start, delta_t, latitude, longitude, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_moon_rise_set

  subroutine sky_twilight(jd_ut1_start, delta_t, latitude, longitude, kind, out, err)
    real(c_double), intent(in) :: jd_ut1_start
    real(c_double), intent(in) :: delta_t
    real(c_double), intent(in) :: latitude
    real(c_double), intent(in) :: longitude
    integer(c_int32_t), intent(in) :: kind
    type(sky_day_events), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_twilight(jd_ut1_start, delta_t, latitude, longitude, kind, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_twilight

  subroutine sky_rise_transit_set(jd_ut1_start, delta_t, latitude, longitude, body, ctx, out,  &
      err )
    real(c_double), intent(in) :: jd_ut1_start
    real(c_double), intent(in) :: delta_t
    real(c_double), intent(in) :: latitude
    real(c_double), intent(in) :: longitude
    procedure(sky_body_fn) :: body
    type(c_ptr), intent(in) :: ctx
    type(sky_day_events), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_rise_transit_set(jd_ut1_start, delta_t, latitude, longitude, body, ctx, out,  &
      detail )
    call fill_error(code, detail, err)
  end subroutine sky_rise_transit_set

  subroutine sky_next_apsis_kepler(jd_tt, apsis, epoch_jd_tt, mean_anomaly, mean_motion,  &
      semi_major_axis, eccentricity, out, err)
    real(c_double), intent(in) :: jd_tt
    integer(c_int32_t), intent(in) :: apsis
    real(c_double), intent(in) :: epoch_jd_tt
    real(c_double), intent(in) :: mean_anomaly
    real(c_double), intent(in) :: mean_motion
    real(c_double), intent(in) :: semi_major_axis
    real(c_double), intent(in) :: eccentricity
    type(sky_apsis_event), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_next_apsis_kepler(jd_tt, apsis, epoch_jd_tt, mean_anomaly, mean_motion,  &
      semi_major_axis, eccentricity, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_next_apsis_kepler

  subroutine sky_next_apsis_search(jd_tt, apsis, step_days, distance, ctx, out, err)
    real(c_double), intent(in) :: jd_tt
    integer(c_int32_t), intent(in) :: apsis
    real(c_double), intent(in) :: step_days
    procedure(sky_distance_fn) :: distance
    type(c_ptr), intent(in) :: ctx
    type(sky_apsis_event), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_next_apsis_search(jd_tt, apsis, step_days, distance, ctx, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_next_apsis_search

  subroutine sky_planet_transit_search(jd_tt_start, jd_tt_end, sun_radius_km,  &
      planet_radius_km, sun, planet, ctx, out, err)
    real(c_double), intent(in) :: jd_tt_start
    real(c_double), intent(in) :: jd_tt_end
    real(c_double), intent(in) :: sun_radius_km
    real(c_double), intent(in) :: planet_radius_km
    procedure(sky_position_fn) :: sun
    procedure(sky_position_fn) :: planet
    type(c_ptr), intent(in) :: ctx
    type(sky_transit), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_planet_transit_search(jd_tt_start, jd_tt_end, sun_radius_km, planet_radius_km,  &
      sun, planet, ctx, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_planet_transit_search

  subroutine sky_julian_day(year, month, day, out, err)
    integer(c_int32_t), intent(in) :: year
    integer(c_int32_t), intent(in) :: month
    real(c_double), intent(in) :: day
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_julian_day(year, month, day, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_julian_day

  subroutine sky_day_of_year(year, month, day, out, err)
    integer(c_int32_t), intent(in) :: year
    integer(c_int32_t), intent(in) :: month
    integer(c_int32_t), intent(in) :: day
    integer(c_int32_t), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_day_of_year(year, month, day, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_day_of_year

  subroutine sky_gregorian_easter(year, month, day, err)
    integer(c_int32_t), intent(in) :: year
    integer(c_int32_t), intent(out) :: month
    integer(c_int32_t), intent(out) :: day
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_gregorian_easter(year, month, day, detail)
    call fill_error(code, detail, err)
  end subroutine sky_gregorian_easter

  subroutine sky_day_of_week(jd, out, err)
    real(c_double), intent(in) :: jd
    integer(c_int32_t), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_day_of_week(jd, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_day_of_week

  subroutine sky_jd_from_unix(seconds, out, err)
    real(c_double), intent(in) :: seconds
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_jd_from_unix(seconds, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_jd_from_unix

  subroutine sky_moon_topocentric(jd_ut1, delta_t, latitude, longitude, height_m, out, err)
    real(c_double), intent(in) :: jd_ut1
    real(c_double), intent(in) :: delta_t
    real(c_double), intent(in) :: latitude
    real(c_double), intent(in) :: longitude
    real(c_double), intent(in) :: height_m
    type(sky_equatorial), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_moon_topocentric(jd_ut1, delta_t, latitude, longitude, height_m, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_moon_topocentric

  subroutine sky_equation_of_time(jd_tt, out, err)
    real(c_double), intent(in) :: jd_tt
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_equation_of_time(jd_tt, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_equation_of_time

  subroutine sky_sun_hour_angle(jd_ut1, delta_t, longitude, out, err)
    real(c_double), intent(in) :: jd_ut1
    real(c_double), intent(in) :: delta_t
    real(c_double), intent(in) :: longitude
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_sun_hour_angle(jd_ut1, delta_t, longitude, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_sun_hour_angle

  subroutine sky_sun_horizontal(jd_ut1_start, delta_t, latitude, longitude, out, err)
    real(c_double), intent(in) :: jd_ut1_start
    real(c_double), intent(in) :: delta_t
    real(c_double), intent(in) :: latitude
    real(c_double), intent(in) :: longitude
    type(sky_horizontal), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_sun_horizontal(jd_ut1_start, delta_t, latitude, longitude, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_sun_horizontal

  subroutine sky_next_moon_apsis(jd_tt, out, err)
    real(c_double), intent(in) :: jd_tt
    type(sky_moon_apsis), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_next_moon_apsis(jd_tt, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_next_moon_apsis

  subroutine sky_next_moon_node(jd_tt, out, err)
    real(c_double), intent(in) :: jd_tt
    type(sky_moon_node), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_next_moon_node(jd_tt, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_next_moon_node

  subroutine sky_next_lunar_eclipse(jd_tt, out, err)
    real(c_double), intent(in) :: jd_tt
    type(sky_lunar_eclipse), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_next_lunar_eclipse(jd_tt, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_next_lunar_eclipse

  subroutine sky_next_solar_eclipse(jd_tt, out, err)
    real(c_double), intent(in) :: jd_tt
    type(sky_solar_eclipse), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_next_solar_eclipse(jd_tt, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_next_solar_eclipse

  !> The three letters of a constellation result ('   ' when has_match is 0).
  function sky_constellation_label(c) result(text)
    type(sky_constellation), intent(in) :: c
    character(len=3) :: text
    integer :: i
    text = ' '
    if (c%has_match == 0) return
    do i = 1, 3
      text(i:i) = c%abbreviation(i)
    end do
  end function sky_constellation_label

  !> Constellation of a J2000 position at TT jd_tt (radians). boundaries: rows in the B1875.0 frame.
  subroutine sky_constellation_at(right_ascension, declination, jd_tt, boundaries, out, err)
    real(c_double), intent(in) :: right_ascension
    real(c_double), intent(in) :: declination
    real(c_double), intent(in) :: jd_tt
    type(sky_constellation_boundary), intent(in), target :: boundaries(:)
    type(sky_constellation), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    type(sky_constellation_boundary), target :: none(1)
    integer(c_int32_t) :: code
    detail%code = 0
    none(1) = sky_constellation_boundary(0.0_c_double, 0.0_c_double, 0.0_c_double, ['x', 'x', 'x'])
    if (size(boundaries) == 0) then
      code = c_constellation_at(right_ascension, declination, jd_tt, c_loc(none), 0_c_size_t, out, detail)
    else
      code = c_constellation_at(right_ascension, declination, jd_tt, c_loc(boundaries), &
        int(size(boundaries), c_size_t), out, detail)
    end if
    call fill_error(code, detail, err)
  end subroutine sky_constellation_at

  !> Constellation of a position given in the B1875.0 frame (radians).
  subroutine sky_constellation_at_b1875(right_ascension, declination, boundaries, out, err)
    real(c_double), intent(in) :: right_ascension
    real(c_double), intent(in) :: declination
    type(sky_constellation_boundary), intent(in), target :: boundaries(:)
    type(sky_constellation), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    type(sky_constellation_boundary), target :: none(1)
    integer(c_int32_t) :: code
    detail%code = 0
    none(1) = sky_constellation_boundary(0.0_c_double, 0.0_c_double, 0.0_c_double, ['x', 'x', 'x'])
    if (size(boundaries) == 0) then
      code = c_constellation_at_b1875(right_ascension, declination, c_loc(none), 0_c_size_t, out, detail)
    else
      code = c_constellation_at_b1875(right_ascension, declination, c_loc(boundaries), &
        int(size(boundaries), c_size_t), out, detail)
    end if
    call fill_error(code, detail, err)
  end subroutine sky_constellation_at_b1875

  !> Local circumstances of a solar eclipse. Radians, metres, TT Julian days. out%has_eclipse is 0 when none is seen.
  subroutine sky_local_solar_eclipse(jd_tt, delta_t, latitude, longitude, height_m, out, err)
    real(c_double), intent(in) :: jd_tt
    real(c_double), intent(in) :: delta_t
    real(c_double), intent(in) :: latitude
    real(c_double), intent(in) :: longitude
    real(c_double), intent(in) :: height_m
    type(sky_local_eclipse), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_local_solar_eclipse(jd_tt, delta_t, latitude, longitude, height_m, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_local_solar_eclipse

  subroutine sky_next_solar_longitude(jd_tt, longitude, out, err)
    real(c_double), intent(in) :: jd_tt
    real(c_double), intent(in) :: longitude
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_next_solar_longitude(jd_tt, longitude, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_next_solar_longitude

  subroutine sky_equinox_solstice(year, k, out, err)
    integer(c_int32_t), intent(in) :: year
    integer(c_int32_t), intent(in) :: k
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_equinox_solstice(year, k, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_equinox_solstice

  subroutine sky_lunar_shadow_radii(jd_tt, umbra, penumbra, err)
    real(c_double), intent(in) :: jd_tt
    real(c_double), intent(out) :: umbra
    real(c_double), intent(out) :: penumbra
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_lunar_shadow_radii(jd_tt, umbra, penumbra, detail)
    call fill_error(code, detail, err)
  end subroutine sky_lunar_shadow_radii

  subroutine sky_parallactic_angle(hour_angle, declination, latitude, out, err)
    real(c_double), intent(in) :: hour_angle
    real(c_double), intent(in) :: declination
    real(c_double), intent(in) :: latitude
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_parallactic_angle(hour_angle, declination, latitude, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_parallactic_angle

  subroutine sky_unix_from_jd(jd, out, err)
    real(c_double), intent(in) :: jd
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_unix_from_jd(jd, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_unix_from_jd

  subroutine sky_moon_horizontal(jd_ut1, delta_t, latitude, longitude, height_m, out, err)
    real(c_double), intent(in) :: jd_ut1
    real(c_double), intent(in) :: delta_t
    real(c_double), intent(in) :: latitude
    real(c_double), intent(in) :: longitude
    real(c_double), intent(in) :: height_m
    type(sky_horizontal), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_moon_horizontal(jd_ut1, delta_t, latitude, longitude, height_m, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_moon_horizontal

  subroutine sky_refraction_from_true(altitude, pressure_hpa, temperature_c, out, err)
    real(c_double), intent(in) :: altitude
    real(c_double), intent(in) :: pressure_hpa
    real(c_double), intent(in) :: temperature_c
    real(c_double), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_refraction_from_true(altitude, pressure_hpa, temperature_c, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_refraction_from_true

  subroutine sky_equatorial_to_ecliptic(right_ascension, declination, obliquity, out, err)
    real(c_double), intent(in) :: right_ascension
    real(c_double), intent(in) :: declination
    real(c_double), intent(in) :: obliquity
    type(sky_ecliptic), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_equatorial_to_ecliptic(right_ascension, declination, obliquity, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_equatorial_to_ecliptic

  subroutine sky_horizontal_to_equatorial(azimuth, altitude, latitude, out, err)
    real(c_double), intent(in) :: azimuth
    real(c_double), intent(in) :: altitude
    real(c_double), intent(in) :: latitude
    type(sky_hour_angle_declination), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_horizontal_to_equatorial(azimuth, altitude, latitude, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_horizontal_to_equatorial

  subroutine sky_precess_equatorial(right_ascension, declination, jd_tt_from, jd_tt_to, out,  &
      err )
    real(c_double), intent(in) :: right_ascension
    real(c_double), intent(in) :: declination
    real(c_double), intent(in) :: jd_tt_from
    real(c_double), intent(in) :: jd_tt_to
    type(sky_equatorial), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_precess_equatorial(right_ascension, declination, jd_tt_from, jd_tt_to, out,  &
      detail )
    call fill_error(code, detail, err)
  end subroutine sky_precess_equatorial

  subroutine sky_equatorial_to_galactic(right_ascension, declination, out, err)
    real(c_double), intent(in) :: right_ascension
    real(c_double), intent(in) :: declination
    type(sky_galactic), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_equatorial_to_galactic(right_ascension, declination, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_equatorial_to_galactic

  subroutine sky_galactic_to_equatorial(longitude, latitude, out, err)
    real(c_double), intent(in) :: longitude
    real(c_double), intent(in) :: latitude
    type(sky_equatorial), intent(out) :: out
    type(sky_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: code
    detail%code = 0
    code = c_galactic_to_equatorial(longitude, latitude, out, detail)
    call fill_error(code, detail, err)
  end subroutine sky_galactic_to_equatorial


  subroutine sky_julian_day_m(year, month, day, out, err, corr)
    integer(c_int32_t), intent(in) :: year
    integer(c_int32_t), intent(in) :: month
    type(measured), intent(in) :: day
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=16) :: names(1)
    real(c_double) :: v(1), u(1), ov(1), os(1), grad(1), cbuf(1)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=16) :: "day"]
    v = [day%value]
    u = [day%std_dev]
    call sky_u_corr(1, corr, cbuf, cp)
    detail%code = 0
    code = c_julian_day_propagate(year, month, v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(1, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_julian_day_m

  subroutine sky_delta_t_m(year, out, err, corr)
    type(measured), intent(in) :: year
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=16) :: names(1)
    real(c_double) :: v(1), u(1), ov(1), os(1), grad(1), cbuf(1)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=16) :: "year"]
    v = [year%value]
    u = [year%std_dev]
    call sky_u_corr(1, corr, cbuf, cp)
    detail%code = 0
    code = c_delta_t_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(1, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_delta_t_m

  subroutine sky_sun_position_m(jd_tt, out, err, corr)
    type(measured), intent(in) :: jd_tt
    type(sky_measured_result), intent(out) :: out(5)
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=16) :: names(1)
    real(c_double) :: v(1), u(1), ov(5), os(5), grad(5), cbuf(1)
    integer(c_int32_t) :: onote(5), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(5)
    names = [character(len=16) :: "jd_tt"]
    v = [jd_tt%value]
    u = [jd_tt%std_dev]
    call sky_u_corr(1, corr, cbuf, cp)
    detail%code = 0
    code = c_sun_position_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(1, 5, names, ov, os, onote, grad, tmp)
    out = tmp
  end subroutine sky_sun_position_m

  subroutine sky_moon_illumination_m(jd_tt, out, err, corr)
    type(measured), intent(in) :: jd_tt
    type(sky_measured_result), intent(out) :: out(3)
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=16) :: names(1)
    real(c_double) :: v(1), u(1), ov(3), os(3), grad(3), cbuf(1)
    integer(c_int32_t) :: onote(3), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(3)
    names = [character(len=16) :: "jd_tt"]
    v = [jd_tt%value]
    u = [jd_tt%std_dev]
    call sky_u_corr(1, corr, cbuf, cp)
    detail%code = 0
    code = c_moon_illumination_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(1, 3, names, ov, os, onote, grad, tmp)
    out = tmp
  end subroutine sky_moon_illumination_m

  subroutine sky_illuminated_fraction_m(phase_angle, out, err, corr)
    type(measured), intent(in) :: phase_angle
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=16) :: names(1)
    real(c_double) :: v(1), u(1), ov(1), os(1), grad(1), cbuf(1)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=16) :: "phase_angle"]
    v = [phase_angle%value]
    u = [phase_angle%std_dev]
    call sky_u_corr(1, corr, cbuf, cp)
    detail%code = 0
    code = c_illuminated_fraction_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(1, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_illuminated_fraction_m

  subroutine sky_angular_separation_m(ra1, dec1, ra2, dec2, out, err, corr)
    type(measured), intent(in) :: ra1
    type(measured), intent(in) :: dec1
    type(measured), intent(in) :: ra2
    type(measured), intent(in) :: dec2
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=16) :: names(4)
    real(c_double) :: v(4), u(4), ov(1), os(1), grad(4), cbuf(16)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=16) :: "ra1", "dec1", "ra2", "dec2"]
    v = [ra1%value, dec1%value, ra2%value, dec2%value]
    u = [ra1%std_dev, dec1%std_dev, ra2%std_dev, dec2%std_dev]
    call sky_u_corr(4, corr, cbuf, cp)
    detail%code = 0
    code = c_angular_separation_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(4, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_angular_separation_m

! BEGIN GENERATED MEASURED BODY (tools/fortran/gen_measured.py)
  subroutine sky_mean_obliquity_m(jd_tt, out, err, corr)
    type(measured), intent(in) :: jd_tt
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(1)
    real(c_double) :: v(1), u(1), ov(1), os(1), grad(1), cbuf(1)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "jd_tt"]
    v = [jd_tt%value]
    u = [jd_tt%std_dev]
    call sky_u_corr(1, corr, cbuf, cp)
    detail%code = 0
    code = c_mean_obliquity_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(1, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_mean_obliquity_m

  subroutine sky_nutation_m(jd_tt, out, err, corr)
    type(measured), intent(in) :: jd_tt
    type(sky_measured_result), intent(out) :: out(2)
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(1)
    real(c_double) :: v(1), u(1), ov(2), os(2), grad(2), cbuf(1)
    integer(c_int32_t) :: onote(2), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(2)
    names = [character(len=24) :: "jd_tt"]
    v = [jd_tt%value]
    u = [jd_tt%std_dev]
    call sky_u_corr(1, corr, cbuf, cp)
    detail%code = 0
    code = c_nutation_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(1, 2, names, ov, os, onote, grad, tmp)
    out = tmp
  end subroutine sky_nutation_m

  subroutine sky_ecliptic_to_equatorial_m(longitude, latitude, obliquity, out, err, corr)
    type(measured), intent(in) :: longitude
    type(measured), intent(in) :: latitude
    type(measured), intent(in) :: obliquity
    type(sky_measured_result), intent(out) :: out(2)
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(3)
    real(c_double) :: v(3), u(3), ov(2), os(2), grad(6), cbuf(9)
    integer(c_int32_t) :: onote(2), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(2)
    names = [character(len=24) :: "longitude", "latitude", "obliquity"]
    v = [longitude%value, latitude%value, obliquity%value]
    u = [longitude%std_dev, latitude%std_dev, obliquity%std_dev]
    call sky_u_corr(3, corr, cbuf, cp)
    detail%code = 0
    code = c_ecliptic_to_equatorial_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(3, 2, names, ov, os, onote, grad, tmp)
    out = tmp
  end subroutine sky_ecliptic_to_equatorial_m

  subroutine sky_equatorial_to_ecliptic_m(right_ascension, declination, obliquity, out, err, corr)
    type(measured), intent(in) :: right_ascension
    type(measured), intent(in) :: declination
    type(measured), intent(in) :: obliquity
    type(sky_measured_result), intent(out) :: out(2)
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(3)
    real(c_double) :: v(3), u(3), ov(2), os(2), grad(6), cbuf(9)
    integer(c_int32_t) :: onote(2), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(2)
    names = [character(len=24) :: "right_ascension", "declination", "obliquity"]
    v = [right_ascension%value, declination%value, obliquity%value]
    u = [right_ascension%std_dev, declination%std_dev, obliquity%std_dev]
    call sky_u_corr(3, corr, cbuf, cp)
    detail%code = 0
    code = c_equatorial_to_ecliptic_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(3, 2, names, ov, os, onote, grad, tmp)
    out = tmp
  end subroutine sky_equatorial_to_ecliptic_m

  subroutine sky_equatorial_to_horizontal_m(hour_angle, declination, latitude, out, err, corr)
    type(measured), intent(in) :: hour_angle
    type(measured), intent(in) :: declination
    type(measured), intent(in) :: latitude
    type(sky_measured_result), intent(out) :: out(2)
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(3)
    real(c_double) :: v(3), u(3), ov(2), os(2), grad(6), cbuf(9)
    integer(c_int32_t) :: onote(2), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(2)
    names = [character(len=24) :: "hour_angle", "declination", "latitude"]
    v = [hour_angle%value, declination%value, latitude%value]
    u = [hour_angle%std_dev, declination%std_dev, latitude%std_dev]
    call sky_u_corr(3, corr, cbuf, cp)
    detail%code = 0
    code = c_equatorial_to_horizontal_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(3, 2, names, ov, os, onote, grad, tmp)
    out = tmp
  end subroutine sky_equatorial_to_horizontal_m

  subroutine sky_horizontal_to_equatorial_m(azimuth, altitude, latitude, out, err, corr)
    type(measured), intent(in) :: azimuth
    type(measured), intent(in) :: altitude
    type(measured), intent(in) :: latitude
    type(sky_measured_result), intent(out) :: out(2)
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(3)
    real(c_double) :: v(3), u(3), ov(2), os(2), grad(6), cbuf(9)
    integer(c_int32_t) :: onote(2), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(2)
    names = [character(len=24) :: "azimuth", "altitude", "latitude"]
    v = [azimuth%value, altitude%value, latitude%value]
    u = [azimuth%std_dev, altitude%std_dev, latitude%std_dev]
    call sky_u_corr(3, corr, cbuf, cp)
    detail%code = 0
    code = c_horizontal_to_equatorial_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(3, 2, names, ov, os, onote, grad, tmp)
    out = tmp
  end subroutine sky_horizontal_to_equatorial_m

  subroutine sky_parallactic_angle_m(hour_angle, declination, latitude, out, err, corr)
    type(measured), intent(in) :: hour_angle
    type(measured), intent(in) :: declination
    type(measured), intent(in) :: latitude
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(3)
    real(c_double) :: v(3), u(3), ov(1), os(1), grad(3), cbuf(9)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "hour_angle", "declination", "latitude"]
    v = [hour_angle%value, declination%value, latitude%value]
    u = [hour_angle%std_dev, declination%std_dev, latitude%std_dev]
    call sky_u_corr(3, corr, cbuf, cp)
    detail%code = 0
    code = c_parallactic_angle_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(3, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_parallactic_angle_m

  subroutine sky_greenwich_mean_sidereal_time_m(jd_ut1, out, err, corr)
    type(measured), intent(in) :: jd_ut1
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(1)
    real(c_double) :: v(1), u(1), ov(1), os(1), grad(1), cbuf(1)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "jd_ut1"]
    v = [jd_ut1%value]
    u = [jd_ut1%std_dev]
    call sky_u_corr(1, corr, cbuf, cp)
    detail%code = 0
    code = c_greenwich_mean_sidereal_time_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(1, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_greenwich_mean_sidereal_time_m

  subroutine sky_greenwich_apparent_sidereal_time_m(jd_ut1, jd_tt, out, err, corr)
    type(measured), intent(in) :: jd_ut1
    type(measured), intent(in) :: jd_tt
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(2)
    real(c_double) :: v(2), u(2), ov(1), os(1), grad(2), cbuf(4)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "jd_ut1", "jd_tt"]
    v = [jd_ut1%value, jd_tt%value]
    u = [jd_ut1%std_dev, jd_tt%std_dev]
    call sky_u_corr(2, corr, cbuf, cp)
    detail%code = 0
    code = c_greenwich_apparent_sidereal_time_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(2, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_greenwich_apparent_sidereal_time_m

  subroutine sky_precess_equatorial_m(right_ascension, declination, jd_tt_from, jd_tt_to, out, &
    err, corr)
    type(measured), intent(in) :: right_ascension
    type(measured), intent(in) :: declination
    type(measured), intent(in) :: jd_tt_from
    type(measured), intent(in) :: jd_tt_to
    type(sky_measured_result), intent(out) :: out(2)
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(4)
    real(c_double) :: v(4), u(4), ov(2), os(2), grad(8), cbuf(16)
    integer(c_int32_t) :: onote(2), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(2)
    names = [character(len=24) :: "right_ascension", "declination", "jd_tt_from", "jd_tt_to"]
    v = [right_ascension%value, declination%value, jd_tt_from%value, jd_tt_to%value]
    u = [right_ascension%std_dev, declination%std_dev, jd_tt_from%std_dev, jd_tt_to%std_dev]
    call sky_u_corr(4, corr, cbuf, cp)
    detail%code = 0
    code = c_precess_equatorial_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(4, 2, names, ov, os, onote, grad, tmp)
    out = tmp
  end subroutine sky_precess_equatorial_m

  subroutine sky_equatorial_to_galactic_m(right_ascension, declination, out, err, corr)
    type(measured), intent(in) :: right_ascension
    type(measured), intent(in) :: declination
    type(sky_measured_result), intent(out) :: out(2)
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(2)
    real(c_double) :: v(2), u(2), ov(2), os(2), grad(4), cbuf(4)
    integer(c_int32_t) :: onote(2), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(2)
    names = [character(len=24) :: "right_ascension", "declination"]
    v = [right_ascension%value, declination%value]
    u = [right_ascension%std_dev, declination%std_dev]
    call sky_u_corr(2, corr, cbuf, cp)
    detail%code = 0
    code = c_equatorial_to_galactic_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(2, 2, names, ov, os, onote, grad, tmp)
    out = tmp
  end subroutine sky_equatorial_to_galactic_m

  subroutine sky_galactic_to_equatorial_m(longitude, latitude, out, err, corr)
    type(measured), intent(in) :: longitude
    type(measured), intent(in) :: latitude
    type(sky_measured_result), intent(out) :: out(2)
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(2)
    real(c_double) :: v(2), u(2), ov(2), os(2), grad(4), cbuf(4)
    integer(c_int32_t) :: onote(2), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(2)
    names = [character(len=24) :: "longitude", "latitude"]
    v = [longitude%value, latitude%value]
    u = [longitude%std_dev, latitude%std_dev]
    call sky_u_corr(2, corr, cbuf, cp)
    detail%code = 0
    code = c_galactic_to_equatorial_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(2, 2, names, ov, os, onote, grad, tmp)
    out = tmp
  end subroutine sky_galactic_to_equatorial_m

  subroutine sky_phase_angle_m(elongation, sun_distance_km, moon_distance_km, out, err, corr)
    type(measured), intent(in) :: elongation
    type(measured), intent(in) :: sun_distance_km
    type(measured), intent(in) :: moon_distance_km
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(3)
    real(c_double) :: v(3), u(3), ov(1), os(1), grad(3), cbuf(9)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "elongation", "sun_distance_km", "moon_distance_km"]
    v = [elongation%value, sun_distance_km%value, moon_distance_km%value]
    u = [elongation%std_dev, sun_distance_km%std_dev, moon_distance_km%std_dev]
    call sky_u_corr(3, corr, cbuf, cp)
    detail%code = 0
    code = c_phase_angle_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(3, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_phase_angle_m

  subroutine sky_bright_limb_angle_m(sun_right_ascension, sun_declination, moon_right_ascension, &
    moon_declination, out, err, corr)
    type(measured), intent(in) :: sun_right_ascension
    type(measured), intent(in) :: sun_declination
    type(measured), intent(in) :: moon_right_ascension
    type(measured), intent(in) :: moon_declination
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(4)
    real(c_double) :: v(4), u(4), ov(1), os(1), grad(4), cbuf(16)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "sun_right_ascension", "sun_declination", &
      "moon_right_ascension", "moon_declination"]
    v = [sun_right_ascension%value, sun_declination%value, moon_right_ascension%value, &
      moon_declination%value]
    u = [sun_right_ascension%std_dev, sun_declination%std_dev, moon_right_ascension%std_dev, &
      moon_declination%std_dev]
    call sky_u_corr(4, corr, cbuf, cp)
    detail%code = 0
    code = c_bright_limb_angle_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(4, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_bright_limb_angle_m

  subroutine sky_moon_topocentric_m(jd_ut1, delta_t, latitude, longitude, height_m, out, err, corr)
    type(measured), intent(in) :: jd_ut1
    type(measured), intent(in) :: delta_t
    type(measured), intent(in) :: latitude
    type(measured), intent(in) :: longitude
    type(measured), intent(in) :: height_m
    type(sky_measured_result), intent(out) :: out(2)
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(5)
    real(c_double) :: v(5), u(5), ov(2), os(2), grad(10), cbuf(25)
    integer(c_int32_t) :: onote(2), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(2)
    names = [character(len=24) :: "jd_ut1", "delta_t", "latitude", "longitude", "height_m"]
    v = [jd_ut1%value, delta_t%value, latitude%value, longitude%value, height_m%value]
    u = [jd_ut1%std_dev, delta_t%std_dev, latitude%std_dev, longitude%std_dev, height_m%std_dev]
    call sky_u_corr(5, corr, cbuf, cp)
    detail%code = 0
    code = c_moon_topocentric_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(5, 2, names, ov, os, onote, grad, tmp)
    out = tmp
  end subroutine sky_moon_topocentric_m

  subroutine sky_moon_horizontal_m(jd_ut1, delta_t, latitude, longitude, height_m, out, err, corr)
    type(measured), intent(in) :: jd_ut1
    type(measured), intent(in) :: delta_t
    type(measured), intent(in) :: latitude
    type(measured), intent(in) :: longitude
    type(measured), intent(in) :: height_m
    type(sky_measured_result), intent(out) :: out(2)
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(5)
    real(c_double) :: v(5), u(5), ov(2), os(2), grad(10), cbuf(25)
    integer(c_int32_t) :: onote(2), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(2)
    names = [character(len=24) :: "jd_ut1", "delta_t", "latitude", "longitude", "height_m"]
    v = [jd_ut1%value, delta_t%value, latitude%value, longitude%value, height_m%value]
    u = [jd_ut1%std_dev, delta_t%std_dev, latitude%std_dev, longitude%std_dev, height_m%std_dev]
    call sky_u_corr(5, corr, cbuf, cp)
    detail%code = 0
    code = c_moon_horizontal_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(5, 2, names, ov, os, onote, grad, tmp)
    out = tmp
  end subroutine sky_moon_horizontal_m

  subroutine sky_geocentric_observer_m(latitude, height_m, out, err, corr)
    type(measured), intent(in) :: latitude
    type(measured), intent(in) :: height_m
    type(sky_measured_result), intent(out) :: out(2)
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(2)
    real(c_double) :: v(2), u(2), ov(2), os(2), grad(4), cbuf(4)
    integer(c_int32_t) :: onote(2), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(2)
    names = [character(len=24) :: "latitude", "height_m"]
    v = [latitude%value, height_m%value]
    u = [latitude%std_dev, height_m%std_dev]
    call sky_u_corr(2, corr, cbuf, cp)
    detail%code = 0
    code = c_geocentric_observer_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(2, 2, names, ov, os, onote, grad, tmp)
    out = tmp
  end subroutine sky_geocentric_observer_m

  subroutine sky_topocentric_equatorial_m(right_ascension, declination, distance_km, latitude, &
    height_m, local_sidereal_time, out, err, corr)
    type(measured), intent(in) :: right_ascension
    type(measured), intent(in) :: declination
    type(measured), intent(in) :: distance_km
    type(measured), intent(in) :: latitude
    type(measured), intent(in) :: height_m
    type(measured), intent(in) :: local_sidereal_time
    type(sky_measured_result), intent(out) :: out(2)
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(6)
    real(c_double) :: v(6), u(6), ov(2), os(2), grad(12), cbuf(36)
    integer(c_int32_t) :: onote(2), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(2)
    names = [character(len=24) :: "right_ascension", "declination", "distance_km", "latitude", &
      "height_m", "local_sidereal_time"]
    v = [right_ascension%value, declination%value, distance_km%value, latitude%value, &
      height_m%value, local_sidereal_time%value]
    u = [right_ascension%std_dev, declination%std_dev, distance_km%std_dev, latitude%std_dev, &
      height_m%std_dev, local_sidereal_time%std_dev]
    call sky_u_corr(6, corr, cbuf, cp)
    detail%code = 0
    code = c_topocentric_equatorial_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(6, 2, names, ov, os, onote, grad, tmp)
    out = tmp
  end subroutine sky_topocentric_equatorial_m

  subroutine sky_refraction_from_apparent_m(altitude, pressure_hpa, temperature_c, out, err, corr)
    type(measured), intent(in) :: altitude
    type(measured), intent(in) :: pressure_hpa
    type(measured), intent(in) :: temperature_c
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(3)
    real(c_double) :: v(3), u(3), ov(1), os(1), grad(3), cbuf(9)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "altitude", "pressure_hpa", "temperature_c"]
    v = [altitude%value, pressure_hpa%value, temperature_c%value]
    u = [altitude%std_dev, pressure_hpa%std_dev, temperature_c%std_dev]
    call sky_u_corr(3, corr, cbuf, cp)
    detail%code = 0
    code = c_refraction_from_apparent_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(3, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_refraction_from_apparent_m

  subroutine sky_refraction_from_true_m(altitude, pressure_hpa, temperature_c, out, err, corr)
    type(measured), intent(in) :: altitude
    type(measured), intent(in) :: pressure_hpa
    type(measured), intent(in) :: temperature_c
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(3)
    real(c_double) :: v(3), u(3), ov(1), os(1), grad(3), cbuf(9)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "altitude", "pressure_hpa", "temperature_c"]
    v = [altitude%value, pressure_hpa%value, temperature_c%value]
    u = [altitude%std_dev, pressure_hpa%std_dev, temperature_c%std_dev]
    call sky_u_corr(3, corr, cbuf, cp)
    detail%code = 0
    code = c_refraction_from_true_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(3, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_refraction_from_true_m

  subroutine sky_equation_of_time_m(jd_tt, out, err, corr)
    type(measured), intent(in) :: jd_tt
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(1)
    real(c_double) :: v(1), u(1), ov(1), os(1), grad(1), cbuf(1)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "jd_tt"]
    v = [jd_tt%value]
    u = [jd_tt%std_dev]
    call sky_u_corr(1, corr, cbuf, cp)
    detail%code = 0
    code = c_equation_of_time_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(1, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_equation_of_time_m

  subroutine sky_sun_hour_angle_m(jd_ut1, delta_t, longitude, out, err, corr)
    type(measured), intent(in) :: jd_ut1
    type(measured), intent(in) :: delta_t
    type(measured), intent(in) :: longitude
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(3)
    real(c_double) :: v(3), u(3), ov(1), os(1), grad(3), cbuf(9)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "jd_ut1", "delta_t", "longitude"]
    v = [jd_ut1%value, delta_t%value, longitude%value]
    u = [jd_ut1%std_dev, delta_t%std_dev, longitude%std_dev]
    call sky_u_corr(3, corr, cbuf, cp)
    detail%code = 0
    code = c_sun_hour_angle_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(3, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_sun_hour_angle_m

  subroutine sky_sun_horizontal_m(jd_ut1, delta_t, latitude, longitude, out, err, corr)
    type(measured), intent(in) :: jd_ut1
    type(measured), intent(in) :: delta_t
    type(measured), intent(in) :: latitude
    type(measured), intent(in) :: longitude
    type(sky_measured_result), intent(out) :: out(2)
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(4)
    real(c_double) :: v(4), u(4), ov(2), os(2), grad(8), cbuf(16)
    integer(c_int32_t) :: onote(2), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(2)
    names = [character(len=24) :: "jd_ut1", "delta_t", "latitude", "longitude"]
    v = [jd_ut1%value, delta_t%value, latitude%value, longitude%value]
    u = [jd_ut1%std_dev, delta_t%std_dev, latitude%std_dev, longitude%std_dev]
    call sky_u_corr(4, corr, cbuf, cp)
    detail%code = 0
    code = c_sun_horizontal_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(4, 2, names, ov, os, onote, grad, tmp)
    out = tmp
  end subroutine sky_sun_horizontal_m

  subroutine sky_tt_from_ut1_m(jd_ut1, delta_t, out, err, corr)
    type(measured), intent(in) :: jd_ut1
    type(measured), intent(in) :: delta_t
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(2)
    real(c_double) :: v(2), u(2), ov(1), os(1), grad(2), cbuf(4)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "jd_ut1", "delta_t"]
    v = [jd_ut1%value, delta_t%value]
    u = [jd_ut1%std_dev, delta_t%std_dev]
    call sky_u_corr(2, corr, cbuf, cp)
    detail%code = 0
    code = c_tt_from_ut1_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(2, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_tt_from_ut1_m

  subroutine sky_ut1_from_tt_m(jd_tt, delta_t, out, err, corr)
    type(measured), intent(in) :: jd_tt
    type(measured), intent(in) :: delta_t
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(2)
    real(c_double) :: v(2), u(2), ov(1), os(1), grad(2), cbuf(4)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "jd_tt", "delta_t"]
    v = [jd_tt%value, delta_t%value]
    u = [jd_tt%std_dev, delta_t%std_dev]
    call sky_u_corr(2, corr, cbuf, cp)
    detail%code = 0
    code = c_ut1_from_tt_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(2, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_ut1_from_tt_m

  subroutine sky_jd_from_unix_m(seconds, out, err, corr)
    type(measured), intent(in) :: seconds
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(1)
    real(c_double) :: v(1), u(1), ov(1), os(1), grad(1), cbuf(1)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "seconds"]
    v = [seconds%value]
    u = [seconds%std_dev]
    call sky_u_corr(1, corr, cbuf, cp)
    detail%code = 0
    code = c_jd_from_unix_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(1, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_jd_from_unix_m

  subroutine sky_unix_from_jd_m(jd, out, err, corr)
    type(measured), intent(in) :: jd
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(1)
    real(c_double) :: v(1), u(1), ov(1), os(1), grad(1), cbuf(1)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "jd"]
    v = [jd%value]
    u = [jd%std_dev]
    call sky_u_corr(1, corr, cbuf, cp)
    detail%code = 0
    code = c_unix_from_jd_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(1, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_unix_from_jd_m

  subroutine sky_moon_position_m(jd_tt, out, err, corr)
    type(measured), intent(in) :: jd_tt
    type(sky_measured_result), intent(out) :: out(7)
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(1)
    real(c_double) :: v(1), u(1), ov(7), os(7), grad(7), cbuf(1)
    integer(c_int32_t) :: onote(7), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(7)
    names = [character(len=24) :: "jd_tt"]
    v = [jd_tt%value]
    u = [jd_tt%std_dev]
    call sky_u_corr(1, corr, cbuf, cp)
    detail%code = 0
    code = c_moon_position_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(1, 7, names, ov, os, onote, grad, tmp)
    out = tmp
  end subroutine sky_moon_position_m

  subroutine sky_lunar_shadow_radii_m(jd_tt, out, err, corr)
    type(measured), intent(in) :: jd_tt
    type(sky_measured_result), intent(out) :: out(2)
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(1)
    real(c_double) :: v(1), u(1), ov(2), os(2), grad(2), cbuf(1)
    integer(c_int32_t) :: onote(2), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(2)
    names = [character(len=24) :: "jd_tt"]
    v = [jd_tt%value]
    u = [jd_tt%std_dev]
    call sky_u_corr(1, corr, cbuf, cp)
    detail%code = 0
    code = c_lunar_shadow_radii_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(1, 2, names, ov, os, onote, grad, tmp)
    out = tmp
  end subroutine sky_lunar_shadow_radii_m

  subroutine sky_next_moon_quarter_m(jd_tt, out, err, corr)
    type(measured), intent(in) :: jd_tt
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(1)
    real(c_double) :: v(1), u(1), ov(1), os(1), grad(1), cbuf(1)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "jd_tt"]
    v = [jd_tt%value]
    u = [jd_tt%std_dev]
    call sky_u_corr(1, corr, cbuf, cp)
    detail%code = 0
    code = c_next_moon_quarter_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(1, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_next_moon_quarter_m

  subroutine sky_next_moon_apsis_m(jd_tt, out, err, corr)
    type(measured), intent(in) :: jd_tt
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(1)
    real(c_double) :: v(1), u(1), ov(1), os(1), grad(1), cbuf(1)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "jd_tt"]
    v = [jd_tt%value]
    u = [jd_tt%std_dev]
    call sky_u_corr(1, corr, cbuf, cp)
    detail%code = 0
    code = c_next_moon_apsis_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(1, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_next_moon_apsis_m

  subroutine sky_next_moon_node_m(jd_tt, out, err, corr)
    type(measured), intent(in) :: jd_tt
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(1)
    real(c_double) :: v(1), u(1), ov(1), os(1), grad(1), cbuf(1)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "jd_tt"]
    v = [jd_tt%value]
    u = [jd_tt%std_dev]
    call sky_u_corr(1, corr, cbuf, cp)
    detail%code = 0
    code = c_next_moon_node_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(1, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_next_moon_node_m

  subroutine sky_next_lunar_eclipse_m(jd_tt, out, err, corr)
    type(measured), intent(in) :: jd_tt
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(1)
    real(c_double) :: v(1), u(1), ov(1), os(1), grad(1), cbuf(1)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "jd_tt"]
    v = [jd_tt%value]
    u = [jd_tt%std_dev]
    call sky_u_corr(1, corr, cbuf, cp)
    detail%code = 0
    code = c_next_lunar_eclipse_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(1, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_next_lunar_eclipse_m

  subroutine sky_next_solar_eclipse_m(jd_tt, out, err, corr)
    type(measured), intent(in) :: jd_tt
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(1)
    real(c_double) :: v(1), u(1), ov(1), os(1), grad(1), cbuf(1)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "jd_tt"]
    v = [jd_tt%value]
    u = [jd_tt%std_dev]
    call sky_u_corr(1, corr, cbuf, cp)
    detail%code = 0
    code = c_next_solar_eclipse_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(1, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_next_solar_eclipse_m

  subroutine sky_next_solar_longitude_m(jd_tt, longitude, out, err, corr)
    type(measured), intent(in) :: jd_tt
    type(measured), intent(in) :: longitude
    type(sky_measured_result), intent(out) :: out
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(2)
    real(c_double) :: v(2), u(2), ov(1), os(1), grad(2), cbuf(4)
    integer(c_int32_t) :: onote(1), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(1)
    names = [character(len=24) :: "jd_tt", "longitude"]
    v = [jd_tt%value, longitude%value]
    u = [jd_tt%std_dev, longitude%std_dev]
    call sky_u_corr(2, corr, cbuf, cp)
    detail%code = 0
    code = c_next_solar_longitude_propagate(v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(2, 1, names, ov, os, onote, grad, tmp)
    out = tmp(1)
  end subroutine sky_next_solar_longitude_m

  subroutine sky_next_apsis_kepler_m(apsis, jd_tt, epoch_jd_tt, mean_anomaly, mean_motion, &
    semi_major_axis, eccentricity, out, err, corr)
    integer(c_int32_t), intent(in) :: apsis
    type(measured), intent(in) :: jd_tt
    type(measured), intent(in) :: epoch_jd_tt
    type(measured), intent(in) :: mean_anomaly
    type(measured), intent(in) :: mean_motion
    type(measured), intent(in) :: semi_major_axis
    type(measured), intent(in) :: eccentricity
    type(sky_measured_result), intent(out) :: out(2)
    type(sky_error), intent(out) :: err
    real(c_double), intent(in), optional :: corr(:, :)
    character(len=24) :: names(6)
    real(c_double) :: v(6), u(6), ov(2), os(2), grad(12), cbuf(36)
    integer(c_int32_t) :: onote(2), code
    type(c_ptr) :: cp
    type(c_error_detail) :: detail
    type(sky_measured_result) :: tmp(2)
    names = [character(len=24) :: "jd_tt", "epoch_jd_tt", "mean_anomaly", "mean_motion", &
      "semi_major_axis", "eccentricity"]
    v = [jd_tt%value, epoch_jd_tt%value, mean_anomaly%value, mean_motion%value, &
      semi_major_axis%value, eccentricity%value]
    u = [jd_tt%std_dev, epoch_jd_tt%std_dev, mean_anomaly%std_dev, mean_motion%std_dev, &
      semi_major_axis%std_dev, eccentricity%std_dev]
    call sky_u_corr(6, corr, cbuf, cp)
    detail%code = 0
    code = c_next_apsis_kepler_propagate(apsis, v, u, cp, ov, os, onote, grad, detail)
    call fill_error(code, detail, err)
    if (code /= 0) return
    call sky_u_fill(6, 2, names, ov, os, onote, grad, tmp)
    out = tmp
  end subroutine sky_next_apsis_kepler_m
! END GENERATED MEASURED BODY

end module ricemath_sky
