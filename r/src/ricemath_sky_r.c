/* .Call glue for the R package: one entry point, one table of the C functions. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <string.h>
#include <math.h>
#include "ricemath_sky.h"
#include "ricemath_sky_batch.h"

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

static int32_t f_local_solar_eclipse(const double *a, double *o, int *n, rm_sky_error_detail *d) {
  rm_sky_local_eclipse v; int32_t c = rm_sky_local_solar_eclipse(a[0], a[1], a[2], a[3], a[4], &v, d);
  if (c == 0) {
    o[0] = v.has_eclipse; o[1] = v.has_second_contact; o[2] = v.has_third_contact; o[3] = v.kind;
    o[4] = v.maximum_jd_tt; o[5] = v.maximum_sun_altitude; o[6] = v.magnitude; o[7] = v.moon_sun_ratio;
    o[8] = v.first_contact_jd_tt; o[9] = v.first_contact_sun_altitude;
    o[10] = v.second_contact_jd_tt; o[11] = v.second_contact_sun_altitude;
    o[12] = v.third_contact_jd_tt; o[13] = v.third_contact_sun_altitude;
    o[14] = v.fourth_contact_jd_tt; o[15] = v.fourth_contact_sun_altitude; *n = 16;
  } return c;
}
static int32_t f_next_apsis_kepler(const double *a, double *o, int *n, rm_sky_error_detail *d) {
  rm_sky_apsis_event v; int32_t c = rm_sky_next_apsis_kepler(a[0], (int32_t)a[1], a[2], a[3], a[4], a[5], a[6], &v, d);
  if (c == 0) { o[0] = v.jd_tt; o[1] = v.distance; *n = 2; } return c;
}

static int32_t f_sun_times(const double *a, double *o, int *n, rm_sky_error_detail *d) {
  rm_sky_sun_times_values v;
  for (int i = 0; i < 3; ++i) {
    if (!isfinite(a[i]) || a[i] < INT32_MIN || a[i] > INT32_MAX || trunc(a[i]) != a[i])
      Rf_error("sun_times date arguments must be finite 32-bit integers");
  }
  int32_t c = rm_sky_sun_times((int32_t)a[0], (int32_t)a[1], (int32_t)a[2], a[3], a[4], a[5], &v, d);
  if (c == 0) {
    o[0] = v.sunrise;
    o[1] = v.noon;
    o[2] = v.sunset;
    o[3] = v.civil_dawn;
    o[4] = v.civil_dusk;
    o[5] = v.nautical_dawn;
    o[6] = v.nautical_dusk;
    o[7] = v.astronomical_dawn;
    o[8] = v.astronomical_dusk;
    o[9] = v.has_sunrise;
    o[10] = v.has_noon;
    o[11] = v.has_sunset;
    o[12] = v.has_civil_dawn;
    o[13] = v.has_civil_dusk;
    o[14] = v.has_nautical_dawn;
    o[15] = v.has_nautical_dusk;
    o[16] = v.has_astronomical_dawn;
    o[17] = v.has_astronomical_dusk;
    o[18] = v.day_length;
    o[19] = v.kind;
    o[20] = v.delta_t;
    *n = 21;
  } return c;
}

typedef struct { const char *name; adapter fn; int nargs; } entry;
#define E(N, K) { #N, f_##N, K }
static const entry TABLE[] = {
  E(sun_times, 6), E(calendar_date, 1), E(delta_t, 1), E(tt_from_ut1, 2), E(ut1_from_tt, 2), E(mean_obliquity, 1),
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
  E(equatorial_to_galactic, 2), E(galactic_to_equatorial, 2), E(local_solar_eclipse, 5),
  E(next_apsis_kepler, 7),
};

/* .Call(C_rm_call, name, args): list(status, values, field, reason). */
SEXP rm_call(SEXP name, SEXP args) {
  const char *nm; size_t i; int n = 0; double o[24]; rm_sky_error_detail d; int32_t c;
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


#include "ricemath_sky_uncertain.h"

/* Uncertain calls: the C `_propagate` exports. All take (value, std_dev, corr, out_value, out_std_dev,
   out_note, out_grad, detail); julian_day takes year and month first. */
typedef int32_t (*pfn)(const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_sky_error_detail *);
#define P(N) { #N, (pfn)rm_sky_##N##_propagate },
typedef struct { const char *name; pfn fn; } pentry;
static const pentry PTABLE[] = { P(angular_separation) P(bright_limb_angle) P(delta_t) P(ecliptic_to_equatorial) P(equation_of_time) P(equatorial_to_ecliptic) P(equatorial_to_galactic) P(equatorial_to_horizontal) P(galactic_to_equatorial) P(geocentric_observer) P(greenwich_apparent_sidereal_time) P(greenwich_mean_sidereal_time) P(horizontal_to_equatorial) P(illuminated_fraction) P(jd_from_unix) P(lunar_shadow_radii) P(mean_obliquity) P(moon_horizontal) P(moon_illumination) P(moon_position) P(moon_topocentric) P(next_lunar_eclipse) P(next_moon_apsis) P(next_moon_node) P(next_moon_quarter) P(next_solar_eclipse) P(next_solar_longitude) P(nutation) P(parallactic_angle) P(phase_angle) P(precess_equatorial) P(refraction_from_apparent) P(refraction_from_true) P(sun_horizontal) P(sun_hour_angle) P(sun_position) P(topocentric_equatorial) P(tt_from_ut1) P(unix_from_jd) P(ut1_from_tt) };
#undef P

static SEXP vec(SEXP list, int k, int n, const double *src) {
  SEXP v = Rf_allocVector(REALSXP, n); SET_VECTOR_ELT(list, k, v);
  if (n > 0) memcpy(REAL(v), src, (size_t)n * sizeof(double));
  return v;
}

/* .Call(C_rm_propagate, name, nominal, std_dev, corr_or_NULL, integers, count):
   list(status, value, std_dev, note, grad, field, reason, note_text). */
SEXP rm_propagate(SEXP name, SEXP nominal, SEXP sd, SEXP corr, SEXP ints, SEXP count) {
  const char *nm; size_t i; int size, cnt, k; rm_sky_error_detail d; int32_t c;
  double ov[16], os[16], og[256]; int32_t on[16]; SEXP out, nms, notes;
  static const char *KEYS[] = {"status", "value", "std_dev", "note", "grad", "field", "reason", "note_text"};
  if (TYPEOF(name) != STRSXP || LENGTH(name) != 1 || TYPEOF(nominal) != REALSXP || TYPEOF(sd) != REALSXP
      || TYPEOF(ints) != REALSXP) Rf_error("bad call");
  nm = CHAR(STRING_ELT(name, 0)); size = LENGTH(nominal); cnt = Rf_asInteger(count);
  if (cnt < 1 || cnt > 16 || size < 1 || size > 16 || LENGTH(sd) != size) Rf_error("bad sizes");
  if (corr != R_NilValue && (TYPEOF(corr) != REALSXP || LENGTH(corr) != size * size)) Rf_error("bad correlation");
  for (i = 0; i < sizeof PTABLE / sizeof PTABLE[0]; i++) if (strcmp(PTABLE[i].name, nm) == 0) break;
  if (i < sizeof PTABLE / sizeof PTABLE[0] && LENGTH(ints) != 0) Rf_error("%s takes no integers", nm);
  memset(&d, 0, sizeof d); memset(ov, 0, sizeof ov); memset(os, 0, sizeof os); memset(og, 0, sizeof og);
  memset(on, 0, sizeof on);
  {
    const double *cp = corr == R_NilValue ? NULL : REAL(corr);
    if (i < sizeof PTABLE / sizeof PTABLE[0]) {
      c = PTABLE[i].fn(REAL(nominal), REAL(sd), cp, ov, os, on, og, &d);
    } else if (strcmp(nm, "julian_day") == 0 && LENGTH(ints) == 2) {
      c = rm_sky_julian_day_propagate((int32_t)REAL(ints)[0], (uint32_t)REAL(ints)[1], REAL(nominal), REAL(sd), cp, ov, os, on, og, &d);
    } else Rf_error("unknown function %s", nm);
  }
  PROTECT(out = Rf_allocVector(VECSXP, 8)); PROTECT(nms = Rf_allocVector(STRSXP, 8));
  for (k = 0; k < 8; k++) SET_STRING_ELT(nms, k, Rf_mkChar(KEYS[k]));
  Rf_setAttrib(out, R_NamesSymbol, nms);
  SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(c));
  vec(out, 1, c == 0 ? cnt : 0, ov); vec(out, 2, c == 0 ? cnt : 0, os);
  { SEXP v = Rf_allocVector(INTSXP, c == 0 ? cnt : 0); SET_VECTOR_ELT(out, 3, v);
    if (c == 0) memcpy(INTEGER(v), on, (size_t)cnt * sizeof(int32_t)); }
  vec(out, 4, c == 0 ? cnt * size : 0, og);
  d.field[sizeof d.field - 1] = 0; d.reason[sizeof d.reason - 1] = 0;
  SET_VECTOR_ELT(out, 5, Rf_mkString(d.field)); SET_VECTOR_ELT(out, 6, Rf_mkString(d.reason));
  PROTECT(notes = Rf_allocVector(STRSXP, c == 0 ? cnt : 0));
  for (k = 0; c == 0 && k < cnt; k++) { const char *t = rm_sky_note_text(on[k]); SET_STRING_ELT(notes, k, Rf_mkChar(t ? t : "")); }
  SET_VECTOR_ELT(out, 7, notes);
  UNPROTECT(3);
  return out;
}

