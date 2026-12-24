/* C test of the optional uncertainty header: layout, shared types, propagation, errors. */
#include <math.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#ifdef ORDER_OTHER_FIRST
#include "uncertain_other.h"
#include "ricemath_sky_uncertain.h"
#else
#include "ricemath_sky_uncertain.h"
#include "uncertain_other.h"
#endif

static int failures;
#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); failures++; } } while (0)

static void layout(void)
{
    rm_measured a = {1.0, 0.5};
    rm_measured b = a;
    CHECK(sizeof(rm_measured) == 16 && offsetof(rm_measured, std_dev) == 8);
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4);
    CHECK(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8);
    CHECK(b.std_dev == 0.5);
}

static void propagation(void)
{
    double v[1] = {2451545.0}, s[1] = {1e-4}, ov[5], os[5], og[5], og2[5];
    int32_t on[5];
    rm_sky_error_detail d;
    int32_t code = rm_sky_sun_position_propagate(v, s, NULL, ov, os, on, og, &d);
    double c[1] = {1.0}, ov2[5], os2[5], z[1] = {0.0};
    int32_t on2[5];
    double x[4] = {1.0, 0.2, 2.0, -0.3}, u[4] = {1e-3, 2e-3, 3e-3, 4e-3}, o, so, g[4];
    double cm[16] = {1, 0.5, 0, 0, 0.5, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1};
    int32_t n;
    double var = 0.0;
    int i, j;
    float fv[1] = {2451545.0f}, fs[1] = {1e-4f}, fo[5], fso[5], fg[5];

    CHECK(code == 0);
    CHECK(fabs(os[0] - fabs(og[0]) * 1e-4) <= 1e-15);
    /* a 1x1 identity correlation and no gradient storage: same results */
    CHECK(rm_sky_sun_position_propagate(v, s, c, ov2, os2, on2, NULL, NULL) == 0);
    CHECK(memcmp(ov, ov2, sizeof ov) == 0 && memcmp(os, os2, sizeof os) == 0);
    /* all exact: zero uncertainty, full gradient kept */
    CHECK(rm_sky_sun_position_propagate(v, z, NULL, ov2, os2, on2, og2, NULL) == 0);
    CHECK(os2[0] == 0.0 && og2[0] == og[0]);
    /* a 4-input function with a correlation matrix: variance g^T C g */
    CHECK(rm_sky_angular_separation_propagate(x, u, cm, &o, &so, &n, g, NULL) == 0);
    for (i = 0; i < 4; i++)
        for (j = 0; j < 4; j++)
            var += g[i] * cm[i * 4 + j] * g[j] * u[i] * u[j];
    CHECK(fabs(so - sqrt(var)) <= 1e-12 * so);
    /* single precision */
    CHECK(rm_sky_sun_position_propagate_f32(fv, fs, NULL, fo, fso, on2, fg, NULL) == 0);
    for (i = 0; i < 5; i++) CHECK(fo[i] == (float)ov[i]);
}

static void errors(void)
{
    double v[1] = {2451545.0}, s[1] = {-1.0}, ov[5], os[5], og[5], bad[1] = {2.0};
    int32_t on[5];
    rm_sky_error_detail d;
    int k;
    int32_t code;
    for (k = 0; k < 5; k++) { ov[k] = 7.0; os[k] = 8.0; og[k] = 9.0; on[k] = 10; }
    code = rm_sky_sun_position_propagate(v, s, NULL, ov, os, on, og, &d);
    CHECK(code == 1 + 256);
    CHECK(strcmp(d.field, "std_dev") == 0);
    CHECK(ov[0] == 7.0 && os[4] == 8.0 && og[0] == 9.0 && on[2] == 10);
    s[0] = NAN;
    CHECK(rm_sky_sun_position_propagate(v, s, NULL, ov, os, on, og, NULL) == 257);
    s[0] = INFINITY;
    CHECK(rm_sky_sun_position_propagate(v, s, NULL, ov, os, on, og, NULL) == 257);
    s[0] = 1e-4;
    CHECK(rm_sky_error_kind(rm_sky_sun_position_propagate(NULL, s, NULL, ov, os, on, og, NULL)) == RM_SKY_NULL_POINTER);
    v[0] = NAN;
    CHECK(rm_sky_error_kind(rm_sky_sun_position_propagate(v, s, NULL, ov, os, on, og, &d)) == RM_SKY_INVALID_INPUT);
    CHECK(ov[0] == 7.0);
    v[0] = 2451545.0;
    CHECK(rm_sky_error_kind(rm_sky_sun_position_propagate(v, s, bad, ov, os, on, og, &d)) == RM_SKY_BAD_CORRELATION);
    CHECK(ov[0] == 7.0);
    CHECK(strcmp(rm_sky_note_text(0), "nothing to report") == 0);
    CHECK(strncmp(rm_sky_note_text(1 + 256), "near_limit", 10) == 0);
    CHECK(strncmp(rm_sky_note_text(2), "unavailable", 11) == 0);
}

int main(void)
{
    layout();
    propagation();
    errors();
    if (failures == 0) printf("ok\n");
    return failures == 0 ? 0 : 1;
}
