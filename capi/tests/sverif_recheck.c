/* SVERIF F2 (D5.8-D5.10, D5.15, D5.16): C boundary contracts - null details, unchanged outputs,
 * callback state and errors, enum constants, error-kind helpers and version helper.
 * Values are the declarations of capi/include/ricemath_sky.h, not the fixtures. */
#include <math.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_sky.h"

static int failures = 0;
static void check_at(int ok, int line, const char *text) {
    failures += ok ? 0 : 1;
    if (!ok) { fprintf(stderr, "sverif_recheck.c:%d: %s\n", line, text); }
}
#define CHECK(c) check_at((c) ? 1 : 0, __LINE__, #c)
#define SENT_D 123.25
#define SENT_I 0x5a5a
#define BAD_INPUT (256 + 1)

typedef struct { int calls; int32_t code; rm_sky_body_state state; } probe;

static int32_t body_probe(void *ctx, double jd_tt, rm_sky_body_state *out) {
    probe *p = (probe *)ctx;
    p->calls += isfinite(jd_tt) ? 1 : 1000;
    if (p->code == 0) { *out = p->state; }
    return p->code;
}

static void test_constants_and_helpers(void) {
    CHECK(RM_SKY_OK == 0 && RM_SKY_INVALID_INPUT == 1 && RM_SKY_NO_VALUE == 2 && RM_SKY_NO_CONVERGENCE == 3);
    CHECK(RM_SKY_NULL_POINTER == 4 && RM_SKY_PANIC == 5 && RM_SKY_UNKNOWN_ERROR == 6);
    CHECK(RM_SKY_QUARTER_NEW == 0 && RM_SKY_QUARTER_FULL == 2 && RM_SKY_QUARTER_LAST_QUARTER == 3);
    CHECK(RM_SKY_TWILIGHT_CIVIL == 0 && RM_SKY_TWILIGHT_ASTRONOMICAL == 2);
    CHECK(RM_SKY_LUNAR_ECLIPSE_TOTAL == 2 && RM_SKY_SOLAR_ECLIPSE_ANNULAR == 1);
    CHECK(sizeof(((rm_sky_error_detail *)0)->field) == 32 && sizeof(((rm_sky_error_detail *)0)->reason) == 128);
    CHECK(rm_sky_error_kind(0) == 0 && rm_sky_error_kind(BAD_INPUT) == RM_SKY_INVALID_INPUT);
    CHECK(strcmp(rm_sky_error_kind_name(1), "invalid_input") == 0 && strcmp(rm_sky_error_kind_name(2), "no_value") == 0);
    CHECK(strcmp(rm_sky_error_kind_name(99), "unknown") == 0);
    CHECK(rm_sky_version() != NULL && rm_sky_version()[0] != '\0');
}

static void test_null_detail_and_output(void) {
    double out = SENT_D;
    rm_sky_error_detail detail;
    CHECK(rm_sky_delta_t(NAN, &out, NULL) == BAD_INPUT && out == SENT_D);
    CHECK(rm_sky_delta_t(2000.0, &out, NULL) == 0 && isfinite(out) && out != SENT_D);
    memset(&detail, 1, sizeof detail);
    CHECK(rm_sky_delta_t(2000.0, &out, &detail) == 0 && detail.code == 0 && detail.field[0] == 0 && detail.reason[0] == 0);
    CHECK(rm_sky_error_kind(rm_sky_delta_t(2000.0, NULL, &detail)) == RM_SKY_NULL_POINTER && detail.code != 0);
    CHECK(rm_sky_error_kind(rm_sky_delta_t(2000.0, NULL, NULL)) == RM_SKY_NULL_POINTER);
}

