/* Test helpers: number parsing, comparison, callback bodies and direct C results. */
#include <math.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_sky.h"

int rmt_num(const char *text, double *out);
int rmt_close(const double *y, const double *o, const double *tol, int tau);
int rmt_close_x(const double *y, const double *o, const double *x, const double *tol, int tau);
int rmt_same(const double *a, const double *b);
int rmt_dist(double jd_tt, double *out);
int rmt_sun(double jd_tt, rm_sky_sky_position *out);
int rmt_planet(double jd_tt, rm_sky_sky_position *out);
int rmt_ref(int id, double *v);

int rmt_num(const char *text, double *out) { *out = strtod(text, NULL); return 0; }

int rmt_close(const double *y, const double *o, const double *tol, int tau)
{
    double d = *y - *o;
    if (tau) d = remainder(d, 6.283185307179586);
    return fabs(d) <= *tol;
}

int rmt_close_x(const double *y, const double *o, const double *x, const double *tol, int tau)
{
    double gap = *x - *o, bound;
    if (tau) gap = remainder(gap, 6.283185307179586);
    bound = *tol + fabs(gap);
    return rmt_close(y, x, &bound, tau);
}

int rmt_same(const double *a, const double *b) { return memcmp(a, b, sizeof *a) == 0 || *a == *b; }

int rmt_dist(double jd_tt, double *out) { *out = 1000.0 + 10.0 * cos((jd_tt - 2451545.0) / 5.0); return 0; }

int rmt_sun(double jd_tt, rm_sky_sky_position *out)
{
    (void)jd_tt;
    out->right_ascension = 0.0; out->declination = 0.0; out->distance = 1.5e8;
    return 0;
}

int rmt_planet(double jd_tt, rm_sky_sky_position *out)
{
    out->right_ascension = (jd_tt - 2451545.0) * 0.01; out->declination = 0.001; out->distance = 1.0e8;
    return 0;
}

static int dist_cb(void *c, double t, double *o) { (void)c; return rmt_dist(t, o); }
static int sun_cb(void *c, double t, rm_sky_sky_position *o) { (void)c; return rmt_sun(t, o); }
static int planet_cb(void *c, double t, rm_sky_sky_position *o) { (void)c; return rmt_planet(t, o); }

#define P(n, x) v[n] = (double)(x)
#define J 2461000.5

int rmt_ref(int id, double *v)
{
    int rc = -1;
    uint32_t a = 0, b = 0;
    rm_sky_error_detail d;
    rm_sky_equatorial eq = {0};
    rm_sky_horizontal hz = {0};
    rm_sky_apsis_event ap = {0};
    switch (id) {
    case 1: rc = rm_sky_next_apsis_kepler(J, 0, 2451545.0, 0.1, 0.0172, 1.0, 0.0167, &ap, &d); P(0, ap.jd_tt); P(1, ap.distance); break;
    case 2: rc = rm_sky_next_apsis_search(2451545.0, 0, 1.0, dist_cb, NULL, &ap, &d); P(0, ap.jd_tt); P(1, ap.distance); break;
    case 3: {
        rm_sky_transit t = {0};
        rc = rm_sky_planet_transit_search(2451544.0, 2451546.0, 696000.0, 6051.0, sun_cb, planet_cb, NULL, &t, &d);
        P(0, t.has_transit); P(1, t.has_interior); P(2, t.exterior_ingress); P(3, t.interior_ingress);
        P(4, t.greatest); P(5, t.interior_egress); P(6, t.exterior_egress); P(7, t.min_separation); break; }
    case 4: rc = rm_sky_day_of_year(2024, 12, 31, &a, &d); P(0, a); break;
    case 5: rc = rm_sky_gregorian_easter(2027, &a, &b, &d); P(0, a); P(1, b); break;
    case 6: rc = rm_sky_day_of_week(J, &a, &d); P(0, a); break;
    case 7: rc = rm_sky_jd_from_unix(1.8e9, &v[0], &d); break;
    case 8: rc = rm_sky_moon_topocentric(J, 69.0, 0.7, -1.8, 1600.0, &eq, &d); P(0, eq.right_ascension); P(1, eq.declination); break;
    case 9: rc = rm_sky_equation_of_time(J, &v[0], &d); break;
    case 10: rc = rm_sky_sun_hour_angle(J, 69.0, -1.8, &v[0], &d); break;
    case 11: rc = rm_sky_sun_horizontal(J, 69.0, 0.7, -1.8, &hz, &d); P(0, hz.azimuth); P(1, hz.altitude); break;
    case 12: { rm_sky_moon_apsis m = {0}; rc = rm_sky_next_moon_apsis(J, &m, &d); P(0, m.perigee); P(1, m.jd_tt); P(2, m.distance); break; }
    case 13: { rm_sky_moon_node m = {0}; rc = rm_sky_next_moon_node(J, &m, &d); P(0, m.ascending); P(1, m.jd_tt); break; }
    case 14: { rm_sky_lunar_eclipse e = {0}; rc = rm_sky_next_lunar_eclipse(J, &e, &d);
        P(0, e.kind); P(1, e.jd_tt); P(2, e.separation); P(3, e.umbral_magnitude); P(4, e.penumbral_magnitude); break; }
    case 15: { rm_sky_solar_eclipse e = {0}; rc = rm_sky_next_solar_eclipse(J, &e, &d); P(0, e.kind); P(1, e.jd_tt); P(2, e.axis_distance); break; }
    case 16: rc = rm_sky_next_solar_longitude(J, 1.5, &v[0], &d); break;
    case 17: rc = rm_sky_equinox_solstice(2027, 1, &v[0], &d); break;
    case 18: rc = rm_sky_lunar_shadow_radii(J, &v[0], &v[1], &d); break;
    case 19: rc = rm_sky_parallactic_angle(0.5, 0.3, 0.7, &v[0], &d); break;
    case 20: rc = rm_sky_unix_from_jd(J, &v[0], &d); break;
    case 21: rc = rm_sky_moon_horizontal(J, 69.0, 0.7, -1.8, 1600.0, &hz, &d); P(0, hz.azimuth); P(1, hz.altitude); break;
    case 22: { rm_sky_ecliptic e = {0}; rc = rm_sky_equatorial_to_ecliptic(1.0, 0.3, 0.409, &e, &d); P(0, e.longitude); P(1, e.latitude); break; }
    case 23: { rm_sky_hour_angle_declination h = {0}; rc = rm_sky_horizontal_to_equatorial(1.0, 0.3, 0.7, &h, &d); P(0, h.hour_angle); P(1, h.declination); break; }
    case 24: rc = rm_sky_precess_equatorial(1.0, 0.3, 2451545.0, J, &eq, &d); P(0, eq.right_ascension); P(1, eq.declination); break;
    case 25: { rm_sky_galactic g = {0}; rc = rm_sky_equatorial_to_galactic(1.0, 0.3, &g, &d); P(0, g.longitude); P(1, g.latitude); break; }
    case 26: rc = rm_sky_galactic_to_equatorial(1.0, 0.3, &eq, &d); P(0, eq.right_ascension); P(1, eq.declination); break;
    default: break;
    }
    return rc;
}