/* .Call(C_rm_constellation, name, args, ra_low, ra_high, dec_low, labels): list(status, label, field, reason).
   args is (ra, dec, jd_tt) for constellation_at and (ra, dec) for constellation_at_b1875. */
SEXP rm_constellation(SEXP name, SEXP args, SEXP lo, SEXP hi, SEXP dl, SEXP labels) {
  const char *nm; R_xlen_t n, k; rm_sky_constellation_boundary *rows = NULL; rm_sky_constellation m;
  rm_sky_error_detail d; int32_t c; SEXP out, nms, label;
  static const char *KEYS[] = {"status", "label", "field", "reason"};
  if (TYPEOF(name) != STRSXP || LENGTH(name) != 1 || TYPEOF(args) != REALSXP || TYPEOF(lo) != REALSXP
      || TYPEOF(hi) != REALSXP || TYPEOF(dl) != REALSXP || TYPEOF(labels) != STRSXP) Rf_error("bad call");
  n = XLENGTH(lo);
  if (XLENGTH(hi) != n || XLENGTH(dl) != n || XLENGTH(labels) != n) Rf_error("boundary columns differ in length");
  nm = CHAR(STRING_ELT(name, 0));
  if (n > 0) rows = (rm_sky_constellation_boundary *)R_alloc((size_t)n, sizeof *rows);
  for (k = 0; k < n; k++) {
    const char *t = CHAR(STRING_ELT(labels, k));
    if (strlen(t) != 3) Rf_error("a boundary label is three bytes");
    rows[k].ra_low = REAL(lo)[k]; rows[k].ra_high = REAL(hi)[k]; rows[k].dec_low = REAL(dl)[k];
    memcpy(rows[k].abbreviation, t, 3);
  }
  memset(&d, 0, sizeof d); memset(&m, 0, sizeof m);
  if (strcmp(nm, "constellation_at") == 0 && LENGTH(args) == 3) {
    c = rm_sky_constellation_at(REAL(args)[0], REAL(args)[1], REAL(args)[2], rows, (size_t)n, &m, &d);
  } else if (strcmp(nm, "constellation_at_b1875") == 0 && LENGTH(args) == 2) {
    c = rm_sky_constellation_at_b1875(REAL(args)[0], REAL(args)[1], rows, (size_t)n, &m, &d);
  } else Rf_error("unknown function %s", nm);
  PROTECT(out = Rf_allocVector(VECSXP, 4)); PROTECT(nms = Rf_allocVector(STRSXP, 4));
  for (k = 0; k < 4; k++) SET_STRING_ELT(nms, k, Rf_mkChar(KEYS[k]));
  Rf_setAttrib(out, R_NamesSymbol, nms);
  SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(c));
  if (c == 0 && m.has_match) {
    char b[4]; memcpy(b, m.abbreviation, 3); b[3] = 0; label = Rf_mkString(b);
  } else label = R_NilValue;
  SET_VECTOR_ELT(out, 1, label);
  d.field[sizeof d.field - 1] = 0; d.reason[sizeof d.reason - 1] = 0;
  SET_VECTOR_ELT(out, 2, Rf_mkString(d.field)); SET_VECTOR_ELT(out, 3, Rf_mkString(d.reason));
  UNPROTECT(2);
  return out;
}

