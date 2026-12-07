/* SVERIF F2 (D5.8-D5.10, D5.15, D5.16): C boundary contracts - null details, unchanged outputs,
 * callback state and errors, enum constants, error-kind helpers and version helper.
 * Values are the declarations of capi/include/ricemath_sky.h, not the fixtures. */
#include <math.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_sky.h"

static int failures = 0;
#define CHECK(c) do { if (!(c)) { fprintf(stderr, "sverif_recheck.c:%d: %s\n", __LINE__, #c); failures++; } } while (0)

typedef struct { int calls; double last; int32_t code; rm_sky_body_state state; } probe;

static int32_t body_probe(void *ctx, double jd_tt, rm_sky_body_state *out) {
    probe *p = (probe *)ctx;
    p->calls++;
    p->last = jd_tt;
    if (p->code != 0) { return p->code; }
    *out = p->state;
    return 0;
}

int main(void) {
    /* Constants and enums as declared. */
    CHECK(RM_SKY_OK == 0 && RM_SKY_INVALID_INPUT == 1 && RM_SKY_NO_VALUE == 2 && RM_SKY_NO_CONVERGENCE == 3);
    CHECK(RM_SKY_NULL_POINTER == 4 && RM_SKY_PANIC == 5 && RM_SKY_UNKNOWN_ERROR == 6);
    CHECK(RM_SKY_QUARTER_NEW == 0 && RM_SKY_QUARTER_FULL == 2 && RM_SKY_QUARTER_LAST_QUARTER == 3);
    CHECK(RM_SKY_TWILIGHT_CIVIL == 0 && RM_SKY_TWILIGHT_ASTRONOMICAL == 2);
    CHECK(RM_SKY_LUNAR_ECLIPSE_TOTAL == 2 && RM_SKY_SOLAR_ECLIPSE_ANNULAR == 1);
    CHECK(sizeof(((rm_sky_error_detail *)0)->field) == 32 && sizeof(((rm_sky_error_detail *)0)->reason) == 128);

    /* Helpers: kind decode, names, version. */
    CHECK(rm_sky_error_kind(0) == 0);
    CHECK(rm_sky_error_kind(256 + 1) == RM_SKY_INVALID_INPUT);
    CHECK(rm_sky_error_kind(2) == RM_SKY_NO_VALUE);
    CHECK(strcmp(rm_sky_error_kind_name(1), "invalid_input") == 0);
    CHECK(strcmp(rm_sky_error_kind_name(2), "no_value") == 0);
    CHECK(strcmp(rm_sky_error_kind_name(99), "unknown") == 0);
    CHECK(rm_sky_version() != NULL && rm_sky_version()[0] != '\0');
    CHECK(strcmp(rm_sky_version(), rm_sky_version()) == 0);

    /* Null detail: success and failure both work, and failure leaves the output unchanged. */
    {
        double out = 7.5, before = 7.5;
        CHECK(rm_sky_delta_t(2000.0, &out, NULL) == 0 && isfinite(out) && out != before);
        out = before;
        CHECK(rm_sky_delta_t(NAN, &out, NULL) == 256 + 1 && out == before);
        rm_sky_error_detail detail;
        memset(&detail, 1, sizeof detail);
        CHECK(rm_sky_delta_t(2000.0, &out, &detail) == 0);
        CHECK(detail.code == 0 && detail.field[0] == 0 && detail.reason[0] == 0);
    }
    /* Null output pointer is a null-pointer error, not a crash. */
    {
        rm_sky_error_detail detail;
        int32_t code = rm_sky_delta_t(2000.0, NULL, &detail);
        CHECK(rm_sky_error_kind(code) == RM_SKY_NULL_POINTER && detail.code == code);
        CHECK(rm_sky_error_kind(rm_sky_delta_t(2000.0, NULL, NULL)) == RM_SKY_NULL_POINTER);
    }
    /* Unchanged structured output on every error kind. */
    {
        rm_sky_moon_quarter q;
        memset(&q, 0x5a, sizeof q);
        rm_sky_moon_quarter saved = q;
        CHECK(rm_sky_next_moon_quarter(INFINITY, &q, NULL) == 256 + 1);
        CHECK(memcmp(&q, &saved, sizeof q) == 0);
    }
    /* Callback: context pointer and time are passed, state is used, errors propagate, absent flags are 0. */
    {
        probe p = {0, 0.0, 0, {0.5, 0.2, -0.0145}};
        rm_sky_day_events ev;
        rm_sky_error_detail detail;
        memset(&ev, 0, sizeof ev);
        CHECK(rm_sky_rise_transit_set(2451545.5, 64.0, 0.6, 0.1, body_probe, &p, &ev, &detail) == 0);
        CHECK(p.calls > 0 && isfinite(p.last) && detail.code == 0);
        CHECK(ev.has_rise == 1 || ev.has_rise == 0);
        CHECK(ev.has_transit == 1 && isfinite(ev.transit));

        probe failing = {0, 0.0, 77, {0, 0, 0}};
        memset(&ev, 0x5a, sizeof ev);
        rm_sky_day_events saved = ev;
        int32_t code = rm_sky_rise_transit_set(2451545.5, 64.0, 0.6, 0.1, body_probe, &failing, &ev, &detail);
        CHECK(code != 0 && failing.calls == 1);
        CHECK(memcmp(&ev, &saved, sizeof ev) == 0);

        probe nan_state = {0, 0.0, 0, {NAN, 0.0, 0.0}};
        code = rm_sky_rise_transit_set(2451545.5, 64.0, 0.6, 0.1, body_probe, &nan_state, &ev, NULL);
        CHECK(rm_sky_error_kind(code) == RM_SKY_NO_VALUE);
        CHECK(memcmp(&ev, &saved, sizeof ev) == 0);

        CHECK(rm_sky_error_kind(rm_sky_rise_transit_set(2451545.5, 64.0, 0.6, 0.1, NULL, NULL, &ev, NULL)) == RM_SKY_NULL_POINTER);
    }
    /* Polar day: no events, presence flags 0, no error. */
    {
        rm_sky_day_events ev;
        CHECK(rm_sky_sun_rise_set(2451727.5, 64.0, 1.5707963267948966, 0.0, &ev, NULL) == 0);
        CHECK(ev.has_rise == 0 && ev.has_set == 0);
    }
    /* Twilight kind outside the enum is rejected with the field name. */
    {
        rm_sky_day_events ev;
        rm_sky_error_detail detail;
        int32_t code = rm_sky_twilight(2451727.5, 64.0, 0.5, 0.0, 3, &ev, &detail);
        CHECK(rm_sky_error_kind(code) == RM_SKY_INVALID_INPUT && detail.field[0] != 0 && detail.reason[0] != 0);
    }
    if (failures == 0) { puts("sverif_recheck.c: all checks passed"); }
    return failures == 0 ? 0 : 1;
}
