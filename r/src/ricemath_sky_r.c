/* .Call glue for the R package: one entry point, one table of the C functions. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <string.h>
#include "ricemath_sky.h"

typedef int32_t (*adapter)(const double *a, double *o, int *n, rm_sky_error_detail *d);

/* Scalar result. */
#define S1(N, A) static int32_t f_##N(const double *a, double *o, int *n, rm_sky_error_detail *d) { *n = 1; return rm_sky_##N A; }
#define A0 (a[0], o, d)
#define A1 (a[0], a[1], o, d)
#define A2 (a[0], a[1], a[2], o, d)
#define A3 (a[0], a[1], a[2], a[3], o, d)
/* Struct of K doubles: the struct is a plain run of doubles. */
#define ST(N, T, K, A) static int32_t f_##N(const double *a, double *o, int *n, rm_sky_error_detail *d) { T v; int32_t c; memset(&v, 0, sizeof v); c = rm_sky_##N A; if (c == 0) { memcpy(o, &v, (K) * sizeof(double)); *n = (K); } return c; }
#define V0 (a[0], &v, d)
#define V1 (a[0], a[1], &v, d)
#define V2 (a[0], a[1], a[2], &v, d)
#define V3 (a[0], a[1], a[2], a[3], &v, d)
#define V4 (a[0], a[1], a[2], a[3], a[4], &v, d)
#define V5 (a[0], a[1], a[2], a[3], a[4], a[5], &v, d)

S1(delta_t, A0)
S1(tt_from_ut1, A1)
S1(ut1_from_tt, A1)
S1(mean_obliquity, A0)
S1(greenwich_mean_sidereal_time, A0)
S1(greenwich_apparent_sidereal_time, A1)
S1(angular_separation, A3)
S1(refraction_from_apparent, A2)
S1(refraction_from_true, A2)
S1(phase_angle, A2)
S1(illuminated_fraction, A0)
S1(bright_limb_angle, A3)
S1(equation_of_time, A0)
S1(sun_hour_angle, A2)
S1(next_solar_longitude, A1)
S1(parallactic_angle, A2)
S1(unix_from_jd, A0)
S1(jd_from_unix, A0)

ST(nutation, rm_sky_nutation_values, 2, V0)
ST(ecliptic_to_equatorial, rm_sky_equatorial, 2, V2)
ST(equatorial_to_horizontal, rm_sky_horizontal, 2, V2)
ST(sun_position, rm_sky_sun_position_values, 5, V0)
ST(moon_position, rm_sky_moon_position_values, 7, V0)
ST(geocentric_observer, rm_sky_observer_position, 2, V1)
ST(topocentric_equatorial, rm_sky_equatorial, 2, V5)
ST(moon_illumination, rm_sky_moon_illumination_values, 3, V0)
ST(equatorial_to_ecliptic, rm_sky_ecliptic, 2, V2)
ST(horizontal_to_equatorial, rm_sky_hour_angle_declination, 2, V2)
ST(precess_equatorial, rm_sky_equatorial, 2, V3)
ST(equatorial_to_galactic, rm_sky_galactic, 2, V1)
ST(galactic_to_equatorial, rm_sky_equatorial, 2, V1)
ST(sun_horizontal, rm_sky_horizontal, 2, V3)
ST(moon_topocentric, rm_sky_equatorial, 2, V4)
ST(moon_horizontal, rm_sky_horizontal, 2, V4)

