/* Copyright (c) 2026 Kevin J. Rice */
/* Scalar bits, array errors, and caller-owned details at the C boundary. */
#include "ricemath_sky_batch.h"
#include <assert.h>
#include <math.h>
#include <string.h>

enum { MAXN = 201 };

typedef int32_t (*unary)(const double *, size_t, double *, size_t, rm_sky_error_detail *);
typedef int32_t (*scalar1)(double, double *, rm_sky_error_detail *);
typedef int32_t (*binary)(const double *, size_t, const double *, size_t, double *, size_t, rm_sky_error_detail *);
typedef int32_t (*scalar2)(double, double, double *, rm_sky_error_detail *);

static uint64_t bits_of(double value) {
    uint64_t result = 0;
    memcpy(&result, &value, sizeof result);
    return result;
}

static const size_t SIZES[] = {0, 1, 63, 64, 65, 200};
#define SIZE_COUNT (sizeof SIZES / sizeof SIZES[0])

/* ---- one input ---- */

static void fill_unary(double *in, double *out, double valid) {
    for (size_t i = 0; i < MAXN; ++i) {
        in[i] = valid + (double)i / 1000.0;
        out[i] = -7.0;
    }
}

static void expect_element(int32_t code, double expected, double actual, int skipped) {
    if (skipped) {
        assert(isnan(actual));
        return;
    }
    assert(code == 0);
    assert(bits_of(expected) == bits_of(actual));
}

static void expect_same_unary(scalar1 scalar, const double *in, const double *out, size_t n, size_t skip) {
    double expected = 0.0;
    for (size_t i = 0; i < n; ++i) {
        int32_t code = (i == skip) ? 0 : scalar(in[i], &expected, NULL);
        expect_element(code, expected, out[i], i == skip);
    }
}

static void unary_length_errors(unary bulk, const double *in, double *out, size_t n) {
    rm_sky_error_detail d;
    out[0] = -7.0;
    assert(bulk(in, n, out, n + 1, &d) != 0);
    assert(out[0] == -7.0 && d.expected == n + 1 && d.found == n);
}

static void unary_bad_element(unary bulk, scalar1 scalar, double *in, double *out, size_t n, double bad) {
    rm_sky_error_detail d;
    double expected = 0.0;
    size_t index = n / 2;
    double saved = in[index];
    in[index] = bad;
    int32_t code = bulk(in, n, out, n, &d);
    assert(code == scalar(bad, &expected, NULL));
    assert(d.set == RM_SKY_DETAIL_INDEX && d.index == index);
    expect_same_unary(scalar, in, out, n, index);
    in[index] = saved;
}

static void unary_null_pointers(unary bulk, const double *in, double *out, size_t n) {
    rm_sky_error_detail d;
    out[0] = -7.0;
    assert(bulk(NULL, n, out, n, &d) == 260);
    assert(out[0] == -7.0 && d.set == 0);
    assert(bulk(in, n, NULL, n, &d) == 772);
}

static void unary_one_size(unary bulk, scalar1 scalar, double valid, double invalid, size_t n) {
    double in[MAXN];
    double out[MAXN];
    rm_sky_error_detail d;
    fill_unary(in, out, valid);
    assert(bulk(in, n, out, n, &d) == 0);
    assert(d.code == 0 && d.set == 0);
    expect_same_unary(scalar, in, out, n, MAXN);
    unary_length_errors(bulk, in, out, n);
    if (n == 0) {
        assert(bulk(NULL, 0, NULL, 0, &d) == 0);
        return;
    }
    const double bad[] = {NAN, INFINITY, invalid};
    for (size_t b = 0; b < 3; ++b) {
        unary_bad_element(bulk, scalar, in, out, n, bad[b]);
    }
    unary_null_pointers(bulk, in, out, n);
}

static void unary_first_bad(unary bulk, double valid, double invalid) {
    double in[MAXN];
    double out[MAXN];
    rm_sky_error_detail d;
    fill_unary(in, out, valid);
    in[0] = NAN;
    in[2] = invalid;
    assert(bulk(in, 3, out, 3, &d) != 0);
    assert(d.index == 0 && isnan(out[0]) && isnan(out[2]));
}

static void check_unary(unary bulk, scalar1 scalar, double valid, double invalid) {
    for (size_t k = 0; k < SIZE_COUNT; ++k) {
        unary_one_size(bulk, scalar, valid, invalid, SIZES[k]);
    }
    unary_first_bad(bulk, valid, invalid);
}

/* ---- two inputs ---- */