/* Callbacks into R. R_tryEvalSilent catches an R error, so no R error crosses the C library: a failed
   call or a result of the wrong shape returns 1, and the library reports it as a callback error. */
typedef struct { SEXP fn; SEXP aux; } cbctx;

static int cb_call(SEXP fn, double jd, int want, double *res) {
  int err = 0, ok = 1, i; SEXP call, val;
  PROTECT(call = Rf_lang2(fn, Rf_ScalarReal(jd)));
  val = R_tryEvalSilent(call, R_GlobalEnv, &err);
  if (err || TYPEOF(val) != REALSXP || LENGTH(val) != want) ok = 0;
  else for (i = 0; i < want; i++) res[i] = REAL(val)[i];
  UNPROTECT(1);
  return ok ? 0 : 1;
}
static int32_t cb_body(void *ctx, double jd, rm_sky_body_state *out) {
  double v[3]; if (cb_call(((cbctx *)ctx)->fn, jd, 3, v)) return 1;
  out->right_ascension = v[0]; out->declination = v[1]; out->standard_altitude = v[2]; return 0;
}
static int32_t cb_distance(void *ctx, double jd, double *out) { return cb_call(((cbctx *)ctx)->fn, jd, 1, out); }
static int32_t cb_sun(void *ctx, double jd, rm_sky_sky_position *out) {
  double v[3]; if (cb_call(((cbctx *)ctx)->fn, jd, 3, v)) return 1;
  out->right_ascension = v[0]; out->declination = v[1]; out->distance = v[2]; return 0;
}
static int32_t cb_planet(void *ctx, double jd, rm_sky_sky_position *out) {
  double v[3]; if (cb_call(((cbctx *)ctx)->aux, jd, 3, v)) return 1;
  out->right_ascension = v[0]; out->declination = v[1]; out->distance = v[2]; return 0;
}