static void test_unchanged_outputs(void) {
    rm_sky_moon_quarter q = {SENT_I, SENT_D};
    rm_sky_day_events ev = {SENT_D, SENT_D, SENT_D, SENT_I, SENT_I, SENT_I};
    probe failing = {0, 77, {0, 0, 0}};
    probe nan_state = {0, 0, {NAN, 0.0, 0.0}};
    CHECK(rm_sky_next_moon_quarter(INFINITY, &q, NULL) == BAD_INPUT && q.quarter == SENT_I && q.jd_tt == SENT_D);
    CHECK(rm_sky_rise_transit_set(2451545.5, 64.0, 0.6, 0.1, body_probe, &failing, &ev, NULL) != 0 && failing.calls == 1);
    CHECK(rm_sky_error_kind(rm_sky_rise_transit_set(2451545.5, 64.0, 0.6, 0.1, body_probe, &nan_state, &ev, NULL)) == RM_SKY_NO_VALUE);
    CHECK(rm_sky_error_kind(rm_sky_rise_transit_set(2451545.5, 64.0, 0.6, 0.1, NULL, NULL, &ev, NULL)) == RM_SKY_NULL_POINTER);
    CHECK(ev.rise == SENT_D && ev.transit == SENT_D && ev.set == SENT_D);
    CHECK(ev.has_rise == SENT_I && ev.has_transit == SENT_I && ev.has_set == SENT_I);
}

static void test_callback_polar_and_twilight(void) {
    probe p = {0, 0, {0.5, 0.2, -0.0145}};
    rm_sky_day_events ev = {0};
    rm_sky_error_detail detail;
    CHECK(rm_sky_rise_transit_set(2451545.5, 64.0, 0.6, 0.1, body_probe, &p, &ev, &detail) == 0 && detail.code == 0);
    CHECK(p.calls > 0 && p.calls < 1000 && ev.has_transit == 1 && isfinite(ev.transit));
    CHECK(rm_sky_sun_rise_set(2451727.5, 64.0, 1.5707963267948966, 0.0, &ev, NULL) == 0);
    CHECK(ev.has_rise == 0 && ev.has_set == 0);
    CHECK(rm_sky_twilight(2451727.5, 64.0, 0.5, 0.0, 3, &ev, &detail) == BAD_INPUT);
    CHECK(detail.field[0] != 0 && detail.reason[0] != 0);
}

/* D5.1: each declaration has this type (compiler) and this name and argument text (header).
 * Units are in the names (_km, _m, _hpa, _c, jd_tt, jd_ut1) and in the header comment. */
static char header_text[65536];
static int declared = 0;
static void declare(int typed, const char *text) {
    declared++;
    check_at(typed && strstr(header_text, text) != NULL, __LINE__, text);
}
/* NOLINTNEXTLINE(bugprone-macro-parentheses): params is a parameter list, not an expression. */
#define DECL(ret, name, params) do { ret (*const p) params = name; declare(p != NULL, #name #params ";"); } while (0)