/* Structs with whole-number members: converted one by one. */
static int32_t f_calendar_date(const double *a, double *o, int *n, rm_sky_error_detail *d) {
  rm_sky_calendar_date_values v; int32_t c = rm_sky_calendar_date(a[0], &v, d);
  if (c == 0) { o[0] = v.year; o[1] = v.month; o[2] = v.day; *n = 3; } return c;
}
static int32_t f_next_moon_quarter(const double *a, double *o, int *n, rm_sky_error_detail *d) {
  rm_sky_moon_quarter v; int32_t c = rm_sky_next_moon_quarter(a[0], &v, d);
  if (c == 0) { o[0] = v.quarter; o[1] = v.jd_tt; *n = 2; } return c;
}
static void day_out(const rm_sky_day_events *v, double *o, int *n) {
  o[0] = v->rise; o[1] = v->transit; o[2] = v->set;
  o[3] = v->has_rise; o[4] = v->has_transit; o[5] = v->has_set; *n = 6;
}
static int32_t f_sun_rise_set(const double *a, double *o, int *n, rm_sky_error_detail *d) {
  rm_sky_day_events v; int32_t c = rm_sky_sun_rise_set(a[0], a[1], a[2], a[3], &v, d);
  if (c == 0) day_out(&v, o, n); return c;
}
static int32_t f_moon_rise_set(const double *a, double *o, int *n, rm_sky_error_detail *d) {
  rm_sky_day_events v; int32_t c = rm_sky_moon_rise_set(a[0], a[1], a[2], a[3], &v, d);
  if (c == 0) day_out(&v, o, n); return c;
}
static int32_t f_twilight(const double *a, double *o, int *n, rm_sky_error_detail *d) {
  rm_sky_day_events v; int32_t c = rm_sky_twilight(a[0], a[1], a[2], a[3], (int32_t)a[4], &v, d);
  if (c == 0) day_out(&v, o, n); return c;
}
static int32_t f_julian_day(const double *a, double *o, int *n, rm_sky_error_detail *d) {
  *n = 1; return rm_sky_julian_day((int32_t)a[0], (uint32_t)a[1], a[2], o, d);
}
static int32_t f_day_of_year(const double *a, double *o, int *n, rm_sky_error_detail *d) {
  uint32_t v = 0; int32_t c = rm_sky_day_of_year((int32_t)a[0], (uint32_t)a[1], (uint32_t)a[2], &v, d);
  if (c == 0) { o[0] = v; *n = 1; } return c;
}
static int32_t f_day_of_week(const double *a, double *o, int *n, rm_sky_error_detail *d) {
  uint32_t v = 0; int32_t c = rm_sky_day_of_week(a[0], &v, d);
  if (c == 0) { o[0] = v; *n = 1; } return c;
}
static int32_t f_gregorian_easter(const double *a, double *o, int *n, rm_sky_error_detail *d) {
  uint32_t m = 0, day = 0; int32_t c = rm_sky_gregorian_easter((int32_t)a[0], &m, &day, d);
  if (c == 0) { o[0] = m; o[1] = day; *n = 2; } return c;
}
static int32_t f_equinox_solstice(const double *a, double *o, int *n, rm_sky_error_detail *d) {
  *n = 1; return rm_sky_equinox_solstice((int32_t)a[0], (uint32_t)a[1], o, d);
}
static int32_t f_next_moon_apsis(const double *a, double *o, int *n, rm_sky_error_detail *d) {
  rm_sky_moon_apsis v; int32_t c = rm_sky_next_moon_apsis(a[0], &v, d);
  if (c == 0) { o[0] = v.perigee; o[1] = v.jd_tt; o[2] = v.distance; *n = 3; } return c;
}
static int32_t f_next_moon_node(const double *a, double *o, int *n, rm_sky_error_detail *d) {
  rm_sky_moon_node v; int32_t c = rm_sky_next_moon_node(a[0], &v, d);
  if (c == 0) { o[0] = v.ascending; o[1] = v.jd_tt; *n = 2; } return c;
}
static int32_t f_next_lunar_eclipse(const double *a, double *o, int *n, rm_sky_error_detail *d) {
  rm_sky_lunar_eclipse v; int32_t c = rm_sky_next_lunar_eclipse(a[0], &v, d);
  if (c == 0) { o[0] = v.kind; o[1] = v.jd_tt; o[2] = v.separation; o[3] = v.umbral_magnitude;
    o[4] = v.penumbral_magnitude; *n = 5; } return c;
}
static int32_t f_next_solar_eclipse(const double *a, double *o, int *n, rm_sky_error_detail *d) {
  rm_sky_solar_eclipse v; int32_t c = rm_sky_next_solar_eclipse(a[0], &v, d);
  if (c == 0) { o[0] = v.kind; o[1] = v.jd_tt; o[2] = v.axis_distance; *n = 3; } return c;
}
static int32_t f_lunar_shadow_radii(const double *a, double *o, int *n, rm_sky_error_detail *d) {
  int32_t c = rm_sky_lunar_shadow_radii(a[0], &o[0], &o[1], d); if (c == 0) *n = 2; return c;
}

