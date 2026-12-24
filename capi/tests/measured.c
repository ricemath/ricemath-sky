/* C99 test of the measured calls rm_sky_<name>_u and rm_sky_<name>_f32_u. */
#include <math.h>
#include <pthread.h>
#include <stdint.h>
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
    uint64_t x;
    uint64_t y;
    (void)memcpy(&x, &a, sizeof x);
    (void)memcpy(&y, &b, sizeof y);
    return x == y;
}

/* True when every byte still has the prefill value. */
static int untouched(const void *p, size_t n)
{
    const unsigned char *b = (const unsigned char *)p;
    size_t i;
    int same = 1;
    for (i = 0; i < n; i++) {
        same = same && b[i] == 0x5a;
    }
    return same;
}

/* Reference: nominal bits equal the plain call; std_dev equals the propagate form; exact gives 0. */
static void reference(void)
{
    rm_sky_sun_position_values plain;
    rm_sky_sun_position_measured m;
    rm_sky_sun_position_measured_f32 m32;
    rm_measured jd = {2451545.0, 1e-4};
    rm_measured exact = {2451545.0, 0.0};
    rm_measured_f32 jd32 = {2451545.0f, 1e-4f};
    const double val[1] = {2451545.0};
    const double sd[1] = {1e-4};
    double v[5];
    double s[5];
    double g[5];
    int32_t n[5];
    rm_sky_error_detail d;
    CHECK(rm_sky_sun_position(2451545.0, &plain, &d) == 0);
    CHECK(rm_sky_sun_position_u(jd, &m, &d) == 0);
    CHECK(bits_equal(m.true_longitude.value, plain.true_longitude));
    CHECK(bits_equal(m.declination.value, plain.declination));
    CHECK(m.apparent_longitude.note == 0 && m.distance.std_dev > 0.0);
    CHECK(rm_sky_sun_position_propagate(val, sd, NULL, v, s, n, g, &d) == 0);
    CHECK(bits_equal(m.right_ascension.std_dev, s[3]));
    CHECK(rm_sky_sun_position_f32_u(jd32, &m32, &d) == 0);
    CHECK(fabs((double)m32.true_longitude.value - plain.true_longitude) < 1e-6);
    CHECK(rm_sky_sun_position_u(exact, &m, &d) == 0);
    CHECK(m.true_longitude.std_dev == 0.0 && m.declination.std_dev == 0.0);
}

/* Integer inputs stay first and plain; one measured output. */
static void leading_integers(void)
{
    double plain;
    rm_measured_out o;
    rm_measured_out_f32 o32;
    rm_measured day = {1.5, 0.25};
    rm_measured_f32 day32 = {1.5f, 0.25f};
    rm_sky_error_detail d;
    CHECK(rm_sky_julian_day(2024, 3, 1.5, &plain, &d) == 0);
    CHECK(rm_sky_julian_day_u(2024, 3, day, &o, &d) == 0);
    CHECK(bits_equal(o.value, plain) && o.note == 0 && o.std_dev == 0.25);
    CHECK(rm_sky_julian_day_f32_u(2024, 3, day32, &o32, &d) == 0);
    CHECK(o32.std_dev == 0.25f);
}

/* Notes: text for the codes; ordinary results have note 0. */
static void notes(void)
{
    CHECK(strcmp(rm_sky_note_text(0), "nothing to report") == 0);
    CHECK(strstr(rm_sky_note_text(1 + 256), "near_limit") != NULL);
    CHECK(strstr(rm_sky_note_text(2 + 512), "unavailable") != NULL);
}