static void test_declarations_1(void) {
    DECL(int32_t, rm_sky_calendar_date, (double jd, rm_sky_calendar_date_values *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_delta_t, (double year, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_tt_from_ut1, (double jd_ut1, double delta_t, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_ut1_from_tt, (double jd_tt, double delta_t, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_mean_obliquity, (double jd_tt, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_nutation, (double jd_tt, rm_sky_nutation_values *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_ecliptic_to_equatorial, (double longitude, double latitude, double obliquity, rm_sky_equatorial *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_equatorial_to_horizontal, (double hour_angle, double declination, double latitude, rm_sky_horizontal *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_greenwich_mean_sidereal_time, (double jd_ut1, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_greenwich_apparent_sidereal_time, (double jd_ut1, double jd_tt, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_angular_separation, (double ra1, double dec1, double ra2, double dec2, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_sun_position, (double jd_tt, rm_sky_sun_position_values *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_moon_position, (double jd_tt, rm_sky_moon_position_values *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_geocentric_observer, (double latitude, double height_m, rm_sky_observer_position *out, rm_sky_error_detail *detail));
}

static void test_declarations_2(void) {
    DECL(int32_t, rm_sky_topocentric_equatorial, (double right_ascension, double declination, double distance_km, double latitude, double height_m, double local_sidereal_time, rm_sky_equatorial *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_refraction_from_apparent, (double altitude, double pressure_hpa, double temperature_c, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_phase_angle, (double elongation, double sun_distance_km, double moon_distance_km, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_illuminated_fraction, (double phase_angle, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_bright_limb_angle, (double sun_right_ascension, double sun_declination, double moon_right_ascension, double moon_declination, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_moon_illumination, (double jd_tt, rm_sky_moon_illumination_values *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_next_moon_quarter, (double jd_tt, rm_sky_moon_quarter *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_sun_rise_set, (double jd_ut1_start, double delta_t, double latitude, double longitude, rm_sky_day_events *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_moon_rise_set, (double jd_ut1_start, double delta_t, double latitude, double longitude, rm_sky_day_events *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_twilight, (double jd_ut1_start, double delta_t, double latitude, double longitude, int32_t kind, rm_sky_day_events *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_rise_transit_set, (double jd_ut1_start, double delta_t, double latitude, double longitude, rm_sky_body_fn body, void *ctx, rm_sky_day_events *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_julian_day, (int32_t year, uint32_t month, double day, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_day_of_year, (int32_t year, uint32_t month, uint32_t day, uint32_t *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_gregorian_easter, (int32_t year, uint32_t *month, uint32_t *day, rm_sky_error_detail *detail));
}

static void test_declarations_3(void) {
    DECL(int32_t, rm_sky_day_of_week, (double jd, uint32_t *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_jd_from_unix, (double seconds, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_moon_topocentric, (double jd_ut1, double delta_t, double latitude, double longitude, double height_m, rm_sky_equatorial *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_equation_of_time, (double jd_tt, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_sun_hour_angle, (double jd_ut1, double delta_t, double longitude, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_sun_horizontal, (double jd_ut1, double delta_t, double latitude, double longitude, rm_sky_horizontal *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_next_moon_apsis, (double jd_tt, rm_sky_moon_apsis *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_next_moon_node, (double jd_tt, rm_sky_moon_node *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_next_lunar_eclipse, (double jd_tt, rm_sky_lunar_eclipse *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_next_solar_eclipse, (double jd_tt, rm_sky_solar_eclipse *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_next_solar_longitude, (double jd_tt, double longitude, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_equinox_solstice, (int32_t year, uint32_t k, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_lunar_shadow_radii, (double jd_tt, double *umbra, double *penumbra, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_error_kind, (int32_t code));
}

static void test_declarations_4(void) {
    DECL(const char *, rm_sky_error_kind_name, (int32_t code));
    DECL(const char *, rm_sky_version, (void));
    DECL(int32_t, rm_sky_parallactic_angle, (double hour_angle, double declination, double latitude, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_unix_from_jd, (double jd, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_moon_horizontal, (double jd_ut1, double delta_t, double latitude, double longitude, double height_m, rm_sky_horizontal *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_refraction_from_true, (double altitude, double pressure_hpa, double temperature_c, double *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_equatorial_to_ecliptic, (double right_ascension, double declination, double obliquity, rm_sky_ecliptic *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_horizontal_to_equatorial, (double azimuth, double altitude, double latitude, rm_sky_hour_angle_declination *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_precess_equatorial, (double right_ascension, double declination, double jd_tt_from, double jd_tt_to, rm_sky_equatorial *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_equatorial_to_galactic, (double right_ascension, double declination, rm_sky_galactic *out, rm_sky_error_detail *detail));
    DECL(int32_t, rm_sky_galactic_to_equatorial, (double longitude, double latitude, rm_sky_equatorial *out, rm_sky_error_detail *detail));
}

static void test_declarations(void) {
    FILE *file = fopen("capi/include/ricemath_sky.h", "r");
    CHECK(file != NULL);
    if (file == NULL) { return; }
    CHECK(fread(header_text, 1, sizeof header_text - 1, file) > 0);
    CHECK(fclose(file) == 0);
    test_declarations_1();
    test_declarations_2();
    test_declarations_3();
    test_declarations_4();
    CHECK(declared == 53);
    CHECK(strstr(header_text, "Units: radians") != NULL);
    CHECK(strstr(header_text, "delta T seconds; Moon/observer km; Sun au; height_m metres;") != NULL);
    CHECK(rm_sky_error_kind(RM_SKY_NO_CONVERGENCE + 256) == RM_SKY_NO_CONVERGENCE);
    CHECK(strcmp(rm_sky_error_kind_name(RM_SKY_NO_CONVERGENCE), "no_convergence") == 0);
}

int main(void) {
    test_declarations();
    test_constants_and_helpers();
    test_null_detail_and_output();
    test_unchanged_outputs();
    test_callback_polar_and_twilight();
    if (failures == 0) { puts("sverif_recheck.c: all checks passed"); }
    return failures == 0 ? 0 : 1;
}