typedef struct { const char *name; adapter fn; int nargs; } entry;
#define E(N, K) { #N, f_##N, K }
static const entry TABLE[] = {
  E(calendar_date, 1), E(delta_t, 1), E(tt_from_ut1, 2), E(ut1_from_tt, 2), E(mean_obliquity, 1),
  E(nutation, 1), E(ecliptic_to_equatorial, 3), E(equatorial_to_horizontal, 3),
  E(greenwich_mean_sidereal_time, 1), E(greenwich_apparent_sidereal_time, 2),
  E(angular_separation, 4), E(sun_position, 1), E(moon_position, 1), E(geocentric_observer, 2),
  E(topocentric_equatorial, 6), E(refraction_from_apparent, 3), E(refraction_from_true, 3),
  E(phase_angle, 3), E(illuminated_fraction, 1), E(bright_limb_angle, 4),
  E(moon_illumination, 1), E(next_moon_quarter, 1), E(sun_rise_set, 4), E(moon_rise_set, 4),
  E(twilight, 5), E(julian_day, 3), E(day_of_year, 3), E(gregorian_easter, 1), E(day_of_week, 1),
  E(jd_from_unix, 1), E(moon_topocentric, 5), E(equation_of_time, 1), E(sun_hour_angle, 3),
  E(sun_horizontal, 4), E(next_moon_apsis, 1), E(next_moon_node, 1), E(next_lunar_eclipse, 1),
  E(next_solar_eclipse, 1), E(next_solar_longitude, 2), E(equinox_solstice, 2),
  E(lunar_shadow_radii, 1), E(parallactic_angle, 3), E(unix_from_jd, 1), E(moon_horizontal, 5),
  E(equatorial_to_ecliptic, 3), E(horizontal_to_equatorial, 3), E(precess_equatorial, 4),
  E(equatorial_to_galactic, 2), E(galactic_to_equatorial, 2),
};

/* .Call(C_rm_call, name, args): list(status, values, field, reason). */
SEXP rm_call(SEXP name, SEXP args) {
  const char *nm; size_t i; int n = 0; double o[8]; rm_sky_error_detail d; int32_t c;
  SEXP out, nms, vals;
  if (TYPEOF(name) != STRSXP || LENGTH(name) != 1 || TYPEOF(args) != REALSXP) Rf_error("bad call");
  nm = CHAR(STRING_ELT(name, 0));
  for (i = 0; i < sizeof TABLE / sizeof TABLE[0]; i++) {
    if (strcmp(TABLE[i].name, nm) == 0) break;
  }
  if (i == sizeof TABLE / sizeof TABLE[0]) Rf_error("unknown function %s", nm);
  if (LENGTH(args) != TABLE[i].nargs) Rf_error("%s needs %d numbers", nm, TABLE[i].nargs);
  memset(&d, 0, sizeof d); memset(o, 0, sizeof o);
  c = TABLE[i].fn(REAL(args), o, &n, &d);
  PROTECT(out = Rf_allocVector(VECSXP, 4)); PROTECT(nms = Rf_allocVector(STRSXP, 4));
  SET_STRING_ELT(nms, 0, Rf_mkChar("status")); SET_STRING_ELT(nms, 1, Rf_mkChar("values"));
  SET_STRING_ELT(nms, 2, Rf_mkChar("field")); SET_STRING_ELT(nms, 3, Rf_mkChar("reason"));
  Rf_setAttrib(out, R_NamesSymbol, nms);
  SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(c));
  vals = Rf_allocVector(REALSXP, c == 0 ? n : 0);
  SET_VECTOR_ELT(out, 1, vals);
  if (c == 0) memcpy(REAL(vals), o, (size_t)n * sizeof(double));
  d.field[sizeof d.field - 1] = 0; d.reason[sizeof d.reason - 1] = 0;
  SET_VECTOR_ELT(out, 2, Rf_mkString(d.field)); SET_VECTOR_ELT(out, 3, Rf_mkString(d.reason));
  UNPROTECT(2);
  return out;
}

SEXP rm_version(void) { return Rf_mkString(rm_sky_version()); }
SEXP rm_kind_name(SEXP code) { return Rf_mkString(rm_sky_error_kind_name(Rf_asInteger(code))); }

static const R_CallMethodDef CALLS[] = {
  {"rm_call", (DL_FUNC)&rm_call, 2},
  {"rm_version", (DL_FUNC)&rm_version, 0},
  {"rm_kind_name", (DL_FUNC)&rm_kind_name, 1},
  {NULL, NULL, 0}
};

void R_init_ricemathsky(DllInfo *dll) {
  R_registerRoutines(dll, NULL, CALLS, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
