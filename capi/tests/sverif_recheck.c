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

int main(void) {
    test_constants_and_helpers();
    test_null_detail_and_output();
    test_unchanged_outputs();
    test_callback_polar_and_twilight();
    if (failures == 0) { puts("sverif_recheck.c: all checks passed"); }
    return failures == 0 ? 0 : 1;
}
