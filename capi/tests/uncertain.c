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

static void check(int ok, int line)
{
    if (!ok) {
        (void)printf("FAIL line %d\n", line);
        failures++;
    }
}
#define CHECK(c) check((c) ? 1 : 0, __LINE__)

static int same(const double *a, const double *b, int n)
{
    int i;
    int equal = 1;
    for (i = 0; i < n; i++) {
        equal = equal && a[i] == b[i];
    }
    return equal;
}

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

static void identity_and_exact(void)
{
    const double v[1] = {2451545.0};
    const double s[1] = {1e-4};
    const double z[1] = {0.0};
    const double c[1] = {1.0};
    double ov[5];
    double os[5];
    double og[5];
    double ov2[5];
    double os2[5];
    double og2[5];
    int32_t on[5];
    int32_t on2[5];
    CHECK(rm_sky_sun_position_propagate(v, s, NULL, ov, os, on, og, NULL) == 0);
    CHECK(fabs(os[0] - fabs(og[0]) * 1e-4) <= 1e-15);
    /* a 1x1 identity correlation and no gradient storage: same results */
    CHECK(rm_sky_sun_position_propagate(v, s, c, ov2, os2, on2, NULL, NULL) == 0);
    CHECK(same(ov, ov2, 5) && same(os, os2, 5));
    /* all exact: zero uncertainty, full gradient kept */
    CHECK(rm_sky_sun_position_propagate(v, z, NULL, ov2, os2, on2, og2, NULL) == 0);
    CHECK(os2[0] == 0.0 && og2[0] == og[0]);
}

static void correlated(void)
{
    const double x[4] = {1.0, 0.2, 2.0, -0.3};
    const double u[4] = {1e-3, 2e-3, 3e-3, 4e-3};
    const double cm[16] = {1, 0.5, 0, 0, 0.5, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1};
    double g[4];
    double o;
    double so;
    double var = 0.0;
    int32_t n;
    int i;
    int j;
    /* variance g^T C g with the standard deviations on both sides */
    CHECK(rm_sky_angular_separation_propagate(x, u, cm, &o, &so, &n, g, NULL) == 0);
    for (i = 0; i < 4; i++) {
        for (j = 0; j < 4; j++) {
            var += g[i] * cm[i * 4 + j] * g[j] * u[i] * u[j];
        }
    }
    CHECK(fabs(so - sqrt(var)) <= 1e-12 * so);
}

static void single_precision(void)
{
    const double v[1] = {2451545.0};
    const double s[1] = {1e-4};
    const float fv[1] = {2451545.0F};
    const float fs[1] = {1e-4F};
    float fo[5];
    float fso[5];
    float fg[5];
    double ov[5];
    double os[5];
    double og[5];
    int32_t on[5];
    int i;
    CHECK(rm_sky_sun_position_propagate(v, s, NULL, ov, os, on, og, NULL) == 0);
    CHECK(rm_sky_sun_position_propagate_f32(fv, fs, NULL, fo, fso, on, fg, NULL) == 0);
    for (i = 0; i < 5; i++) {
        CHECK(fo[i] == (float)ov[i]);
    }
}

static void bad_std_dev(void)
{
    const double v[1] = {2451545.0};
    double s[1] = {-1.0};
    double ov[5] = {7.0, 7.0, 7.0, 7.0, 7.0};
    double os[5] = {8.0, 8.0, 8.0, 8.0, 8.0};
    double og[5] = {9.0, 9.0, 9.0, 9.0, 9.0};
    int32_t on[5] = {10, 10, 10, 10, 10};
    rm_sky_error_detail d;
    CHECK(rm_sky_sun_position_propagate(v, s, NULL, ov, os, on, og, &d) == 1 + 256);
    CHECK(strcmp(d.field, "std_dev") == 0);
    CHECK(ov[0] == 7.0 && os[4] == 8.0 && og[0] == 9.0 && on[2] == 10);
    s[0] = NAN;
    CHECK(rm_sky_sun_position_propagate(v, s, NULL, ov, os, on, og, NULL) == 257);
    s[0] = INFINITY;
    CHECK(rm_sky_sun_position_propagate(v, s, NULL, ov, os, on, og, NULL) == 257);
    CHECK(ov[0] == 7.0 && os[4] == 8.0 && og[0] == 9.0 && on[2] == 10);
}

static void other_errors(void)
{
    double v[1] = {2451545.0};
    const double s[1] = {1e-4};
    const double bad[1] = {2.0};
    double ov[5] = {7.0, 7.0, 7.0, 7.0, 7.0};
    double os[5];
    double og[5];
    int32_t on[5];
    rm_sky_error_detail d;
    CHECK(rm_sky_error_kind(rm_sky_sun_position_propagate(NULL, s, NULL, ov, os, on, og, NULL)) == RM_SKY_NULL_POINTER);
    v[0] = NAN;
    CHECK(rm_sky_error_kind(rm_sky_sun_position_propagate(v, s, NULL, ov, os, on, og, &d)) == RM_SKY_INVALID_INPUT);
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
    identity_and_exact();
    correlated();
    single_precision();
    bad_std_dev();
    other_errors();
    if (failures == 0) {
        (void)printf("ok\n");
    }
    return failures == 0 ? 0 : 1;
}
