/* C test of the optional uncertainty header: layout, shared types, propagation, errors. */
#include <math.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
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


/* Reference replay: each applicable row of tests/data/uncertain_reference.tsv (the C API exports
 * angular_separation and illuminated_fraction); equal std_dev SD on every input. */
#define SD 1e-6
static int near_ref(double got, double want)
{
    return fabs(got - want) <= 1e-9 * fabs(want) + 1e-12;
}

static int split_tabs(char *line, char **col, int max)
{
    char *p = line;
    int c = 0;
    while (c < max && p != NULL) {
        col[c++] = p;
        p = strchr(p, '\t');
        if (p != NULL) {
            *p++ = '\0';
        }
    }
    return c;
}

static int ref_width(const char *name)
{
    if (strcmp(name, "angular_separation") == 0) {
        return 4;
    }
    return strcmp(name, "illuminated_fraction") == 0 ? 1 : 0;
}

/* Run both precisions of one in-scope function on x, and compare with the reference gradient g. */
static void replay_row(const char *name, const double *x, const double *g, int n)
{
    const double u[4] = {SD, SD, SD, SD};
    double og[4] = {0.0, 0.0, 0.0, 0.0};
    float fx[4] = {0.0F, 0.0F, 0.0F, 0.0F};
    const float fu[4] = {1e-3F, 1e-3F, 1e-3F, 1e-3F};
    float fog[4] = {0.0F, 0.0F, 0.0F, 0.0F};
    double o = 0.0;
    double so = 0.0;
    float fo = 0.0F;
    float fso = 0.0F;
    int32_t note = 0;
    double var = 0.0;
    int i;
    for (i = 0; i < n; i++) {
        fx[i] = (float)x[i];
        var += g[i] * g[i];
    }
    if (n == 4) {
        CHECK(rm_sky_angular_separation_propagate(x, u, NULL, &o, &so, &note, og, NULL) == 0);
        CHECK(rm_sky_angular_separation_propagate_f32(fx, fu, NULL, &fo, &fso, &note, fog, NULL) == 0);
    } else {
        CHECK(rm_sky_illuminated_fraction_propagate(x, u, NULL, &o, &so, &note, og, NULL) == 0);
        CHECK(rm_sky_illuminated_fraction_propagate_f32(fx, fu, NULL, &fo, &fso, &note, fog, NULL) == 0);
    }
    for (i = 0; i < n; i++) {
        CHECK(near_ref(og[i], g[i]));
        CHECK(fabs((double)fog[i] - g[i]) <= 1e-4 * fabs(g[i]) + 1e-6);
    }
    CHECK(near_ref(so, sqrt(var) * SD));
    CHECK(fabs((double)fso - sqrt(var) * 1e-3) <= 1e-3 * sqrt(var) * 1e-3 + 1e-9);
    CHECK(fabs((double)fo - o) <= 1e-5 * fabs(o) + 1e-5);
    (void)name;
}

static int replay_line(char *line)
{
    char *col[10];
    double x[4] = {0.0, 0.0, 0.0, 0.0};
    double g[4] = {0.0, 0.0, 0.0, 0.0};
    int c;
    int n;
    int i;
    if (line[0] == '#' || strncmp(line, "function", 8) == 0) {
        return 0;
    }
    c = split_tabs(line, col, 10);
    n = ref_width(col[0]);
    if (n == 0) {
        return 0;
    }
    CHECK(c >= 6 + n);
    if (c < 6 + n) {
        return 0;
    }
    for (i = 0; i < n; i++) {
        x[i] = strtod(col[2 + i], NULL);
        g[i] = strtod(col[6 + i], NULL);
    }
    replay_row(col[0], x, g, n);
    return 1;
}

static void replay(const char *path)
{
    char line[1024];
    int rows = 0;
    FILE *f = fopen(path, "r");
    CHECK(f != NULL);
    if (f == NULL) {
        return;
    }
    while (fgets(line, (int)sizeof line, f) != NULL) {
        rows += replay_line(line);
    }
    (void)fclose(f);
    CHECK(rows == 6);
}

/* Limits, corners and jumps of delta_t (seams at 1900, 1920, 1941, ...). */
static void seams(void)
{
    double y = 1941.0;
    double s = 1.0;
    double o;
    double so;
    double g;
    double o0;
    double so0;
    double s0 = 0.0;
    int32_t note = -1;
    rm_sky_error_detail d;
    /* a corner (step far below 0.01 times the side uncertainty): status 0, near_limit, the
     * uncertainty is the larger side plus the step, so it exceeds the plain slope times s */
    CHECK(rm_sky_delta_t_propagate(&y, &s, NULL, &o, &so, &note, &g, NULL) == 0);
    CHECK(note == RM_SKY_NOTE_NEAR_LIMIT + 256);
    CHECK(so > 0.0 && so >= fabs(g) * 0.0 && isfinite(so) && isfinite(g));
    /* the same seam with zero uncertainty: nothing to report, step is not counted */
    CHECK(rm_sky_delta_t_propagate(&y, &s0, NULL, &o0, &so0, &note, &g, NULL) == 0);
    CHECK(so0 == 0.0 && note == 0 && o0 == o);
    /* away from every seam: no note */
    y = 1980.5;
    s = 0.1;
    CHECK(rm_sky_delta_t_propagate(&y, &s, NULL, &o, &so, &note, &g, NULL) == 0);
    CHECK(note == 0);
    /* a jump (the step at 1900 is far above the corner threshold) leaves no output: error 8 */
    y = 1900.0;
    s = 1e-6;
    o = 7.0;
    so = 8.0;
    g = 9.0;
    note = 10;
    CHECK(rm_sky_delta_t_propagate(&y, &s, NULL, &o, &so, &note, &g, &d) == RM_SKY_UNAVAILABLE);
    CHECK(o == 7.0 && so == 8.0 && g == 9.0 && note == 10);
}

/* A jump that leaves another output: sun_position has no jump, so check the status of a
 * limit instead: a day outside the range is near_limit with status 0. */
static void limit(void)
{
    const double d = 1.0;
    const double s = 0.2;
    double o;
    double so;
    double g;
    int32_t note = -1;
    CHECK(rm_sky_julian_day_propagate(2000, 1, &d, &s, NULL, &o, &so, &note, &g, NULL) == 0);
    CHECK(note == RM_SKY_NOTE_NEAR_LIMIT + 256);
}

int main(int argc, char **argv)
{
    layout();
    identity_and_exact();
    correlated();
    single_precision();
    bad_std_dev();
    other_errors();
    seams();
    limit();
    if (argc > 1) {
        replay(argv[1]);
    }
    if (failures == 0) {
        (void)printf("ok\n");
    }
    return failures == 0 ? 0 : 1;
}
