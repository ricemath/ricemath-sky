/* X(c function, id, shape, output type, arguments, help); included with different X macros. */
#ifndef XLL_SHAPES
#define XLL_SHAPES
#define XLL_TYPES_C2 "QBBQ$"
#define XLL_TYPES_C3 "QBBBQ$"
#define XLL_TYPES_S1 "QB$"
#define XLL_TYPES_S2 "QBB$"
#define XLL_TYPES_S4 "QBBBB$"
#define XLL_TYPES_S5 "QBBBBB$"
#define XLL_TYPES_S6 "QBBBBBB$"
#define XLL_TYPES_J3 "QBBB$"
#define XLL_TYPES_T5 "QBBBBB$"
#define XLL_TYPES_A7 "QBBBBBBB$"
#define XLL_TYPES_S3 "QBBB$"
#define XLL_TYPES_I2 "QBB$"
#define XLL_TYPES_I3 "QBBB$"
#define XLL_TYPES_I1 "QB$"
#define XLL_TYPES_W1 "QB$"
typedef struct { uint32_t month; uint32_t day; } xll_month_day;
typedef struct { double umbra; double penumbra; } xll_shadow_radii;
#endif
#ifdef X
X(constellation_at, CONSTELLATION_AT, C3, rm_sky_constellation, "right_ascension,declination,jd_tt,boundaries", "Row: has_match, packed_label. Radians, finite; epoch TT JD. Matrix columns: ra_low, ra_high, dec_low, b0*65536+b1*256+b2; north to south. Example: see docs/excel.md CONSTELLATION_AT.")
X(constellation_at_b1875, CONSTELLATION_AT_B1875, C2, rm_sky_constellation, "right_ascension,declination,boundaries", "Row: has_match, packed_label. B1875 radians, finite. Matrix columns: ra_low, ra_high, dec_low, b0*65536+b1*256+b2; north to south. Example: see docs/excel.md CONSTELLATION_AT_B1875.")
X(mean_obliquity, MEAN_OBLIQUITY, S1, double, "jd_tt", "Mean obliquity of the ecliptic in radians. jd_tt: TT Julian day.")
X(nutation, NUTATION, S1, rm_sky_nutation_values, "jd_tt", "Nutation as one row: longitude, obliquity, both in radians. jd_tt: TT Julian day.")
X(ecliptic_to_equatorial, ECLIPTIC_TO_EQUATORIAL, S3, rm_sky_equatorial, "longitude,latitude,obliquity", "One row: right ascension, declination in radians. Inputs in radians.")
X(equatorial_to_ecliptic, EQUATORIAL_TO_ECLIPTIC, S3, rm_sky_ecliptic, "right_ascension,declination,obliquity", "One row: longitude, latitude in radians. Inputs in radians.")
X(equatorial_to_horizontal, EQUATORIAL_TO_HORIZONTAL, S3, rm_sky_horizontal, "hour_angle,declination,latitude", "One row: azimuth, altitude; radians.")
X(horizontal_to_equatorial, HORIZONTAL_TO_EQUATORIAL, S3, rm_sky_hour_angle_declination, "azimuth,altitude,latitude", "One row: hour angle, declination; radians.")
X(parallactic_angle, PARALLACTIC_ANGLE, S3, double, "hour_angle,declination,latitude", "Parallactic angle; radians.")
X(greenwich_mean_sidereal_time, GREENWICH_MEAN_SIDEREAL_TIME, S1, double, "jd_ut1", "Sidereal angle in radians; UT1 Julian day.")
X(greenwich_apparent_sidereal_time, GREENWICH_APPARENT_SIDEREAL_TIME, S2, double, "jd_ut1,jd_tt", "Sidereal angle in radians; UT1 and TT Julian days.")
X(angular_separation, ANGULAR_SEPARATION, S4, double, "ra1,dec1,ra2,dec2", "Angular separation; radians.")
X(precess_equatorial, PRECESS_EQUATORIAL, S4, rm_sky_equatorial, "right_ascension,declination,jd_tt_from,jd_tt_to", "One row: right ascension, declination (rad); epochs TT Julian days.")
X(equatorial_to_galactic, EQUATORIAL_TO_GALACTIC, S2, rm_sky_galactic, "right_ascension,declination", "One row: galactic longitude, latitude; radians.")
X(galactic_to_equatorial, GALACTIC_TO_EQUATORIAL, S2, rm_sky_equatorial, "longitude,latitude", "One row: right ascension, declination; radians.")
X(phase_angle, PHASE_ANGLE, S3, double, "elongation,sun_distance_km,moon_distance_km", "Phase angle (rad); elongation rad, distances km.")
X(illuminated_fraction, ILLUMINATED_FRACTION, S1, double, "phase_angle", "Illuminated fraction; phase angle radians.")
X(bright_limb_angle, BRIGHT_LIMB_ANGLE, S4, double, "sun_right_ascension,sun_declination,moon_right_ascension,moon_declination", "Bright limb angle; radians.")
X(geocentric_observer, GEOCENTRIC_OBSERVER, S2, rm_sky_observer_position, "latitude,height_m", "One row: rho_sin, rho_cos (equatorial radii); latitude rad, height metres.")
X(topocentric_equatorial, TOPOCENTRIC_EQUATORIAL, S6, rm_sky_equatorial, "right_ascension,declination,distance_km,latitude,height_m,local_sidereal_time", "One row: right ascension, declination (rad); angles rad, distance km, height metres.")
X(refraction_from_apparent, REFRACTION_FROM_APPARENT, S3, double, "altitude,pressure_hpa,temperature_c", "Refraction rad; altitude rad, pressure hPa, temperature degrees C.")
X(refraction_from_true, REFRACTION_FROM_TRUE, S3, double, "altitude,pressure_hpa,temperature_c", "Refraction rad; altitude rad, pressure hPa, temperature degrees C.")
X(julian_day, JULIAN_DAY, J3, double, "year,month,day", "Gregorian date to Julian day; integer year and month, fractional day.")
X(calendar_date, CALENDAR_DATE, S1, rm_sky_calendar_date_values, "jd", "One row: Gregorian year, month, fractional day; Julian day input.")
X(delta_t, DELTA_T, S1, double, "year", "Delta T seconds; decimal year.")
X(tt_from_ut1, TT_FROM_UT1, S2, double, "jd_ut1,delta_t", "TT Julian day; UT1 Julian day, delta T seconds.")
X(ut1_from_tt, UT1_FROM_TT, S2, double, "jd_tt,delta_t", "UT1 Julian day; TT Julian day, delta T seconds.")
X(moon_position, MOON_POSITION, S1, rm_sky_moon_position_values, "jd_tt", "One row: longitude, latitude, distance, parallax, apparent longitude, RA, declination; rad, km; TT Julian day.")
X(moon_rise_set, MOON_RISE_SET, S4, rm_sky_day_events, "jd_ut1_start,delta_t,latitude,longitude", "One row: rise, transit, set (UT1 JD), presence flags; UT1 JD, delta T seconds, angles rad.")
X(sun_position, SUN_POSITION, S1, rm_sky_sun_position_values, "jd_tt", "One row: true longitude, apparent longitude, distance, RA, declination; rad, au; TT Julian day.")
X(moon_illumination, MOON_ILLUMINATION, S1, rm_sky_moon_illumination_values, "jd_tt", "One row: elongation rad, phase angle rad, fraction; TT Julian day.")
X(next_moon_quarter, NEXT_MOON_QUARTER, S1, rm_sky_moon_quarter, "jd_tt", "One row: quarter code (0 new, 1 first, 2 full, 3 last), TT Julian day; input TT JD.")
X(next_apsis_kepler, NEXT_APSIS_KEPLER, A7, rm_sky_apsis_event, "jd_tt,apsis,epoch_jd_tt,mean_anomaly,mean_motion,semi_major_axis,eccentricity", "One row: TT Julian day, distance (au) of the next apsis on a Kepler orbit; apsis 0 perihelion, 1 aphelion.")
X(sun_rise_set, SUN_RISE_SET, S4, rm_sky_day_events, "jd_ut1_start,delta_t,latitude,longitude", "One row: rise, transit, set (UT1 JD), presence flags; UT1 JD, delta T seconds, angles rad.")
X(twilight, TWILIGHT, T5, rm_sky_day_events, "jd_ut1_start,delta_t,latitude,longitude,kind", "One row: rise, transit, set (UT1 JD), flags; delta T seconds, angles rad; kind 0 civil, 1 nautical, 2 astronomical.")
X(local_solar_eclipse, LOCAL_SOLAR_ECLIPSE, S5, rm_sky_local_eclipse, "jd_tt,delta_t,latitude,longitude,height_m", "One row of 16: has_eclipse, has_second, has_third, kind (0 partial, 1 annular, 2 total), max JD TT, max Sun altitude, magnitude, Moon/Sun ratio, then JD TT and Sun altitude of contacts 1 to 4; absent is NaN; angles rad, delta T s, height m.")
#endif
