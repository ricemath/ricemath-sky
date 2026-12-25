! Numbers with an uncertainty: the measured type, the result type, the note text and the
! interfaces to the C functions with the ending _propagate. A plain call does not use this module.
! Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0.
module ricemath_sky_u
  use, intrinsic :: iso_c_binding
  use ricemath_sky_c, only: c_error_detail
  implicit none
  private
  public :: measured, sky_measured_result, sky_note_text, sky_u_fill, sky_u_corr
  public :: SKY_NOTE_NONE, SKY_NOTE_NEAR_LIMIT, SKY_NOTE_UNAVAILABLE
  public :: c_julian_day_propagate, c_delta_t_propagate, c_sun_position_propagate
  public :: c_moon_illumination_propagate, c_illuminated_fraction_propagate
  public :: c_angular_separation_propagate
! BEGIN GENERATED MEASURED (tools/fortran/gen_measured.py) PUBLIC
  public :: c_mean_obliquity_propagate
  public :: c_nutation_propagate
  public :: c_ecliptic_to_equatorial_propagate
  public :: c_equatorial_to_ecliptic_propagate
  public :: c_equatorial_to_horizontal_propagate
  public :: c_horizontal_to_equatorial_propagate
  public :: c_parallactic_angle_propagate
  public :: c_greenwich_mean_sidereal_time_propagate
  public :: c_greenwich_apparent_sidereal_time_propagate
  public :: c_precess_equatorial_propagate
  public :: c_equatorial_to_galactic_propagate
  public :: c_galactic_to_equatorial_propagate
  public :: c_phase_angle_propagate
  public :: c_bright_limb_angle_propagate
  public :: c_moon_topocentric_propagate
  public :: c_moon_horizontal_propagate
  public :: c_geocentric_observer_propagate
  public :: c_topocentric_equatorial_propagate
  public :: c_refraction_from_apparent_propagate
  public :: c_refraction_from_true_propagate
  public :: c_equation_of_time_propagate
  public :: c_sun_hour_angle_propagate
  public :: c_sun_horizontal_propagate
  public :: c_tt_from_ut1_propagate
  public :: c_ut1_from_tt_propagate
  public :: c_jd_from_unix_propagate
  public :: c_unix_from_jd_propagate
  public :: c_moon_position_propagate
  public :: c_lunar_shadow_radii_propagate
  public :: c_next_moon_quarter_propagate
  public :: c_next_moon_apsis_propagate
  public :: c_next_moon_node_propagate
  public :: c_next_lunar_eclipse_propagate
  public :: c_next_solar_eclipse_propagate
  public :: c_next_solar_longitude_propagate
  public :: c_next_apsis_kepler_propagate