static void fill_binary(double *jd, double *dt, double *out) {
    for (size_t i = 0; i < MAXN; ++i) {
        jd[i] = 2451545.0 + (double)i / 100.0;
        dt[i] = 64.0;
        out[i] = -7.0;
    }
}

static void expect_same_binary(scalar2 scalar, const double *jd, const double *dt, const double *out, size_t n,
                               size_t skip) {
    double expected = 0.0;
    for (size_t i = 0; i < n; ++i) {
        int32_t code = (i == skip) ? 0 : scalar(jd[i], dt[i], &expected, NULL);
        expect_element(code, expected, out[i], i == skip);
    }
}

static void binary_length_errors(binary bulk, const double *jd, const double *dt, double *out, size_t n) {
    rm_sky_error_detail d;
    for (size_t which = 0; which < 3; ++which) {
        out[0] = -7.0;
        assert(bulk(jd, n + (which == 0), dt, n + (which == 1), out, n + (which == 2), &d) != 0);
        assert(out[0] == -7.0 && d.set == (RM_SKY_DETAIL_EXPECTED | RM_SKY_DETAIL_FOUND));
    }
}

static void binary_bad_element(binary bulk, scalar2 scalar, double *jd, double *dt, double *out, size_t n,
                               double bad, size_t which) {
    rm_sky_error_detail d;
    double expected = 0.0;
    size_t index = n / 2;
    double *changed = (which == 0) ? jd : dt;
    double saved = changed[index];
    changed[index] = bad;
    int32_t code = bulk(jd, n, dt, n, out, n, &d);
    int32_t scalar_code = scalar(jd[index], dt[index], &expected, NULL);
    assert(code == (scalar_code % 256) + ((which == 0) ? 256 : 768));
    assert(d.index == index && d.set == RM_SKY_DETAIL_INDEX);
    expect_same_binary(scalar, jd, dt, out, n, index);
    changed[index] = saved;
}

static void binary_null_pointers(binary bulk, const double *jd, const double *dt, double *out, size_t n) {
    rm_sky_error_detail d;
    assert(bulk(NULL, n, dt, n, out, n, &d) == 260);
    assert(bulk(jd, n, NULL, n, out, n, &d) == 772);
    assert(bulk(jd, n, dt, n, NULL, n, &d) == 1284);
}

static void binary_one_size(binary bulk, scalar2 scalar, size_t n) {
    double jd[MAXN];
    double dt[MAXN];
    double out[MAXN];
    rm_sky_error_detail d;
    fill_binary(jd, dt, out);
    assert(bulk(jd, n, dt, n, out, n, &d) == 0);
    expect_same_binary(scalar, jd, dt, out, n, MAXN);
    binary_length_errors(bulk, jd, dt, out, n);
    if (n == 0) {
        assert(bulk(NULL, 0, NULL, 0, NULL, 0, NULL) == 0);
        return;
    }
    const double bad[] = {NAN, INFINITY, 1000001.0};
    for (size_t b = 0; b < 3; ++b) {
        binary_bad_element(bulk, scalar, jd, dt, out, n, bad[b], 1);
    }
    for (size_t b = 0; b < 2; ++b) {
        binary_bad_element(bulk, scalar, jd, dt, out, n, bad[b], 0);
    }
    binary_null_pointers(bulk, jd, dt, out, n);
}

static void check_binary(binary bulk, scalar2 scalar) {
    for (size_t k = 0; k < SIZE_COUNT; ++k) {
        binary_one_size(bulk, scalar, SIZES[k]);
    }
}

static void check_null_order(void) {
    /* Check every null pointer before reporting a mismatched input length. */
    double jd = 2451545.0;
    double out = -7.0;
    rm_sky_error_detail detail;
    assert(rm_sky_tt_from_ut1_batch(&jd, 0, NULL, 1, &out, 1, &detail) == 772);
    assert(out == -7.0 && detail.set == 0);
    assert(rm_sky_tt_from_ut1_batch(&jd, 0, &jd, 1, NULL, 1, &detail) == 1284);
    assert(detail.set == 0);
}

int main(void) {
    check_unary(rm_sky_mean_obliquity_batch, rm_sky_mean_obliquity, 2451545.0, 0.0);
    check_unary(rm_sky_greenwich_mean_sidereal_time_batch, rm_sky_greenwich_mean_sidereal_time, 2451545.0, 0.0);
    check_unary(rm_sky_illuminated_fraction_batch, rm_sky_illuminated_fraction, 1.0, -1.0);
    check_binary(rm_sky_tt_from_ut1_batch, rm_sky_tt_from_ut1);
    check_binary(rm_sky_ut1_from_tt_batch, rm_sky_ut1_from_tt);
    check_null_order();
    return 0;
}
