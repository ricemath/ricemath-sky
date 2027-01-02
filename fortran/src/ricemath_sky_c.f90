! Interfaces to the C library of capi/ (header capi/include/ricemath_sky.h).
! Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0.
module ricemath_sky_c
  use, intrinsic :: iso_c_binding
  implicit none
  private
  public :: sky_sun_times_values, c_sun_times
  public :: c_error_detail, c_error_kind, c_error_kind_name, c_version
  public :: c_calendar_date
  public :: c_delta_t
  public :: c_tt_from_ut1
  public :: c_ut1_from_tt
  public :: c_mean_obliquity
  public :: c_mean_obliquity_batch
  public :: c_greenwich_mean_sidereal_time_batch
  public :: c_illuminated_fraction_batch
  public :: c_tt_from_ut1_batch
  public :: c_ut1_from_tt_batch
  public :: c_nutation
  public :: c_ecliptic_to_equatorial
  public :: c_equatorial_to_horizontal
  public :: c_greenwich_mean_sidereal_time
  public :: c_greenwich_apparent_sidereal_time
  public :: c_angular_separation
  public :: c_sun_position
  public :: c_moon_position
  public :: c_geocentric_observer
  public :: c_topocentric_equatorial
  public :: c_refraction_from_apparent
  public :: c_phase_angle
  public :: c_illuminated_fraction
  public :: c_bright_limb_angle
  public :: c_moon_illumination
  public :: c_next_moon_quarter
  public :: c_sun_rise_set
  public :: c_moon_rise_set
  public :: c_twilight
  public :: c_rise_transit_set
  public :: c_next_apsis_kepler
  public :: c_next_apsis_search
  public :: c_planet_transit_search
  public :: c_julian_day
  public :: c_day_of_year
  public :: c_gregorian_easter
  public :: c_day_of_week
  public :: c_jd_from_unix
  public :: c_moon_topocentric
  public :: c_equation_of_time
  public :: c_sun_hour_angle
  public :: c_sun_horizontal
  public :: c_next_moon_apsis
  public :: c_next_moon_node
  public :: c_next_lunar_eclipse
  public :: c_next_solar_eclipse
  public :: c_constellation_at, c_constellation_at_b1875, c_local_solar_eclipse
  public :: c_next_solar_longitude
  public :: c_equinox_solstice
  public :: c_lunar_shadow_radii
  public :: c_parallactic_angle
  public :: c_unix_from_jd
  public :: c_moon_horizontal
  public :: c_refraction_from_true
  public :: c_equatorial_to_ecliptic
  public :: c_horizontal_to_equatorial
  public :: c_precess_equatorial
  public :: c_equatorial_to_galactic
  public :: c_galactic_to_equatorial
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
  public :: sky_body_fn, sky_position_fn, sky_distance_fn

  type, bind(C) :: c_error_detail
    integer(c_int32_t) :: code
    integer(c_int32_t) :: set
    integer(c_int64_t) :: expected
    integer(c_int64_t) :: found
    integer(c_int64_t) :: index
    real(c_double) :: expected_value
    real(c_double) :: found_value
    character(kind=c_char) :: field(32)
    character(kind=c_char) :: reason(128)
  end type c_error_detail

  type, bind(C) :: sky_calendar_date_values
    integer(c_int32_t) :: year
    integer(c_int32_t) :: month
    real(c_double) :: day
  end type sky_calendar_date_values

  type, bind(C) :: sky_equatorial
    real(c_double) :: right_ascension
    real(c_double) :: declination
  end type sky_equatorial

  type, bind(C) :: sky_horizontal
    real(c_double) :: azimuth
    real(c_double) :: altitude
  end type sky_horizontal

  type, bind(C) :: sky_nutation_values
    real(c_double) :: longitude
    real(c_double) :: obliquity
  end type sky_nutation_values

  type, bind(C) :: sky_sun_position_values
    real(c_double) :: true_longitude
    real(c_double) :: apparent_longitude
    real(c_double) :: distance
    real(c_double) :: right_ascension
    real(c_double) :: declination
  end type sky_sun_position_values

  type, bind(C) :: sky_moon_position_values
    real(c_double) :: longitude
    real(c_double) :: latitude
    real(c_double) :: distance
    real(c_double) :: parallax
    real(c_double) :: apparent_longitude
    real(c_double) :: right_ascension
    real(c_double) :: declination
  end type sky_moon_position_values

  type, bind(C) :: sky_observer_position
    real(c_double) :: rho_sin
    real(c_double) :: rho_cos
  end type sky_observer_position

  type, bind(C) :: sky_moon_illumination_values
    real(c_double) :: elongation
    real(c_double) :: phase_angle
    real(c_double) :: illuminated_fraction
  end type sky_moon_illumination_values

  type, bind(C) :: sky_moon_quarter
    integer(c_int32_t) :: quarter
    real(c_double) :: jd_tt
  end type sky_moon_quarter

  type, bind(C) :: sky_body_state
    real(c_double) :: right_ascension
    real(c_double) :: declination
    real(c_double) :: standard_altitude
  end type sky_body_state

  type, bind(C) :: sky_day_events
    real(c_double) :: rise
    real(c_double) :: transit
    real(c_double) :: set
    integer(c_int32_t) :: has_rise
    integer(c_int32_t) :: has_transit
    integer(c_int32_t) :: has_set
  end type sky_day_events

  type, bind(C) :: sky_ecliptic
    real(c_double) :: longitude
    real(c_double) :: latitude
  end type sky_ecliptic

  type, bind(C) :: sky_hour_angle_declination
    real(c_double) :: hour_angle
    real(c_double) :: declination
  end type sky_hour_angle_declination

  type, bind(C) :: sky_galactic
    real(c_double) :: longitude
    real(c_double) :: latitude
  end type sky_galactic

  type, bind(C) :: sky_sky_position
    real(c_double) :: right_ascension
    real(c_double) :: declination
    real(c_double) :: distance
  end type sky_sky_position

  type, bind(C) :: sky_apsis_event
    real(c_double) :: jd_tt
    real(c_double) :: distance
  end type sky_apsis_event

  type, bind(C) :: sky_transit
    integer(c_int32_t) :: has_transit
    integer(c_int32_t) :: has_interior
    real(c_double) :: exterior_ingress
    real(c_double) :: interior_ingress
    real(c_double) :: greatest
    real(c_double) :: interior_egress
    real(c_double) :: exterior_egress
    real(c_double) :: min_separation
  end type sky_transit

  type, bind(C) :: sky_moon_apsis
    integer(c_int32_t) :: perigee
    real(c_double) :: jd_tt
    real(c_double) :: distance
  end type sky_moon_apsis

  type, bind(C) :: sky_moon_node
    integer(c_int32_t) :: ascending
    real(c_double) :: jd_tt
  end type sky_moon_node

  type, bind(C) :: sky_lunar_eclipse
    integer(c_int32_t) :: kind
    real(c_double) :: jd_tt
    real(c_double) :: separation
    real(c_double) :: umbral_magnitude
    real(c_double) :: penumbral_magnitude
  end type sky_lunar_eclipse

  type, bind(C) :: sky_solar_eclipse
    integer(c_int32_t) :: kind
    real(c_double) :: jd_tt
    real(c_double) :: axis_distance
  end type sky_solar_eclipse

  type, bind(C) :: sky_constellation_boundary
    real(c_double) :: ra_low
    real(c_double) :: ra_high
    real(c_double) :: dec_low
    character(kind=c_char) :: abbreviation(3)
  end type sky_constellation_boundary

  type, bind(C) :: sky_constellation
    integer(c_int32_t) :: has_match
    character(kind=c_char) :: abbreviation(3)
  end type sky_constellation

  type, bind(C) :: sky_local_eclipse
    integer(c_int32_t) :: has_eclipse
    integer(c_int32_t) :: has_second_contact
    integer(c_int32_t) :: has_third_contact
    integer(c_int32_t) :: kind
    real(c_double) :: maximum_jd_tt
    real(c_double) :: maximum_sun_altitude
    real(c_double) :: magnitude
    real(c_double) :: moon_sun_ratio
    real(c_double) :: first_contact_jd_tt
    real(c_double) :: first_contact_sun_altitude
    real(c_double) :: second_contact_jd_tt
    real(c_double) :: second_contact_sun_altitude
    real(c_double) :: third_contact_jd_tt
    real(c_double) :: third_contact_sun_altitude
    real(c_double) :: fourth_contact_jd_tt
    real(c_double) :: fourth_contact_sun_altitude
  end type sky_local_eclipse

  abstract interface
    function sky_body_fn(ctx, jd_tt, out) bind(C) result(code)
      import :: c_ptr, c_double, c_int32_t, sky_body_state
      type(c_ptr), value :: ctx
      real(c_double), value :: jd_tt
      type(sky_body_state), intent(out) :: out
      integer(c_int32_t) :: code
    end function sky_body_fn
    function sky_position_fn(ctx, jd_tt, out) bind(C) result(code)
      import :: c_ptr, c_double, c_int32_t, sky_sky_position
      type(c_ptr), value :: ctx
      real(c_double), value :: jd_tt
      type(sky_sky_position), intent(out) :: out
      integer(c_int32_t) :: code
    end function sky_position_fn
    function sky_distance_fn(ctx, jd_tt, out) bind(C) result(code)
      import :: c_ptr, c_double, c_int32_t
      type(c_ptr), value :: ctx
      real(c_double), value :: jd_tt
      real(c_double), intent(out) :: out
      integer(c_int32_t) :: code
    end function sky_distance_fn
  end interface

  type, bind(C) :: sky_sun_times_values
    real(c_double) :: sunrise
    real(c_double) :: noon
    real(c_double) :: sunset
    real(c_double) :: civil_dawn
    real(c_double) :: civil_dusk
    real(c_double) :: nautical_dawn
    real(c_double) :: nautical_dusk
    real(c_double) :: astronomical_dawn
    real(c_double) :: astronomical_dusk
    integer(c_int32_t) :: has_sunrise
    integer(c_int32_t) :: has_noon
    integer(c_int32_t) :: has_sunset
    integer(c_int32_t) :: has_civil_dawn
    integer(c_int32_t) :: has_civil_dusk
    integer(c_int32_t) :: has_nautical_dawn
    integer(c_int32_t) :: has_nautical_dusk
    integer(c_int32_t) :: has_astronomical_dawn
    integer(c_int32_t) :: has_astronomical_dusk
    real(c_double) :: day_length
    integer(c_int32_t) :: kind
    real(c_double) :: delta_t
  end type sky_sun_times_values

  interface
    function c_sun_times(year, month, day, utc_offset_hours, latitude_deg, longitude_deg, out, detail) &
      bind(C, name="rm_sky_sun_times") result(code)
      import :: c_int32_t, c_double, sky_sun_times_values, c_error_detail
      integer(c_int32_t), value :: year, month, day
      real(c_double), value :: utc_offset_hours, latitude_deg, longitude_deg
      type(sky_sun_times_values), intent(out) :: out
      type(c_error_detail), intent(out) :: detail
      integer(c_int32_t) :: code
    end function c_sun_times
    function c_calendar_date(jd, out, detail) &
      bind(C, name="rm_sky_calendar_date") result(code)
      import
      real(c_double), value :: jd
      type(sky_calendar_date_values), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_calendar_date
    function c_delta_t(year, out, detail) &
      bind(C, name="rm_sky_delta_t") result(code)
      import
      real(c_double), value :: year
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_delta_t
    function c_tt_from_ut1(jd_ut1, delta_t, out, detail) &
      bind(C, name="rm_sky_tt_from_ut1") result(code)
      import
      real(c_double), value :: jd_ut1
      real(c_double), value :: delta_t
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_tt_from_ut1
    function c_ut1_from_tt(jd_tt, delta_t, out, detail) &
      bind(C, name="rm_sky_ut1_from_tt") result(code)
      import
      real(c_double), value :: jd_tt
      real(c_double), value :: delta_t
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_ut1_from_tt
    function c_mean_obliquity(jd_tt, out, detail) &
      bind(C, name="rm_sky_mean_obliquity") result(code)
      import
      real(c_double), value :: jd_tt
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_mean_obliquity
    function c_mean_obliquity_batch(jd_tt, jd_tt_len, out, out_len, detail) &
      bind(C, name="rm_sky_mean_obliquity_batch") result(code)
      import
      real(c_double), intent(in) :: jd_tt(*)
      integer(c_size_t), value :: jd_tt_len
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_mean_obliquity_batch
    function c_greenwich_mean_sidereal_time_batch(jd_ut1, jd_ut1_len, out, out_len, detail) &
      bind(C, name="rm_sky_greenwich_mean_sidereal_time_batch") result(code)
      import
      real(c_double), intent(in) :: jd_ut1(*)
      integer(c_size_t), value :: jd_ut1_len
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_greenwich_mean_sidereal_time_batch
    function c_illuminated_fraction_batch(phase_angle, phase_angle_len, out, out_len, detail) &
      bind(C, name="rm_sky_illuminated_fraction_batch") result(code)
      import
      real(c_double), intent(in) :: phase_angle(*)
      integer(c_size_t), value :: phase_angle_len
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_illuminated_fraction_batch
    function c_tt_from_ut1_batch(jd_ut1, jd_ut1_len, delta_t, delta_t_len, out, out_len, detail) &
      bind(C, name="rm_sky_tt_from_ut1_batch") result(code)
      import
      real(c_double), intent(in) :: jd_ut1(*)
      integer(c_size_t), value :: jd_ut1_len
      real(c_double), intent(in) :: delta_t(*)
      integer(c_size_t), value :: delta_t_len
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_tt_from_ut1_batch
    function c_ut1_from_tt_batch(jd_tt, jd_tt_len, delta_t, delta_t_len, out, out_len, detail) &
      bind(C, name="rm_sky_ut1_from_tt_batch") result(code)
      import
      real(c_double), intent(in) :: jd_tt(*)
      integer(c_size_t), value :: jd_tt_len
      real(c_double), intent(in) :: delta_t(*)
      integer(c_size_t), value :: delta_t_len
      real(c_double), intent(out) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_ut1_from_tt_batch
    function c_nutation(jd_tt, out, detail) &
      bind(C, name="rm_sky_nutation") result(code)
      import
      real(c_double), value :: jd_tt
      type(sky_nutation_values), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_nutation
    function c_ecliptic_to_equatorial(longitude, latitude, obliquity, out, detail) &
      bind(C, name="rm_sky_ecliptic_to_equatorial") result(code)
      import
      real(c_double), value :: longitude
      real(c_double), value :: latitude
      real(c_double), value :: obliquity
      type(sky_equatorial), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_ecliptic_to_equatorial
    function c_equatorial_to_horizontal(hour_angle, declination, latitude, out, detail) &
      bind(C, name="rm_sky_equatorial_to_horizontal") result(code)
      import
      real(c_double), value :: hour_angle
      real(c_double), value :: declination
      real(c_double), value :: latitude
      type(sky_horizontal), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_equatorial_to_horizontal
    function c_greenwich_mean_sidereal_time(jd_ut1, out, detail) &
      bind(C, name="rm_sky_greenwich_mean_sidereal_time") result(code)
      import
      real(c_double), value :: jd_ut1
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_greenwich_mean_sidereal_time
    function c_greenwich_apparent_sidereal_time(jd_ut1, jd_tt, out, detail) &
      bind(C, name="rm_sky_greenwich_apparent_sidereal_time") result(code)
      import
      real(c_double), value :: jd_ut1
      real(c_double), value :: jd_tt
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_greenwich_apparent_sidereal_time
    function c_angular_separation(ra1, dec1, ra2, dec2, out, detail) &
      bind(C, name="rm_sky_angular_separation") result(code)
      import
      real(c_double), value :: ra1
      real(c_double), value :: dec1
      real(c_double), value :: ra2
      real(c_double), value :: dec2
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_angular_separation
    function c_sun_position(jd_tt, out, detail) &
      bind(C, name="rm_sky_sun_position") result(code)
      import
      real(c_double), value :: jd_tt
      type(sky_sun_position_values), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_sun_position
    function c_moon_position(jd_tt, out, detail) &
      bind(C, name="rm_sky_moon_position") result(code)
      import
      real(c_double), value :: jd_tt
      type(sky_moon_position_values), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_moon_position
    function c_geocentric_observer(latitude, height_m, out, detail) &
      bind(C, name="rm_sky_geocentric_observer") result(code)
      import
      real(c_double), value :: latitude
      real(c_double), value :: height_m
      type(sky_observer_position), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_geocentric_observer
    function c_topocentric_equatorial(right_ascension, declination, distance_km, latitude,  &
      height_m, local_sidereal_time, out, detail) &
      bind(C, name="rm_sky_topocentric_equatorial") result(code)
      import
      real(c_double), value :: right_ascension
      real(c_double), value :: declination
      real(c_double), value :: distance_km
      real(c_double), value :: latitude
      real(c_double), value :: height_m
      real(c_double), value :: local_sidereal_time
      type(sky_equatorial), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_topocentric_equatorial
    function c_refraction_from_apparent(altitude, pressure_hpa, temperature_c, out, detail) &
      bind(C, name="rm_sky_refraction_from_apparent") result(code)
      import
      real(c_double), value :: altitude
      real(c_double), value :: pressure_hpa
      real(c_double), value :: temperature_c
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_refraction_from_apparent
    function c_phase_angle(elongation, sun_distance_km, moon_distance_km, out, detail) &
      bind(C, name="rm_sky_phase_angle") result(code)
      import
      real(c_double), value :: elongation
      real(c_double), value :: sun_distance_km
      real(c_double), value :: moon_distance_km
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_phase_angle
    function c_illuminated_fraction(phase_angle, out, detail) &
      bind(C, name="rm_sky_illuminated_fraction") result(code)
      import
      real(c_double), value :: phase_angle
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_illuminated_fraction
    function c_bright_limb_angle(sun_right_ascension, sun_declination, moon_right_ascension,  &
      moon_declination, out, detail) &
      bind(C, name="rm_sky_bright_limb_angle") result(code)
      import
      real(c_double), value :: sun_right_ascension
      real(c_double), value :: sun_declination
      real(c_double), value :: moon_right_ascension
      real(c_double), value :: moon_declination
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_bright_limb_angle
    function c_moon_illumination(jd_tt, out, detail) &
      bind(C, name="rm_sky_moon_illumination") result(code)
      import
      real(c_double), value :: jd_tt
      type(sky_moon_illumination_values), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_moon_illumination
    function c_next_moon_quarter(jd_tt, out, detail) &
      bind(C, name="rm_sky_next_moon_quarter") result(code)
      import
      real(c_double), value :: jd_tt
      type(sky_moon_quarter), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_next_moon_quarter
    function c_sun_rise_set(jd_ut1_start, delta_t, latitude, longitude, out, detail) &
      bind(C, name="rm_sky_sun_rise_set") result(code)
      import
      real(c_double), value :: jd_ut1_start
      real(c_double), value :: delta_t
      real(c_double), value :: latitude
      real(c_double), value :: longitude
      type(sky_day_events), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_sun_rise_set
    function c_moon_rise_set(jd_ut1_start, delta_t, latitude, longitude, out, detail) &
      bind(C, name="rm_sky_moon_rise_set") result(code)
      import
      real(c_double), value :: jd_ut1_start
      real(c_double), value :: delta_t
      real(c_double), value :: latitude
      real(c_double), value :: longitude
      type(sky_day_events), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_moon_rise_set
    function c_twilight(jd_ut1_start, delta_t, latitude, longitude, kind, out, detail) &
      bind(C, name="rm_sky_twilight") result(code)
      import
      real(c_double), value :: jd_ut1_start
      real(c_double), value :: delta_t
      real(c_double), value :: latitude
      real(c_double), value :: longitude
      integer(c_int32_t), value :: kind
      type(sky_day_events), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_twilight
    function c_rise_transit_set(jd_ut1_start, delta_t, latitude, longitude, body, ctx, out,  &
      detail ) &
      bind(C, name="rm_sky_rise_transit_set") result(code)
      import
      real(c_double), value :: jd_ut1_start
      real(c_double), value :: delta_t
      real(c_double), value :: latitude
      real(c_double), value :: longitude
      procedure(sky_body_fn) :: body
      type(c_ptr), value :: ctx
      type(sky_day_events), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_rise_transit_set
    function c_next_apsis_kepler(jd_tt, apsis, epoch_jd_tt, mean_anomaly, mean_motion,  &
      semi_major_axis, eccentricity, out, detail) &
      bind(C, name="rm_sky_next_apsis_kepler") result(code)
      import
      real(c_double), value :: jd_tt
      integer(c_int32_t), value :: apsis
      real(c_double), value :: epoch_jd_tt
      real(c_double), value :: mean_anomaly
      real(c_double), value :: mean_motion
      real(c_double), value :: semi_major_axis
      real(c_double), value :: eccentricity
      type(sky_apsis_event), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_next_apsis_kepler
    function c_next_apsis_search(jd_tt, apsis, step_days, distance, ctx, out, detail) &
      bind(C, name="rm_sky_next_apsis_search") result(code)
      import
      real(c_double), value :: jd_tt
      integer(c_int32_t), value :: apsis
      real(c_double), value :: step_days
      procedure(sky_distance_fn) :: distance
      type(c_ptr), value :: ctx
      type(sky_apsis_event), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_next_apsis_search
    function c_planet_transit_search(jd_tt_start, jd_tt_end, sun_radius_km, planet_radius_km,  &
      sun, planet, ctx, out, detail) &
      bind(C, name="rm_sky_planet_transit_search") result(code)
      import
      real(c_double), value :: jd_tt_start
      real(c_double), value :: jd_tt_end
      real(c_double), value :: sun_radius_km
      real(c_double), value :: planet_radius_km
      procedure(sky_position_fn) :: sun
      procedure(sky_position_fn) :: planet
      type(c_ptr), value :: ctx
      type(sky_transit), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_planet_transit_search
    function c_julian_day(year, month, day, out, detail) &
      bind(C, name="rm_sky_julian_day") result(code)
      import
      integer(c_int32_t), value :: year
      integer(c_int32_t), value :: month
      real(c_double), value :: day
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_julian_day
    function c_day_of_year(year, month, day, out, detail) &
      bind(C, name="rm_sky_day_of_year") result(code)
      import
      integer(c_int32_t), value :: year
      integer(c_int32_t), value :: month
      integer(c_int32_t), value :: day
      integer(c_int32_t), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_day_of_year
    function c_gregorian_easter(year, month, day, detail) &
      bind(C, name="rm_sky_gregorian_easter") result(code)
      import
      integer(c_int32_t), value :: year
      integer(c_int32_t), intent(out) :: month
      integer(c_int32_t), intent(out) :: day
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_gregorian_easter
    function c_day_of_week(jd, out, detail) &
      bind(C, name="rm_sky_day_of_week") result(code)
      import
      real(c_double), value :: jd
      integer(c_int32_t), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_day_of_week
    function c_jd_from_unix(seconds, out, detail) &
      bind(C, name="rm_sky_jd_from_unix") result(code)
      import
      real(c_double), value :: seconds
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_jd_from_unix
    function c_moon_topocentric(jd_ut1, delta_t, latitude, longitude, height_m, out, detail) &
      bind(C, name="rm_sky_moon_topocentric") result(code)
      import
      real(c_double), value :: jd_ut1
      real(c_double), value :: delta_t
      real(c_double), value :: latitude
      real(c_double), value :: longitude
      real(c_double), value :: height_m
      type(sky_equatorial), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_moon_topocentric
    function c_equation_of_time(jd_tt, out, detail) &
      bind(C, name="rm_sky_equation_of_time") result(code)
      import
      real(c_double), value :: jd_tt
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_equation_of_time
    function c_sun_hour_angle(jd_ut1, delta_t, longitude, out, detail) &
      bind(C, name="rm_sky_sun_hour_angle") result(code)
      import
      real(c_double), value :: jd_ut1
      real(c_double), value :: delta_t
      real(c_double), value :: longitude
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_sun_hour_angle
    function c_sun_horizontal(jd_ut1_start, delta_t, latitude, longitude, out, detail) &
      bind(C, name="rm_sky_sun_horizontal") result(code)
      import
      real(c_double), value :: jd_ut1_start
      real(c_double), value :: delta_t
      real(c_double), value :: latitude
      real(c_double), value :: longitude
      type(sky_horizontal), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_sun_horizontal
    function c_next_moon_apsis(jd_tt, out, detail) &
      bind(C, name="rm_sky_next_moon_apsis") result(code)
      import
      real(c_double), value :: jd_tt
      type(sky_moon_apsis), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_next_moon_apsis
    function c_next_moon_node(jd_tt, out, detail) &
      bind(C, name="rm_sky_next_moon_node") result(code)
      import
      real(c_double), value :: jd_tt
      type(sky_moon_node), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_next_moon_node
    function c_next_lunar_eclipse(jd_tt, out, detail) &
      bind(C, name="rm_sky_next_lunar_eclipse") result(code)
      import
      real(c_double), value :: jd_tt
      type(sky_lunar_eclipse), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_next_lunar_eclipse
    function c_next_solar_eclipse(jd_tt, out, detail) &
      bind(C, name="rm_sky_next_solar_eclipse") result(code)
      import
      real(c_double), value :: jd_tt
      type(sky_solar_eclipse), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_next_solar_eclipse
    function c_next_solar_longitude(jd_tt, longitude, out, detail) &
      bind(C, name="rm_sky_next_solar_longitude") result(code)
      import
      real(c_double), value :: jd_tt
      real(c_double), value :: longitude
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_next_solar_longitude
    function c_equinox_solstice(year, k, out, detail) &
      bind(C, name="rm_sky_equinox_solstice") result(code)
      import
      integer(c_int32_t), value :: year
      integer(c_int32_t), value :: k
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_equinox_solstice
    function c_lunar_shadow_radii(jd_tt, umbra, penumbra, detail) &
      bind(C, name="rm_sky_lunar_shadow_radii") result(code)
      import
      real(c_double), value :: jd_tt
      real(c_double), intent(out) :: umbra
      real(c_double), intent(out) :: penumbra
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_lunar_shadow_radii
    function c_parallactic_angle(hour_angle, declination, latitude, out, detail) &
      bind(C, name="rm_sky_parallactic_angle") result(code)
      import
      real(c_double), value :: hour_angle
      real(c_double), value :: declination
      real(c_double), value :: latitude
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_parallactic_angle
    function c_unix_from_jd(jd, out, detail) &
      bind(C, name="rm_sky_unix_from_jd") result(code)
      import
      real(c_double), value :: jd
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_unix_from_jd
    function c_moon_horizontal(jd_ut1, delta_t, latitude, longitude, height_m, out, detail) &
      bind(C, name="rm_sky_moon_horizontal") result(code)
      import
      real(c_double), value :: jd_ut1
      real(c_double), value :: delta_t
      real(c_double), value :: latitude
      real(c_double), value :: longitude
      real(c_double), value :: height_m
      type(sky_horizontal), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_moon_horizontal
    function c_refraction_from_true(altitude, pressure_hpa, temperature_c, out, detail) &
      bind(C, name="rm_sky_refraction_from_true") result(code)
      import
      real(c_double), value :: altitude
      real(c_double), value :: pressure_hpa
      real(c_double), value :: temperature_c
      real(c_double), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_refraction_from_true
    function c_equatorial_to_ecliptic(right_ascension, declination, obliquity, out, detail) &
      bind(C, name="rm_sky_equatorial_to_ecliptic") result(code)
      import
      real(c_double), value :: right_ascension
      real(c_double), value :: declination
      real(c_double), value :: obliquity
      type(sky_ecliptic), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_equatorial_to_ecliptic
    function c_horizontal_to_equatorial(azimuth, altitude, latitude, out, detail) &
      bind(C, name="rm_sky_horizontal_to_equatorial") result(code)
      import
      real(c_double), value :: azimuth
      real(c_double), value :: altitude
      real(c_double), value :: latitude
      type(sky_hour_angle_declination), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_horizontal_to_equatorial
    function c_precess_equatorial(right_ascension, declination, jd_tt_from, jd_tt_to, out,  &
      detail ) &
      bind(C, name="rm_sky_precess_equatorial") result(code)
      import
      real(c_double), value :: right_ascension
      real(c_double), value :: declination
      real(c_double), value :: jd_tt_from
      real(c_double), value :: jd_tt_to
      type(sky_equatorial), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_precess_equatorial
    function c_equatorial_to_galactic(right_ascension, declination, out, detail) &
      bind(C, name="rm_sky_equatorial_to_galactic") result(code)
      import
      real(c_double), value :: right_ascension
      real(c_double), value :: declination
      type(sky_galactic), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_equatorial_to_galactic
    function c_galactic_to_equatorial(longitude, latitude, out, detail) &
      bind(C, name="rm_sky_galactic_to_equatorial") result(code)
      import
      real(c_double), value :: longitude
      real(c_double), value :: latitude
      type(sky_equatorial), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_galactic_to_equatorial
    pure function c_error_kind(code) bind(C, name="rm_sky_error_kind") result(kind)
      import :: c_int32_t
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: kind
    end function c_error_kind
    function c_error_kind_name(code) bind(C, name="rm_sky_error_kind_name") result(name)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: name
    end function c_error_kind_name
    function c_version() bind(C, name="rm_sky_version") result(text)
      import :: c_ptr
      type(c_ptr) :: text
    end function c_version
    function c_constellation_at(ra, dec, jd_tt, boundaries, count, out, detail) &
      bind(C, name="rm_sky_constellation_at") result(code)
      import
      real(c_double), value :: ra, dec, jd_tt
      type(c_ptr), value :: boundaries
      integer(c_size_t), value :: count
      type(sky_constellation), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_constellation_at
    function c_constellation_at_b1875(ra, dec, boundaries, count, out, detail) &
      bind(C, name="rm_sky_constellation_at_b1875") result(code)
      import
      real(c_double), value :: ra, dec
      type(c_ptr), value :: boundaries
      integer(c_size_t), value :: count
      type(sky_constellation), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_constellation_at_b1875
    function c_local_solar_eclipse(jd_tt, delta_t, latitude, longitude, height_m, out, detail) &
      bind(C, name="rm_sky_local_solar_eclipse") result(code)
      import
      real(c_double), value :: jd_tt, delta_t, latitude, longitude, height_m
      type(sky_local_eclipse), intent(out) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_local_solar_eclipse
  end interface
end module ricemath_sky_c
