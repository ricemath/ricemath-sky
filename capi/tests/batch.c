/* Copyright (c) 2026 Kevin J. Rice */
/* Scalar bits, array errors, and caller-owned details at the C boundary. */
#include "ricemath_sky_batch.h"
#include <assert.h>
#include <math.h>
#include <string.h>

typedef int32_t (*unary)(const double *, size_t, double *, size_t, rm_sky_error_detail *);
typedef int32_t (*scalar1)(double, double *, rm_sky_error_detail *);
typedef int32_t (*binary)(const double *, size_t, const double *, size_t, double *, size_t, rm_sky_error_detail *);
typedef int32_t (*scalar2)(double, double, double *, rm_sky_error_detail *);

static void check_unary(unary bulk, scalar1 scalar, double valid, double invalid) {
    const size_t sizes[] = {0, 1, 63, 64, 65, 200};
    double in[201], out[201], expected;
    rm_sky_error_detail d;
    for (size_t k = 0; k < sizeof sizes / sizeof *sizes; ++k) {
        size_t n = sizes[k];
        for (size_t i = 0; i < 201; ++i) { in[i] = valid + (double)i / 1000.0; out[i] = -7.0; }
        assert(bulk(in, n, out, n, &d) == 0);
        assert(d.code == 0 && d.set == 0);
        for (size_t i = 0; i < n; ++i) {
            assert(scalar(in[i], &expected, NULL) == 0);
            assert(memcmp(&expected, &out[i], sizeof expected) == 0);
        }
        out[0] = -7.0;
        assert(bulk(in, n, out, n + 1, &d) != 0);
        assert(out[0] == -7.0 && d.expected == n + 1 && d.found == n);
        if (n == 0) { assert(bulk(NULL, 0, NULL, 0, &d) == 0); continue; }
        const double bad[] = {NAN, INFINITY, invalid};
        for (size_t b = 0; b < 3; ++b) {
            size_t index = n / 2;
            double saved = in[index];
            in[index] = bad[b];
            int32_t code = bulk(in, n, out, n, &d);
            assert(code == scalar(bad[b], &expected, NULL));
            assert(d.set == RM_SKY_DETAIL_INDEX && d.index == index);
            for (size_t i = 0; i < n; ++i) {
                if (i == index) { assert(isnan(out[i])); continue; }
                assert(scalar(in[i], &expected, NULL) == 0);
                assert(memcmp(&expected, &out[i], sizeof expected) == 0);
            }
            in[index] = saved;
        }
        out[0] = -7.0;
        assert(bulk(NULL, n, out, n, &d) == 260);
        assert(out[0] == -7.0 && d.set == 0);
        assert(bulk(in, n, NULL, n, &d) == 772);
    }
    in[0] = NAN; in[1] = valid; in[2] = invalid;
    assert(bulk(in, 3, out, 3, &d) != 0);
    assert(d.index == 0 && isnan(out[0]) && isnan(out[2]));
}

static void check_binary(binary bulk, scalar2 scalar) {
    const size_t sizes[] = {0, 1, 63, 64, 65, 200};
    double jd[201], dt[201], out[201], expected;
    rm_sky_error_detail d;
    for (size_t k = 0; k < sizeof sizes / sizeof *sizes; ++k) {
        size_t n = sizes[k];
        for (size_t i = 0; i < 201; ++i) { jd[i] = 2451545.0 + (double)i / 100.0; dt[i] = 64.0; out[i] = -7.0; }
        assert(bulk(jd, n, dt, n, out, n, &d) == 0);
        for (size_t i = 0; i < n; ++i) {
            assert(scalar(jd[i], dt[i], &expected, NULL) == 0);
            assert(memcmp(&expected, &out[i], sizeof expected) == 0);
        }
        for (size_t which = 0; which < 3; ++which) {
            out[0] = -7.0;
            assert(bulk(jd, n + (which == 0), dt, n + (which == 1), out, n + (which == 2), &d) != 0);
            assert(out[0] == -7.0 && d.set == (RM_SKY_DETAIL_EXPECTED | RM_SKY_DETAIL_FOUND));
        }
        if (n == 0) { assert(bulk(NULL, 0, NULL, 0, NULL, 0, NULL) == 0); continue; }
        const double bad[] = {NAN, INFINITY, 1000001.0};
        for (size_t b = 0; b < 3; ++b) {
            size_t index = n / 2;
            dt[index] = bad[b];
            int32_t code = bulk(jd, n, dt, n, out, n, &d);
            assert(code == (scalar(jd[index], bad[b], &expected, NULL) % 256) + 768);
            assert(d.index == index && d.set == RM_SKY_DETAIL_INDEX);
            for (size_t i = 0; i < n; ++i) {
                if (i == index) { assert(isnan(out[i])); continue; }
                assert(scalar(jd[i], dt[i], &expected, NULL) == 0);
                assert(memcmp(&expected, &out[i], sizeof expected) == 0);
            }
            dt[index] = 64.0;
        }
        assert(bulk(NULL, n, dt, n, out, n, &d) == 260);
        assert(bulk(jd, n, NULL, n, out, n, &d) == 772);
        assert(bulk(jd, n, dt, n, NULL, n, &d) == 1284);
    }
}

int main(void) {
    check_unary(rm_sky_mean_obliquity_batch, rm_sky_mean_obliquity, 2451545.0, 0.0);
    check_unary(rm_sky_greenwich_mean_sidereal_time_batch, rm_sky_greenwich_mean_sidereal_time, 2451545.0, 0.0);
    check_unary(rm_sky_illuminated_fraction_batch, rm_sky_illuminated_fraction, 1.0, -1.0);
    check_binary(rm_sky_tt_from_ut1_batch, rm_sky_tt_from_ut1);
    check_binary(rm_sky_ut1_from_tt_batch, rm_sky_ut1_from_tt);
    /* Check every null pointer before reporting a mismatched input length. */
    double jd = 2451545.0, out = -7.0;
    rm_sky_error_detail detail;
    assert(rm_sky_tt_from_ut1_batch(&jd, 0, NULL, 1, &out, 1, &detail) == 772);
    assert(out == -7.0 && detail.set == 0);
    assert(rm_sky_tt_from_ut1_batch(&jd, 0, &jd, 1, NULL, 1, &detail) == 1284);
    assert(detail.set == 0);
    return 0;
}