/* .Call(C_rm_search, name, args, fn, fn2): list(status, values, field, reason). */
SEXP rm_search(SEXP name, SEXP args, SEXP fn, SEXP fn2) {
  const char *nm; double o[8]; int n = 0, k; rm_sky_error_detail d; int32_t c; cbctx cx;
  SEXP out, nms, vals; const double *a;
  static const char *KEYS[] = {"status", "values", "field", "reason"};
  if (TYPEOF(name) != STRSXP || LENGTH(name) != 1 || TYPEOF(args) != REALSXP || !Rf_isFunction(fn)) Rf_error("bad call");
  nm = CHAR(STRING_ELT(name, 0)); a = REAL(args); cx.fn = fn; cx.aux = fn2;
  memset(&d, 0, sizeof d); memset(o, 0, sizeof o);
  if (strcmp(nm, "rise_transit_set") == 0 && LENGTH(args) == 4) {
    rm_sky_day_events v; memset(&v, 0, sizeof v);
    c = rm_sky_rise_transit_set(a[0], a[1], a[2], a[3], cb_body, &cx, &v, &d);
    if (c == 0) { o[0] = v.rise; o[1] = v.transit; o[2] = v.set; o[3] = v.has_rise; o[4] = v.has_transit; o[5] = v.has_set; n = 6; }
  } else if (strcmp(nm, "next_apsis_search") == 0 && LENGTH(args) == 3) {
    rm_sky_apsis_event v; memset(&v, 0, sizeof v);
    c = rm_sky_next_apsis_search(a[0], (int32_t)a[1], a[2], cb_distance, &cx, &v, &d);
    if (c == 0) { o[0] = v.jd_tt; o[1] = v.distance; n = 2; }
  } else if (strcmp(nm, "planet_transit_search") == 0 && LENGTH(args) == 4 && Rf_isFunction(fn2)) {
    rm_sky_transit v; memset(&v, 0, sizeof v);
    c = rm_sky_planet_transit_search(a[0], a[1], a[2], a[3], cb_sun, cb_planet, &cx, &v, &d);
    if (c == 0) {
      o[0] = v.has_transit; o[1] = v.has_interior; o[2] = v.exterior_ingress; o[3] = v.interior_ingress;
      o[4] = v.greatest; o[5] = v.interior_egress; o[6] = v.exterior_egress; o[7] = v.min_separation; n = 8;
    }
  } else Rf_error("unknown function %s or wrong argument count", nm);
  PROTECT(out = Rf_allocVector(VECSXP, 4)); PROTECT(nms = Rf_allocVector(STRSXP, 4));
  for (k = 0; k < 4; k++) SET_STRING_ELT(nms, k, Rf_mkChar(KEYS[k]));
  Rf_setAttrib(out, R_NamesSymbol, nms);
  SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(c));
  vals = Rf_allocVector(REALSXP, n); SET_VECTOR_ELT(out, 1, vals);
  if (n > 0) memcpy(REAL(vals), o, (size_t)n * sizeof(double));
  d.field[sizeof d.field - 1] = 0; d.reason[sizeof d.reason - 1] = 0;
  SET_VECTOR_ELT(out, 2, Rf_mkString(d.field)); SET_VECTOR_ELT(out, 3, Rf_mkString(d.reason));
  UNPROTECT(2);
  return out;
}