! END GENERATED MEASURED PUBLIC

  integer, parameter :: SKY_NOTE_NONE = 0
  integer, parameter :: SKY_NOTE_NEAR_LIMIT = 1
  integer, parameter :: SKY_NOTE_UNAVAILABLE = 2

  ! One input: a value and its standard deviation (same unit as the value).
  type :: measured
    real(c_double) :: value = 0.0_c_double
    real(c_double) :: std_dev = 0.0_c_double
  end type measured

  ! One output. gradient(i) is the partial derivative with respect to input i (in call order).
  ! note is 0, 1 (near_limit) or 2 (unavailable); note_input names the input of a near_limit note.
  type :: sky_measured_result
    real(c_double) :: value = 0.0_c_double
    real(c_double) :: std_dev = 0.0_c_double
    real(c_double) :: gradient(6) = 0.0_c_double
    integer :: n_inputs = 0
    integer :: note = 0
    character(len=32) :: note_input = ' '
  end type sky_measured_result

  interface
    function c_julian_day_propagate(year, month, value, std_dev, corr, out_value, out_std_dev, &
        out_note, out_grad, detail) bind(C, name="rm_sky_julian_day_propagate") result(code)
      import
      integer(c_int32_t), value :: year
      integer(c_int32_t), value :: month
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_julian_day_propagate
    function c_delta_t_propagate(value, std_dev, corr, out_value, out_std_dev, &
        out_note, out_grad, detail) bind(C, name="rm_sky_delta_t_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_delta_t_propagate
    function c_sun_position_propagate(value, std_dev, corr, out_value, out_std_dev, &
        out_note, out_grad, detail) bind(C, name="rm_sky_sun_position_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_sun_position_propagate
    function c_moon_illumination_propagate(value, std_dev, corr, out_value, out_std_dev, &
        out_note, out_grad, detail) bind(C, name="rm_sky_moon_illumination_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_moon_illumination_propagate
    function c_illuminated_fraction_propagate(value, std_dev, corr, out_value, out_std_dev, &
        out_note, out_grad, detail) bind(C, name="rm_sky_illuminated_fraction_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_illuminated_fraction_propagate
    function c_angular_separation_propagate(value, std_dev, corr, out_value, out_std_dev, &
        out_note, out_grad, detail) bind(C, name="rm_sky_angular_separation_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_angular_separation_propagate
! BEGIN GENERATED MEASURED (tools/fortran/gen_measured.py) IFACE
    function c_mean_obliquity_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
      out_grad, detail) &
      bind(C, name="rm_sky_mean_obliquity_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_mean_obliquity_propagate
    function c_nutation_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
      out_grad, detail) &
      bind(C, name="rm_sky_nutation_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_nutation_propagate
    function c_ecliptic_to_equatorial_propagate(value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_ecliptic_to_equatorial_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_ecliptic_to_equatorial_propagate
    function c_equatorial_to_ecliptic_propagate(value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_equatorial_to_ecliptic_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_equatorial_to_ecliptic_propagate
    function c_equatorial_to_horizontal_propagate(value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_equatorial_to_horizontal_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_equatorial_to_horizontal_propagate
    function c_horizontal_to_equatorial_propagate(value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_horizontal_to_equatorial_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_horizontal_to_equatorial_propagate
    function c_parallactic_angle_propagate(value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_parallactic_angle_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_parallactic_angle_propagate
    function c_greenwich_mean_sidereal_time_propagate(value, std_dev, corr, out_value, &
      out_std_dev, out_note, out_grad, detail) &
      bind(C, name="rm_sky_greenwich_mean_sidereal_time_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_greenwich_mean_sidereal_time_propagate
    function c_greenwich_apparent_sidereal_time_propagate(value, std_dev, corr, out_value, &
      out_std_dev, out_note, out_grad, detail) &
      bind(C, name="rm_sky_greenwich_apparent_sidereal_time_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_greenwich_apparent_sidereal_time_propagate
    function c_precess_equatorial_propagate(value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_precess_equatorial_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_precess_equatorial_propagate
    function c_equatorial_to_galactic_propagate(value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_equatorial_to_galactic_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_equatorial_to_galactic_propagate
    function c_galactic_to_equatorial_propagate(value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_galactic_to_equatorial_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_galactic_to_equatorial_propagate
    function c_phase_angle_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
      out_grad, detail) &
      bind(C, name="rm_sky_phase_angle_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_phase_angle_propagate
    function c_bright_limb_angle_propagate(value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_bright_limb_angle_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_bright_limb_angle_propagate
    function c_moon_topocentric_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
      out_grad, detail) &
      bind(C, name="rm_sky_moon_topocentric_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_moon_topocentric_propagate
    function c_moon_horizontal_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
      out_grad, detail) &
      bind(C, name="rm_sky_moon_horizontal_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_moon_horizontal_propagate
    function c_geocentric_observer_propagate(value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_geocentric_observer_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_geocentric_observer_propagate
    function c_topocentric_equatorial_propagate(value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_topocentric_equatorial_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_topocentric_equatorial_propagate
    function c_refraction_from_apparent_propagate(value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_refraction_from_apparent_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_refraction_from_apparent_propagate
    function c_refraction_from_true_propagate(value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_refraction_from_true_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_refraction_from_true_propagate
    function c_equation_of_time_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
      out_grad, detail) &
      bind(C, name="rm_sky_equation_of_time_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_equation_of_time_propagate
    function c_sun_hour_angle_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
      out_grad, detail) &
      bind(C, name="rm_sky_sun_hour_angle_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_sun_hour_angle_propagate
    function c_sun_horizontal_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
      out_grad, detail) &
      bind(C, name="rm_sky_sun_horizontal_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_sun_horizontal_propagate
    function c_tt_from_ut1_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
      out_grad, detail) &
      bind(C, name="rm_sky_tt_from_ut1_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_tt_from_ut1_propagate
    function c_ut1_from_tt_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
      out_grad, detail) &
      bind(C, name="rm_sky_ut1_from_tt_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_ut1_from_tt_propagate
    function c_jd_from_unix_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
      out_grad, detail) &
      bind(C, name="rm_sky_jd_from_unix_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_jd_from_unix_propagate
    function c_unix_from_jd_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
      out_grad, detail) &
      bind(C, name="rm_sky_unix_from_jd_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_unix_from_jd_propagate
    function c_moon_position_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
      out_grad, detail) &
      bind(C, name="rm_sky_moon_position_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_moon_position_propagate
    function c_lunar_shadow_radii_propagate(value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_lunar_shadow_radii_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_lunar_shadow_radii_propagate
    function c_next_moon_quarter_propagate(value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_next_moon_quarter_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_next_moon_quarter_propagate
    function c_next_moon_apsis_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
      out_grad, detail) &
      bind(C, name="rm_sky_next_moon_apsis_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_next_moon_apsis_propagate
    function c_next_moon_node_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
      out_grad, detail) &
      bind(C, name="rm_sky_next_moon_node_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_next_moon_node_propagate
    function c_next_lunar_eclipse_propagate(value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_next_lunar_eclipse_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_next_lunar_eclipse_propagate
    function c_next_solar_eclipse_propagate(value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_next_solar_eclipse_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_next_solar_eclipse_propagate
    function c_next_solar_longitude_propagate(value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_next_solar_longitude_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_next_solar_longitude_propagate
    function c_next_apsis_kepler_propagate(apsis, value, std_dev, corr, out_value, out_std_dev, &
      out_note, out_grad, detail) &
      bind(C, name="rm_sky_next_apsis_kepler_propagate") result(code)
      import
      integer(c_int32_t), value :: apsis
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_next_apsis_kepler_propagate
! END GENERATED MEASURED IFACE
  end interface

contains

  ! Row-major copy of the optional correlation matrix; the pointer is null when it is absent
  ! (the C library then uses the identity).
  subroutine sky_u_corr(n, corr, buf, ptr)
    integer, intent(in) :: n
    real(c_double), intent(in), optional :: corr(:, :)
    real(c_double), intent(out), target :: buf(n * n)
    type(c_ptr), intent(out) :: ptr
    integer :: i, j
    ptr = c_null_ptr
    buf = 0.0_c_double
    if (.not. present(corr)) return
    do i = 1, n
      do j = 1, n
        buf((i - 1) * n + j) = corr(i, j)
      end do
    end do
    ptr = c_loc(buf)
  end subroutine sky_u_corr

  ! Copy the C buffers into the results. names(i) is the name of input i; grad is row-major
  ! (output, input).
  subroutine sky_u_fill(n, m, names, ov, os, onote, grad, out)
    integer, intent(in) :: n, m
    character(len=*), intent(in) :: names(n)
    real(c_double), intent(in) :: ov(m), os(m), grad(m * n)
    integer(c_int32_t), intent(in) :: onote(m)
    type(sky_measured_result), intent(out) :: out(m)
    integer :: k, i, pos
    do k = 1, m
      out(k)%value = ov(k)
      out(k)%std_dev = os(k)
      out(k)%n_inputs = n
      out(k)%gradient = 0.0_c_double
      do i = 1, n
        out(k)%gradient(i) = grad((k - 1) * n + i)
      end do
      out(k)%note = int(iand(onote(k), 255_c_int32_t))
      out(k)%note_input = ' '
      pos = int(onote(k) / 256)
      if (out(k)%note == SKY_NOTE_NEAR_LIMIT .and. pos >= 1 .and. pos <= n) then
        out(k)%note_input = names(pos)
      end if
    end do
  end subroutine sky_u_fill

  ! The text of the note: empty, "near_limit: <input>" or "unavailable: <reason>".
  function sky_note_text(r) result(text)
    type(sky_measured_result), intent(in) :: r
    character(len=:), allocatable :: text
    select case (r%note)
    case (SKY_NOTE_NEAR_LIMIT)
      if (len_trim(r%note_input) > 0) then
        text = 'near_limit: ' // trim(r%note_input)
      else
        text = 'near_limit: a seam is near'
      end if
    case (SKY_NOTE_UNAVAILABLE)
      text = 'unavailable: no single slope, value and std_dev are NaN'
    case default
      text = ''
    end select
  end function sky_note_text

end module ricemath_sky_u
