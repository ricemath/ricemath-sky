/* Optional uncertainty interface of ricemath-sky. Includes the unchanged plain header.
 * Arrays: inputs in plain parameter order (integer inputs come first, as in the plain call).
 * corr: NULL (independent inputs) or n * n row-major. out_grad: NULL or row-major,
 * out_grad[k * n + i] is d output k / d input i (also for an exact input).
 * Status 0: the outputs are written; out_note[k] is 0, or kind + 256 * (input position + 1)
 * (kind alone: a seam with no named input); kind 1 near_limit, kind 2 unavailable (value and
 * std_dev are NaN). A call with a note returns status 0.
 * Errors (outputs keep their bytes): kind 1 invalid_input (a bad std_dev names "std_dev" and
 * the input position), 4 null_pointer, 7 bad_correlation, 8 unavailable (a jump left no output).
 * rm_sky_note_text: static text, do not free.
 */
#ifndef RICEMATH_SKY_UNCERTAIN_H
#define RICEMATH_SKY_UNCERTAIN_H
#include "ricemath_sky.h"
#ifdef __cplusplus
extern "C" {
#endif
#define RM_SKY_BAD_CORRELATION 7
#define RM_SKY_UNAVAILABLE 8
#define RM_SKY_NOTE_NEAR_LIMIT 1
#define RM_SKY_NOTE_UNAVAILABLE 2
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
const char *rm_sky_note_text(int32_t note);
/* time: out 1 */
int32_t rm_sky_julian_day_propagate(int32_t year, uint32_t month, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_julian_day_propagate_f32(int32_t year, uint32_t month, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_delta_t_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_delta_t_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
/* sun: out 5 (true_longitude, apparent_longitude, distance, right_ascension, declination) */
int32_t rm_sky_sun_position_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_sun_position_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
/* phases: out 3 (elongation, phase_angle, illuminated_fraction) */
int32_t rm_sky_moon_illumination_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_moon_illumination_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
/* illumination: out 1 */
int32_t rm_sky_illuminated_fraction_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_illuminated_fraction_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
/* frames: out 1 */
int32_t rm_sky_angular_separation_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_angular_separation_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
/* more propagate calls */
int32_t rm_sky_mean_obliquity_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_mean_obliquity_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_nutation_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_nutation_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_ecliptic_to_equatorial_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_ecliptic_to_equatorial_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_equatorial_to_ecliptic_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_equatorial_to_ecliptic_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_equatorial_to_horizontal_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_equatorial_to_horizontal_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_horizontal_to_equatorial_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_horizontal_to_equatorial_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_parallactic_angle_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_parallactic_angle_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_greenwich_mean_sidereal_time_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_greenwich_mean_sidereal_time_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_greenwich_apparent_sidereal_time_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_greenwich_apparent_sidereal_time_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_precess_equatorial_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_precess_equatorial_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_equatorial_to_galactic_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_equatorial_to_galactic_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_galactic_to_equatorial_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_galactic_to_equatorial_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_phase_angle_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_phase_angle_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_bright_limb_angle_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_bright_limb_angle_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_moon_topocentric_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_moon_topocentric_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_moon_horizontal_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_moon_horizontal_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_geocentric_observer_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_geocentric_observer_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_topocentric_equatorial_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_topocentric_equatorial_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_refraction_from_apparent_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_refraction_from_apparent_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_refraction_from_true_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_refraction_from_true_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_equation_of_time_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_equation_of_time_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_sun_hour_angle_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_sun_hour_angle_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_sun_horizontal_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_sun_horizontal_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_tt_from_ut1_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_tt_from_ut1_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_ut1_from_tt_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_ut1_from_tt_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_jd_from_unix_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_jd_from_unix_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_unix_from_jd_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_unix_from_jd_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_moon_position_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_moon_position_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_lunar_shadow_radii_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_lunar_shadow_radii_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_next_moon_quarter_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_next_moon_quarter_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_next_moon_apsis_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_next_moon_apsis_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_next_moon_node_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_next_moon_node_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_next_lunar_eclipse_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_next_lunar_eclipse_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_next_solar_eclipse_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_next_solar_eclipse_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_next_solar_longitude_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_next_solar_longitude_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_next_apsis_kepler_propagate(int32_t apsis, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sky_error_detail *detail);
int32_t rm_sky_next_apsis_kepler_propagate_f32(int32_t apsis, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sky_error_detail *detail);
/* measured calls: begin generated block (python3 -I tools/gen_capi_measured.py) */
int32_t rm_sky_julian_day_u(int32_t year, uint32_t month, rm_measured day, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_julian_day_f32_u(int32_t year, uint32_t month, rm_measured_f32 day, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
int32_t rm_sky_delta_t_u(rm_measured year, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_delta_t_f32_u(rm_measured_f32 year, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
int32_t rm_sky_tt_from_ut1_u(rm_measured jd_ut1, rm_measured delta_t, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_tt_from_ut1_f32_u(rm_measured_f32 jd_ut1, rm_measured_f32 delta_t, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
int32_t rm_sky_ut1_from_tt_u(rm_measured jd_tt, rm_measured delta_t, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_ut1_from_tt_f32_u(rm_measured_f32 jd_tt, rm_measured_f32 delta_t, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
int32_t rm_sky_jd_from_unix_u(rm_measured seconds, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_jd_from_unix_f32_u(rm_measured_f32 seconds, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
int32_t rm_sky_unix_from_jd_u(rm_measured jd, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_unix_from_jd_f32_u(rm_measured_f32 jd, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
int32_t rm_sky_mean_obliquity_u(rm_measured jd_tt, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_mean_obliquity_f32_u(rm_measured_f32 jd_tt, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
typedef struct { rm_measured_out longitude; rm_measured_out obliquity; } rm_sky_nutation_measured;
typedef struct { rm_measured_out_f32 longitude; rm_measured_out_f32 obliquity; } rm_sky_nutation_measured_f32;
int32_t rm_sky_nutation_u(rm_measured jd_tt, rm_sky_nutation_measured *out, rm_sky_error_detail *detail);
int32_t rm_sky_nutation_f32_u(rm_measured_f32 jd_tt, rm_sky_nutation_measured_f32 *out, rm_sky_error_detail *detail);
typedef struct { rm_measured_out right_ascension; rm_measured_out declination; } rm_sky_ecliptic_to_equatorial_measured;
typedef struct { rm_measured_out_f32 right_ascension; rm_measured_out_f32 declination; } rm_sky_ecliptic_to_equatorial_measured_f32;
int32_t rm_sky_ecliptic_to_equatorial_u(rm_measured longitude, rm_measured latitude, rm_measured obliquity, rm_sky_ecliptic_to_equatorial_measured *out, rm_sky_error_detail *detail);
int32_t rm_sky_ecliptic_to_equatorial_f32_u(rm_measured_f32 longitude, rm_measured_f32 latitude, rm_measured_f32 obliquity, rm_sky_ecliptic_to_equatorial_measured_f32 *out, rm_sky_error_detail *detail);
typedef struct { rm_measured_out azimuth; rm_measured_out altitude; } rm_sky_equatorial_to_horizontal_measured;
typedef struct { rm_measured_out_f32 azimuth; rm_measured_out_f32 altitude; } rm_sky_equatorial_to_horizontal_measured_f32;
int32_t rm_sky_equatorial_to_horizontal_u(rm_measured hour_angle, rm_measured declination, rm_measured latitude, rm_sky_equatorial_to_horizontal_measured *out, rm_sky_error_detail *detail);
int32_t rm_sky_equatorial_to_horizontal_f32_u(rm_measured_f32 hour_angle, rm_measured_f32 declination, rm_measured_f32 latitude, rm_sky_equatorial_to_horizontal_measured_f32 *out, rm_sky_error_detail *detail);
typedef struct { rm_measured_out hour_angle; rm_measured_out declination; } rm_sky_horizontal_to_equatorial_measured;
typedef struct { rm_measured_out_f32 hour_angle; rm_measured_out_f32 declination; } rm_sky_horizontal_to_equatorial_measured_f32;
int32_t rm_sky_horizontal_to_equatorial_u(rm_measured azimuth, rm_measured altitude, rm_measured latitude, rm_sky_horizontal_to_equatorial_measured *out, rm_sky_error_detail *detail);
int32_t rm_sky_horizontal_to_equatorial_f32_u(rm_measured_f32 azimuth, rm_measured_f32 altitude, rm_measured_f32 latitude, rm_sky_horizontal_to_equatorial_measured_f32 *out, rm_sky_error_detail *detail);
int32_t rm_sky_parallactic_angle_u(rm_measured hour_angle, rm_measured declination, rm_measured latitude, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_parallactic_angle_f32_u(rm_measured_f32 hour_angle, rm_measured_f32 declination, rm_measured_f32 latitude, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
int32_t rm_sky_greenwich_mean_sidereal_time_u(rm_measured jd_ut1, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_greenwich_mean_sidereal_time_f32_u(rm_measured_f32 jd_ut1, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
int32_t rm_sky_greenwich_apparent_sidereal_time_u(rm_measured jd_ut1, rm_measured jd_tt, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_greenwich_apparent_sidereal_time_f32_u(rm_measured_f32 jd_ut1, rm_measured_f32 jd_tt, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
int32_t rm_sky_angular_separation_u(rm_measured ra1, rm_measured dec1, rm_measured ra2, rm_measured dec2, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_angular_separation_f32_u(rm_measured_f32 ra1, rm_measured_f32 dec1, rm_measured_f32 ra2, rm_measured_f32 dec2, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
typedef struct { rm_measured_out right_ascension; rm_measured_out declination; } rm_sky_precess_equatorial_measured;
typedef struct { rm_measured_out_f32 right_ascension; rm_measured_out_f32 declination; } rm_sky_precess_equatorial_measured_f32;
int32_t rm_sky_precess_equatorial_u(rm_measured right_ascension, rm_measured declination, rm_measured jd_tt_from, rm_measured jd_tt_to, rm_sky_precess_equatorial_measured *out, rm_sky_error_detail *detail);
int32_t rm_sky_precess_equatorial_f32_u(rm_measured_f32 right_ascension, rm_measured_f32 declination, rm_measured_f32 jd_tt_from, rm_measured_f32 jd_tt_to, rm_sky_precess_equatorial_measured_f32 *out, rm_sky_error_detail *detail);
typedef struct { rm_measured_out longitude; rm_measured_out latitude; } rm_sky_equatorial_to_ecliptic_measured;
typedef struct { rm_measured_out_f32 longitude; rm_measured_out_f32 latitude; } rm_sky_equatorial_to_ecliptic_measured_f32;
int32_t rm_sky_equatorial_to_ecliptic_u(rm_measured right_ascension, rm_measured declination, rm_measured obliquity, rm_sky_equatorial_to_ecliptic_measured *out, rm_sky_error_detail *detail);
int32_t rm_sky_equatorial_to_ecliptic_f32_u(rm_measured_f32 right_ascension, rm_measured_f32 declination, rm_measured_f32 obliquity, rm_sky_equatorial_to_ecliptic_measured_f32 *out, rm_sky_error_detail *detail);
typedef struct { rm_measured_out longitude; rm_measured_out latitude; } rm_sky_equatorial_to_galactic_measured;
typedef struct { rm_measured_out_f32 longitude; rm_measured_out_f32 latitude; } rm_sky_equatorial_to_galactic_measured_f32;
int32_t rm_sky_equatorial_to_galactic_u(rm_measured right_ascension, rm_measured declination, rm_sky_equatorial_to_galactic_measured *out, rm_sky_error_detail *detail);
int32_t rm_sky_equatorial_to_galactic_f32_u(rm_measured_f32 right_ascension, rm_measured_f32 declination, rm_sky_equatorial_to_galactic_measured_f32 *out, rm_sky_error_detail *detail);
typedef struct { rm_measured_out right_ascension; rm_measured_out declination; } rm_sky_galactic_to_equatorial_measured;
typedef struct { rm_measured_out_f32 right_ascension; rm_measured_out_f32 declination; } rm_sky_galactic_to_equatorial_measured_f32;
int32_t rm_sky_galactic_to_equatorial_u(rm_measured longitude, rm_measured latitude, rm_sky_galactic_to_equatorial_measured *out, rm_sky_error_detail *detail);
int32_t rm_sky_galactic_to_equatorial_f32_u(rm_measured_f32 longitude, rm_measured_f32 latitude, rm_sky_galactic_to_equatorial_measured_f32 *out, rm_sky_error_detail *detail);
typedef struct { rm_measured_out true_longitude; rm_measured_out apparent_longitude; rm_measured_out distance; rm_measured_out right_ascension; rm_measured_out declination; } rm_sky_sun_position_measured;
typedef struct { rm_measured_out_f32 true_longitude; rm_measured_out_f32 apparent_longitude; rm_measured_out_f32 distance; rm_measured_out_f32 right_ascension; rm_measured_out_f32 declination; } rm_sky_sun_position_measured_f32;
int32_t rm_sky_sun_position_u(rm_measured jd_tt, rm_sky_sun_position_measured *out, rm_sky_error_detail *detail);
int32_t rm_sky_sun_position_f32_u(rm_measured_f32 jd_tt, rm_sky_sun_position_measured_f32 *out, rm_sky_error_detail *detail);
int32_t rm_sky_equation_of_time_u(rm_measured jd_tt, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_equation_of_time_f32_u(rm_measured_f32 jd_tt, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
int32_t rm_sky_sun_hour_angle_u(rm_measured jd_ut1, rm_measured delta_t, rm_measured longitude, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_sun_hour_angle_f32_u(rm_measured_f32 jd_ut1, rm_measured_f32 delta_t, rm_measured_f32 longitude, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
typedef struct { rm_measured_out azimuth; rm_measured_out altitude; } rm_sky_sun_horizontal_measured;
typedef struct { rm_measured_out_f32 azimuth; rm_measured_out_f32 altitude; } rm_sky_sun_horizontal_measured_f32;
int32_t rm_sky_sun_horizontal_u(rm_measured jd_ut1, rm_measured delta_t, rm_measured latitude, rm_measured longitude, rm_sky_sun_horizontal_measured *out, rm_sky_error_detail *detail);
int32_t rm_sky_sun_horizontal_f32_u(rm_measured_f32 jd_ut1, rm_measured_f32 delta_t, rm_measured_f32 latitude, rm_measured_f32 longitude, rm_sky_sun_horizontal_measured_f32 *out, rm_sky_error_detail *detail);
typedef struct { rm_measured_out longitude; rm_measured_out latitude; rm_measured_out distance; rm_measured_out parallax; rm_measured_out apparent_longitude; rm_measured_out right_ascension; rm_measured_out declination; } rm_sky_moon_position_measured;
typedef struct { rm_measured_out_f32 longitude; rm_measured_out_f32 latitude; rm_measured_out_f32 distance; rm_measured_out_f32 parallax; rm_measured_out_f32 apparent_longitude; rm_measured_out_f32 right_ascension; rm_measured_out_f32 declination; } rm_sky_moon_position_measured_f32;
int32_t rm_sky_moon_position_u(rm_measured jd_tt, rm_sky_moon_position_measured *out, rm_sky_error_detail *detail);
int32_t rm_sky_moon_position_f32_u(rm_measured_f32 jd_tt, rm_sky_moon_position_measured_f32 *out, rm_sky_error_detail *detail);
typedef struct { rm_measured_out right_ascension; rm_measured_out declination; } rm_sky_moon_topocentric_measured;
typedef struct { rm_measured_out_f32 right_ascension; rm_measured_out_f32 declination; } rm_sky_moon_topocentric_measured_f32;
int32_t rm_sky_moon_topocentric_u(rm_measured jd_ut1, rm_measured delta_t, rm_measured latitude, rm_measured longitude, rm_measured height_m, rm_sky_moon_topocentric_measured *out, rm_sky_error_detail *detail);
int32_t rm_sky_moon_topocentric_f32_u(rm_measured_f32 jd_ut1, rm_measured_f32 delta_t, rm_measured_f32 latitude, rm_measured_f32 longitude, rm_measured_f32 height_m, rm_sky_moon_topocentric_measured_f32 *out, rm_sky_error_detail *detail);
typedef struct { rm_measured_out azimuth; rm_measured_out altitude; } rm_sky_moon_horizontal_measured;
typedef struct { rm_measured_out_f32 azimuth; rm_measured_out_f32 altitude; } rm_sky_moon_horizontal_measured_f32;
int32_t rm_sky_moon_horizontal_u(rm_measured jd_ut1, rm_measured delta_t, rm_measured latitude, rm_measured longitude, rm_measured height_m, rm_sky_moon_horizontal_measured *out, rm_sky_error_detail *detail);
int32_t rm_sky_moon_horizontal_f32_u(rm_measured_f32 jd_ut1, rm_measured_f32 delta_t, rm_measured_f32 latitude, rm_measured_f32 longitude, rm_measured_f32 height_m, rm_sky_moon_horizontal_measured_f32 *out, rm_sky_error_detail *detail);
typedef struct { rm_measured_out rho_sin; rm_measured_out rho_cos; } rm_sky_geocentric_observer_measured;
typedef struct { rm_measured_out_f32 rho_sin; rm_measured_out_f32 rho_cos; } rm_sky_geocentric_observer_measured_f32;
int32_t rm_sky_geocentric_observer_u(rm_measured latitude, rm_measured height_m, rm_sky_geocentric_observer_measured *out, rm_sky_error_detail *detail);
int32_t rm_sky_geocentric_observer_f32_u(rm_measured_f32 latitude, rm_measured_f32 height_m, rm_sky_geocentric_observer_measured_f32 *out, rm_sky_error_detail *detail);
typedef struct { rm_measured_out right_ascension; rm_measured_out declination; } rm_sky_topocentric_equatorial_measured;
typedef struct { rm_measured_out_f32 right_ascension; rm_measured_out_f32 declination; } rm_sky_topocentric_equatorial_measured_f32;
int32_t rm_sky_topocentric_equatorial_u(rm_measured right_ascension, rm_measured declination, rm_measured distance_km, rm_measured latitude, rm_measured height_m, rm_measured local_sidereal_time, rm_sky_topocentric_equatorial_measured *out, rm_sky_error_detail *detail);
int32_t rm_sky_topocentric_equatorial_f32_u(rm_measured_f32 right_ascension, rm_measured_f32 declination, rm_measured_f32 distance_km, rm_measured_f32 latitude, rm_measured_f32 height_m, rm_measured_f32 local_sidereal_time, rm_sky_topocentric_equatorial_measured_f32 *out, rm_sky_error_detail *detail);
int32_t rm_sky_refraction_from_apparent_u(rm_measured altitude, rm_measured pressure_hpa, rm_measured temperature_c, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_refraction_from_apparent_f32_u(rm_measured_f32 altitude, rm_measured_f32 pressure_hpa, rm_measured_f32 temperature_c, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
int32_t rm_sky_refraction_from_true_u(rm_measured altitude, rm_measured pressure_hpa, rm_measured temperature_c, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_refraction_from_true_f32_u(rm_measured_f32 altitude, rm_measured_f32 pressure_hpa, rm_measured_f32 temperature_c, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
int32_t rm_sky_phase_angle_u(rm_measured elongation, rm_measured sun_distance_km, rm_measured moon_distance_km, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_phase_angle_f32_u(rm_measured_f32 elongation, rm_measured_f32 sun_distance_km, rm_measured_f32 moon_distance_km, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
int32_t rm_sky_illuminated_fraction_u(rm_measured phase_angle, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_illuminated_fraction_f32_u(rm_measured_f32 phase_angle, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
int32_t rm_sky_bright_limb_angle_u(rm_measured sun_right_ascension, rm_measured sun_declination, rm_measured moon_right_ascension, rm_measured moon_declination, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_bright_limb_angle_f32_u(rm_measured_f32 sun_right_ascension, rm_measured_f32 sun_declination, rm_measured_f32 moon_right_ascension, rm_measured_f32 moon_declination, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
typedef struct { rm_measured_out elongation; rm_measured_out phase_angle; rm_measured_out illuminated_fraction; } rm_sky_moon_illumination_measured;
typedef struct { rm_measured_out_f32 elongation; rm_measured_out_f32 phase_angle; rm_measured_out_f32 illuminated_fraction; } rm_sky_moon_illumination_measured_f32;
int32_t rm_sky_moon_illumination_u(rm_measured jd_tt, rm_sky_moon_illumination_measured *out, rm_sky_error_detail *detail);
int32_t rm_sky_moon_illumination_f32_u(rm_measured_f32 jd_tt, rm_sky_moon_illumination_measured_f32 *out, rm_sky_error_detail *detail);
typedef struct { rm_measured_out umbra; rm_measured_out penumbra; } rm_sky_lunar_shadow_radii_measured;
typedef struct { rm_measured_out_f32 umbra; rm_measured_out_f32 penumbra; } rm_sky_lunar_shadow_radii_measured_f32;
int32_t rm_sky_lunar_shadow_radii_u(rm_measured jd_tt, rm_sky_lunar_shadow_radii_measured *out, rm_sky_error_detail *detail);
int32_t rm_sky_lunar_shadow_radii_f32_u(rm_measured_f32 jd_tt, rm_sky_lunar_shadow_radii_measured_f32 *out, rm_sky_error_detail *detail);
int32_t rm_sky_next_solar_longitude_u(rm_measured jd_tt, rm_measured longitude, rm_measured_out *out, rm_sky_error_detail *detail);
int32_t rm_sky_next_solar_longitude_f32_u(rm_measured_f32 jd_tt, rm_measured_f32 longitude, rm_measured_out_f32 *out, rm_sky_error_detail *detail);
/* measured calls: end generated block */
#ifdef __cplusplus
}
#endif
#endif