/* .Call(C_rm_batch, name, a, b_or_NULL): list(status, values, has_index, index, field, reason).
   One call of the C batch function; no loop over the scalar call. */
SEXP rm_batch(SEXP name, SEXP a, SEXP b) {
  const char *nm; R_xlen_t n; rm_sky_error_detail d; int32_t c; SEXP out, nms, vals;
  const double *pb = NULL; int two = b != R_NilValue;
  static const char *KEYS[] = {"status", "values", "has_index", "index", "field", "reason"};
  if (TYPEOF(name) != STRSXP || LENGTH(name) != 1 || TYPEOF(a) != REALSXP || (two && TYPEOF(b) != REALSXP))
    Rf_error("bad call");
  nm = CHAR(STRING_ELT(name, 0)); n = XLENGTH(a);
  if (two) { if (XLENGTH(b) != n) Rf_error("batch arrays differ in length"); pb = REAL(b); }
  PROTECT(vals = Rf_allocVector(REALSXP, n));
  memset(&d, 0, sizeof d);
  if (strcmp(nm, "mean_obliquity") == 0 && !two) c = rm_sky_mean_obliquity_batch(REAL(a), (size_t)n, REAL(vals), (size_t)n, &d);
  else if (strcmp(nm, "greenwich_mean_sidereal_time") == 0 && !two) c = rm_sky_greenwich_mean_sidereal_time_batch(REAL(a), (size_t)n, REAL(vals), (size_t)n, &d);
  else if (strcmp(nm, "illuminated_fraction") == 0 && !two) c = rm_sky_illuminated_fraction_batch(REAL(a), (size_t)n, REAL(vals), (size_t)n, &d);
  else if (strcmp(nm, "tt_from_ut1") == 0 && two) c = rm_sky_tt_from_ut1_batch(REAL(a), (size_t)n, pb, (size_t)n, REAL(vals), (size_t)n, &d);
  else if (strcmp(nm, "ut1_from_tt") == 0 && two) c = rm_sky_ut1_from_tt_batch(REAL(a), (size_t)n, pb, (size_t)n, REAL(vals), (size_t)n, &d);
  else Rf_error("unknown batch function %s", nm);
  PROTECT(out = Rf_allocVector(VECSXP, 6)); PROTECT(nms = Rf_allocVector(STRSXP, 6));
  for (int k = 0; k < 6; k++) SET_STRING_ELT(nms, k, Rf_mkChar(KEYS[k]));
  Rf_setAttrib(out, R_NamesSymbol, nms);
  SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(c));
  SET_VECTOR_ELT(out, 1, vals);
  SET_VECTOR_ELT(out, 2, Rf_ScalarLogical((d.set & RM_SKY_DETAIL_INDEX) != 0));
  SET_VECTOR_ELT(out, 3, Rf_ScalarReal((double)d.index));
  d.field[sizeof d.field - 1] = 0; d.reason[sizeof d.reason - 1] = 0;
  SET_VECTOR_ELT(out, 4, Rf_mkString(d.field)); SET_VECTOR_ELT(out, 5, Rf_mkString(d.reason));
  UNPROTECT(3);
  return out;
}

SEXP rm_version(void) { return Rf_mkString(rm_sky_version()); }
SEXP rm_kind_name(SEXP code) { return Rf_mkString(rm_sky_error_kind_name(Rf_asInteger(code))); }

static const R_CallMethodDef CALLS[] = {
  {"rm_call", (DL_FUNC)&rm_call, 2},
  {"rm_propagate", (DL_FUNC)&rm_propagate, 6},
  {"rm_constellation", (DL_FUNC)&rm_constellation, 6},
  {"rm_search", (DL_FUNC)&rm_search, 4},
  {"rm_batch", (DL_FUNC)&rm_batch, 3},
  {"rm_version", (DL_FUNC)&rm_version, 0},
  {"rm_kind_name", (DL_FUNC)&rm_kind_name, 1},
  {NULL, NULL, 0}
};

void R_init_ricemathsky(DllInfo *dll) {
  R_registerRoutines(dll, NULL, CALLS, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