/* Errors: status and detail name the reason; prefilled outputs keep their bytes. */
static void errors(void)
{
    rm_sky_sun_position_measured m;
    rm_sky_sun_position_measured_f32 m32;
    rm_measured_out o;
    rm_measured_out_f32 o32;
    rm_measured bad = {2451545.0, -1.0};
    rm_measured nan_sd = {2451545.0, NAN};
    rm_measured_f32 bad32 = {2451545.0f, -1.0f};
    rm_measured out_of_range = {1e300, 0.0};
    rm_sky_error_detail d;
    int32_t st;
    memset(&m, 0x5a, sizeof m);
    memset(&m32, 0x5a, sizeof m32);
    memset(&o, 0x5a, sizeof o);
    memset(&o32, 0x5a, sizeof o32);

    st = rm_sky_sun_position_u(bad, &m, &d);
    CHECK(rm_sky_error_kind(st) == RM_SKY_INVALID_INPUT && st / 256 == 1);
    CHECK(strcmp(d.field, "std_dev") == 0);
    CHECK(untouched(&m, sizeof m));
    st = rm_sky_sun_position_u(nan_sd, &m, &d);
    CHECK(rm_sky_error_kind(st) == RM_SKY_INVALID_INPUT && strcmp(d.field, "std_dev") == 0);
    CHECK(untouched(&m, sizeof m));
    st = rm_sky_sun_position_f32_u(bad32, &m32, &d);
    CHECK(rm_sky_error_kind(st) == RM_SKY_INVALID_INPUT && strcmp(d.field, "std_dev") == 0);
    CHECK(untouched(&m32, sizeof m32));

    st = rm_sky_delta_t_u(out_of_range, &o, &d);
    CHECK(st != 0 && rm_sky_error_kind(st) == RM_SKY_INVALID_INPUT);
    CHECK(untouched(&o, sizeof o));
    st = rm_sky_delta_t_u(out_of_range, &o, NULL);
    CHECK(st != 0);

    st = rm_sky_delta_t_u(bad, NULL, &d);
    CHECK(rm_sky_error_kind(st) == RM_SKY_NULL_POINTER && strcmp(d.field, "out") == 0);
    st = rm_sky_delta_t_f32_u(bad32, NULL, &d);
    CHECK(rm_sky_error_kind(st) == RM_SKY_NULL_POINTER);
    st = rm_sky_delta_t_f32_u(bad32, &o32, &d);
    CHECK(st != 0 && untouched(&o32, sizeof o32));
}

struct job {
    int ok;
    int which;
};

static void *worker(void *p)
{
    struct job *j = (struct job *)p;
    int i;
    j->ok = 1;
    for (i = 0; i < 200; i++) {
        rm_sky_error_detail d;
        rm_sky_sun_position_measured m;
        rm_sky_sun_position_measured_f32 m32;
        rm_measured good = {2451545.0 + (double)j->which, 1e-4};
        rm_measured_f32 good32 = {2451545.0f, 1e-4f};
        rm_measured bad = {2451545.0, -1.0};
        rm_sky_sun_position_values plain;
        if (rm_sky_sun_position(good.value, &plain, &d) != 0
            || rm_sky_sun_position_u(good, &m, &d) != 0
            || !bits_equal(m.true_longitude.value, plain.true_longitude)
            || rm_sky_sun_position_f32_u(good32, &m32, &d) != 0) {
            j->ok = 0;
        }
        if (rm_sky_sun_position_u(bad, &m, &d) == 0 || strcmp(d.field, "std_dev") != 0
            || strcmp(rm_sky_note_text(0), "nothing to report") != 0) {
            j->ok = 0;
        }
    }
    return NULL;
}

static void threads(void)
{
    pthread_t t[4];
    struct job jobs[4];
    int i;
    for (i = 0; i < 4; i++) {
        jobs[i].which = i;
        jobs[i].ok = 0;
        CHECK(pthread_create(&t[i], NULL, worker, &jobs[i]) == 0);
    }
    for (i = 0; i < 4; i++) {
        (void)pthread_join(t[i], NULL);
        CHECK(jobs[i].ok == 1);
    }
}

int main(void)
{
    reference();
    leading_integers();
    notes();
    errors();
    threads();
    if (failures != 0) {
        (void)printf("%d failures\n", failures);
        return 1;
    }
    return 0;
}
