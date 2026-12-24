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
#ifdef __cplusplus
}
#endif
#endif
