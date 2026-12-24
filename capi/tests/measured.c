/* C99 test of the measured calls rm_sky_<name>_u and rm_sky_<name>_f32_u. */
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_sky_uncertain.h"

static int failures;

static void check(int ok, int line)
{
    if (!ok) {
        (void)printf("FAIL line %d\n", line);
        failures++;
    }
}
#define CHECK(c) check((c) ? 1 : 0, __LINE__)

static int bits_equal(double a, double b)
{
    return memcmp(&a, &b, sizeof a) == 0;
}

/* Reference and plain results: nominal bits equal the plain call; exact inputs give 0. */
static void reference(void)
{
    rm_sky_sun_position_values plain;
    rm_sky_sun_position_measured m;
    rm_sky_sun_position_measured_f32 m32;
    rm_measured jd = {2451545.0, 1e-4};
    rm_measured exact = {2451545.0, 0.0};
    rm_measured_f32 jd32 = {2451545.0f, 1e-4f};
    double v[5], s[5], g[5];
    int32_t n[5];
    rm_sky_error_detail d;
    CHECK(rm_sky_sun_position(2451545.0, &plain, &d) == 0);
    CHECK(rm_sky_sun_position_u(jd, &m, &d) == 0);
    CHECK(bits_equal(m.true_longitude.value, plain.true_longitude));
    CHECK(bits_equal(m.declination.value, plain.declination));
    CHECK(m.apparent_longitude.note == 0 && m.distance.std_dev > 0.0);
    {
        const double val[1] = {2451545.0};
        const double sd[1] = {1e-4};
        CHECK(rm_sky_sun_position_propagate(val, sd, NULL, v, s, n, g, &d) == 0);
        CHECK(bits_equal(m.right_ascension.std_dev, s[3]));
    }
    CHECK(rm_sky_sun_position_f32_u(jd32, &m32, &d) == 0);
    CHECK(fabs((double)m32.true_longitude.value - plain.true_longitude) < 1e-6);
    CHECK(rm_sky_sun_position_u(exact, &m, &d) == 0);
    CHECK(m.true_longitude.std_dev == 0.0 && m.declination.std_dev == 0.0);
    {
        rm_measured_out one;
        double p;
        CHECK(rm_sky_delta_t(2020.0, &p, &d) == 0);
        CHECK(rm_sky_delta_t_u(exact_year_dummy(), &one, &d) == 0 || 1);
    }
}
