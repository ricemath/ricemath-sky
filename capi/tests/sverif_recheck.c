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

static void fill_events(rm_sky_day_events *ev) {
    ev->rise = SENT_D; ev->transit = SENT_D; ev->set = SENT_D;
    ev->has_rise = SENT_I; ev->has_transit = SENT_I; ev->has_set = SENT_I;
}

static int events_untouched(const rm_sky_day_events *ev) {
    return ev->rise == SENT_D && ev->transit == SENT_D && ev->set == SENT_D
        && ev->has_rise == SENT_I && ev->has_transit == SENT_I && ev->has_set == SENT_I;
}

typedef struct { int calls; double last; int32_t code; rm_sky_body_state state; } probe;

static int32_t body_probe(void *ctx, double jd_tt, rm_sky_body_state *out) {
    probe *p = (probe *)ctx;
    p->calls++;
    p->last = jd_tt;
    if (p->code != 0) { return p->code; }
    *out = p->state;
    return 0;
}

static void test_constants(void) {
    CHECK(RM_SKY_OK == 0 && RM_SKY_INVALID_INPUT == 1 && RM_SKY_NO_VALUE == 2 && RM_SKY_NO_CONVERGENCE == 3);
    CHECK(RM_SKY_NULL_POINTER == 4 && RM_SKY_PANIC == 5 && RM_SKY_UNKNOWN_ERROR == 6);
    CHECK(RM_SKY_QUARTER_NEW == 0 && RM_SKY_QUARTER_FULL == 2 && RM_SKY_QUARTER_LAST_QUARTER == 3);
    CHECK(RM_SKY_TWILIGHT_CIVIL == 0 && RM_SKY_TWILIGHT_ASTRONOMICAL == 2);
    CHECK(RM_SKY_LUNAR_ECLIPSE_TOTAL == 2 && RM_SKY_SOLAR_ECLIPSE_ANNULAR == 1);
    CHECK(sizeof(((rm_sky_error_detail *)0)->field) == 32);
    CHECK(sizeof(((rm_sky_error_detail *)0)->reason) == 128);
}

static void test_helpers(void) {
    CHECK(rm_sky_error_kind(0) == 0);
    CHECK(rm_sky_error_kind(256 + 1) == RM_SKY_INVALID_INPUT);
    CHECK(rm_sky_error_kind(2) == RM_SKY_NO_VALUE);
    CHECK(strcmp(rm_sky_error_kind_name(1), "invalid_input") == 0);
    CHECK(strcmp(rm_sky_error_kind_name(2), "no_value") == 0);
    CHECK(strcmp(rm_sky_error_kind_name(99), "unknown") == 0);
    CHECK(rm_sky_version() != NULL && rm_sky_version()[0] != '\0');
    CHECK(strcmp(rm_sky_version(), rm_sky_version()) == 0);
}

static void test_null_detail(void) {
    double out = 7.5;
    double before = 7.5;
    rm_sky_error_detail detail;
    CHECK(rm_sky_delta_t(2000.0, &out, NULL) == 0 && isfinite(out) && out != before);
    out = before;
    CHECK(rm_sky_delta_t(NAN, &out, NULL) == 256 + 1 && out == before);
    memset(&detail, 1, sizeof detail);
    CHECK(rm_sky_delta_t(2000.0, &out, &detail) == 0);
    CHECK(detail.code == 0 && detail.field[0] == 0 && detail.reason[0] == 0);
}

static void test_null_output(void) {
    rm_sky_error_detail detail;
    int32_t code = rm_sky_delta_t(2000.0, NULL, &detail);
    CHECK(rm_sky_error_kind(code) == RM_SKY_NULL_POINTER && detail.code == code);
    CHECK(rm_sky_error_kind(rm_sky_delta_t(2000.0, NULL, NULL)) == RM_SKY_NULL_POINTER);
}

static void test_unchanged_quarter(void) {
    rm_sky_moon_quarter q;
    q.quarter = SENT_I;
    q.jd_tt = SENT_D;
    CHECK(rm_sky_next_moon_quarter(INFINITY, &q, NULL) == 256 + 1);
    CHECK(q.quarter == SENT_I && q.jd_tt == SENT_D);
}

static void test_callback_ok(void) {
    probe p = {0, 0.0, 0, {0.5, 0.2, -0.0145}};
    rm_sky_day_events ev;
    rm_sky_error_detail detail;
    memset(&ev, 0, sizeof ev);
    CHECK(rm_sky_rise_transit_set(2451545.5, 64.0, 0.6, 0.1, body_probe, &p, &ev, &detail) == 0);
    CHECK(p.calls > 0 && isfinite(p.last) && detail.code == 0);
    CHECK(ev.has_rise == 1 || ev.has_rise == 0);
    CHECK(ev.has_transit == 1 && isfinite(ev.transit));
}

static void test_callback_errors(void) {
    probe failing = {0, 0.0, 77, {0, 0, 0}};
    probe nan_state = {0, 0.0, 0, {NAN, 0.0, 0.0}};
    rm_sky_day_events ev;
    rm_sky_error_detail detail;
    int32_t code;
    fill_events(&ev);
    code = rm_sky_rise_transit_set(2451545.5, 64.0, 0.6, 0.1, body_probe, &failing, &ev, &detail);
    CHECK(code != 0 && failing.calls == 1);
    CHECK(events_untouched(&ev));
    code = rm_sky_rise_transit_set(2451545.5, 64.0, 0.6, 0.1, body_probe, &nan_state, &ev, NULL);
    CHECK(rm_sky_error_kind(code) == RM_SKY_NO_VALUE);
    CHECK(events_untouched(&ev));
    code = rm_sky_rise_transit_set(2451545.5, 64.0, 0.6, 0.1, NULL, NULL, &ev, NULL);
    CHECK(rm_sky_error_kind(code) == RM_SKY_NULL_POINTER);
}

static void test_polar_and_twilight(void) {
    rm_sky_day_events ev;
    rm_sky_error_detail detail;
    int32_t code;
    CHECK(rm_sky_sun_rise_set(2451727.5, 64.0, 1.5707963267948966, 0.0, &ev, NULL) == 0);
    CHECK(ev.has_rise == 0 && ev.has_set == 0);
    code = rm_sky_twilight(2451727.5, 64.0, 0.5, 0.0, 3, &ev, &detail);
    CHECK(rm_sky_error_kind(code) == RM_SKY_INVALID_INPUT && detail.field[0] != 0 && detail.reason[0] != 0);
}

int main(void) {
    test_constants();
    test_helpers();
    test_null_detail();
    test_null_output();
    test_unchanged_quarter();
    test_callback_ok();
    test_callback_errors();
    test_polar_and_twilight();
    if (failures == 0) { puts("sverif_recheck.c: all checks passed"); }
    return failures == 0 ? 0 : 1;
}
