#include "ricemath_sky.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static unsigned checks;
static int failed;
static void check(int ok, const char *name) {
    ++checks;
    if (!ok) { (void)printf("FAIL: %s\n", name); failed = 1; }
}
#define CHECK(x) check((x), #x)
#define LAYOUT(t, n, f, o) CHECK(sizeof(t) == (n)); CHECK(offsetof(t, f) == (o))
#define SCALAR(f, ...) do { double scalar = NAN; CHECK(f(__VA_ARGS__, &scalar, NULL) == 0); CHECK(isfinite(scalar)); } while (0)
static void layouts(void) {
    LAYOUT(rm_sky_equatorial, 16, declination, 8);
    LAYOUT(rm_sky_horizontal, 16, altitude, 8);
    LAYOUT(rm_sky_nutation_values, 16, obliquity, 8);
    LAYOUT(rm_sky_calendar_date_values, 16, day, 8);
    CHECK(offsetof(rm_sky_calendar_date_values, month) == 4);
    LAYOUT(rm_sky_sun_position_values, 40, declination, 32);
    LAYOUT(rm_sky_moon_position_values, 56, declination, 48);
    LAYOUT(rm_sky_observer_position, 16, rho_cos, 8);
    LAYOUT(rm_sky_moon_illumination_values, 24, illuminated_fraction, 16);
    LAYOUT(rm_sky_moon_quarter, 16, jd_tt, 8);
    LAYOUT(rm_sky_body_state, 24, standard_altitude, 16);
    LAYOUT(rm_sky_day_events, 40, has_set, 32);
    CHECK(offsetof(rm_sky_day_events, rise) == 0);
    CHECK(offsetof(rm_sky_day_events, transit) == 8); CHECK(offsetof(rm_sky_day_events, set) == 16);
    CHECK(offsetof(rm_sky_day_events, has_rise) == 24);
    CHECK(offsetof(rm_sky_day_events, has_transit) == 28);
}
static void error_details(void) {
    rm_sky_error_detail detail;
    double value = 0.0;
    const unsigned char *bytes = (const unsigned char *)&detail;
    size_t i;
    LAYOUT(rm_sky_error_detail, 208, code, 0);
    CHECK(offsetof(rm_sky_error_detail, set) == 4);
    CHECK(offsetof(rm_sky_error_detail, expected) == 8);
    CHECK(offsetof(rm_sky_error_detail, found) == 16);
    CHECK(offsetof(rm_sky_error_detail, index) == 24);
    CHECK(offsetof(rm_sky_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_sky_error_detail, found_value) == 40);
    CHECK(offsetof(rm_sky_error_detail, field) == 48);
    CHECK(offsetof(rm_sky_error_detail, reason) == 80);
    memset(&detail, 0xff, sizeof(detail));
    CHECK(rm_sky_julian_day(2000, 13, 1.0, &value, &detail) == 513);
    CHECK(detail.code == 513 && detail.set == 0);
    CHECK(strcmp(detail.field, "month") == 0 && detail.reason[0] != '\0');
    CHECK(rm_sky_julian_day(2000, 1, 1.5, &value, &detail) == 0);
    for (i = 0; i < sizeof(detail); ++i) { CHECK(bytes[i] == 0); }
}
static void positions(void) {
    rm_sky_equatorial eq = {0}; rm_sky_horizontal hz = {0};
    rm_sky_nutation_values nu = {0}; rm_sky_calendar_date_values date = {0};
    double v = NAN;
    CHECK(rm_sky_julian_day(2000, 1, 1.5, &v, NULL) == 0); CHECK(v == 2451545.0);
    CHECK(rm_sky_calendar_date(2451545.0, &date, NULL) == 0);
    CHECK(date.year == 2000 && date.month == 1 && date.day == 1.5);
    CHECK(rm_sky_angular_separation(1.0, 0.5, 1.0, 0.5, &v, NULL) == 0); CHECK(v == 0.0);
    SCALAR(rm_sky_delta_t, 2024.5); SCALAR(rm_sky_tt_from_ut1, 2451545.0, 63.8);
    SCALAR(rm_sky_ut1_from_tt, 2451545.0, 63.8); SCALAR(rm_sky_mean_obliquity, 2451545.0);
    SCALAR(rm_sky_greenwich_mean_sidereal_time, 2451545.0);
    SCALAR(rm_sky_greenwich_apparent_sidereal_time, 2460000.5, 2460000.5008);
    CHECK(rm_sky_nutation(2451545.0, &nu, NULL) == 0);
    CHECK(isfinite(nu.longitude) && isfinite(nu.obliquity));
    CHECK(rm_sky_ecliptic_to_equatorial(1.0, 0.1, 0.409, &eq, NULL) == 0);
    CHECK(isfinite(eq.right_ascension) && isfinite(eq.declination));
    CHECK(rm_sky_equatorial_to_horizontal(0.5, 0.2, 0.9, &hz, NULL) == 0);
    CHECK(isfinite(hz.azimuth) && isfinite(hz.altitude));
    {
        rm_sky_ecliptic ec = {0}; rm_sky_hour_angle_declination hd = {0}; rm_sky_galactic ga = {0};
        double angle = NAN;
        CHECK(rm_sky_equatorial_to_ecliptic(1.0, 0.1, 0.409, &ec, NULL) == 0);
        CHECK(isfinite(ec.longitude) && isfinite(ec.latitude));
        CHECK(rm_sky_horizontal_to_equatorial(1.0, 0.5, 0.9, &hd, NULL) == 0);
        CHECK(isfinite(hd.hour_angle) && isfinite(hd.declination));
        CHECK(rm_sky_parallactic_angle(0.5, 0.2, 0.9, &angle, NULL) == 0 && isfinite(angle));
        CHECK(rm_sky_precess_equatorial(1.0, 0.1, 2451545.0, 2460000.5, &eq, NULL) == 0);
        CHECK(isfinite(eq.right_ascension) && isfinite(eq.declination));
        CHECK(rm_sky_equatorial_to_galactic(1.0, 0.1, &ga, NULL) == 0);
        CHECK(isfinite(ga.longitude) && isfinite(ga.latitude));
        CHECK(rm_sky_galactic_to_equatorial(1.0, 0.1, &eq, NULL) == 0);
        CHECK(isfinite(eq.right_ascension) && isfinite(eq.declination));
    }
}
static void bodies(void) {
    rm_sky_equatorial eq = {0};
    rm_sky_sun_position_values sun = {0}; rm_sky_moon_position_values moon = {0};
    rm_sky_observer_position observer = {0}; rm_sky_moon_illumination_values light = {0};
    rm_sky_moon_quarter quarter = {0};
    CHECK(rm_sky_sun_position(2451545.0, &sun, NULL) == 0);
    CHECK(isfinite(sun.true_longitude) && isfinite(sun.apparent_longitude) && isfinite(sun.distance));
    CHECK(isfinite(sun.right_ascension) && isfinite(sun.declination));
    CHECK(rm_sky_moon_position(2451545.0, &moon, NULL) == 0);
    CHECK(isfinite(moon.longitude) && isfinite(moon.latitude) && isfinite(moon.distance));
    CHECK(isfinite(moon.parallax) && isfinite(moon.apparent_longitude));
    CHECK(isfinite(moon.right_ascension) && isfinite(moon.declination));
    CHECK(rm_sky_geocentric_observer(0.9, 100.0, &observer, NULL) == 0);
    CHECK(isfinite(observer.rho_sin) && isfinite(observer.rho_cos));
    CHECK(rm_sky_topocentric_equatorial(1.0, 0.2, 384400.0, 0.9, 100.0, 2.0, &eq, NULL) == 0);
    CHECK(isfinite(eq.right_ascension) && isfinite(eq.declination));
    SCALAR(rm_sky_refraction_from_apparent, 0.1, 1010.0, 10.0);
    SCALAR(rm_sky_refraction_from_true, 0.1, 1010.0, 10.0);
    SCALAR(rm_sky_phase_angle, 1.5, 1.496e8, 384400.0);
    SCALAR(rm_sky_illuminated_fraction, 1.0); SCALAR(rm_sky_bright_limb_angle, 1.0, 0.2, 2.0, -0.1);
    CHECK(rm_sky_moon_illumination(2451545.0, &light, NULL) == 0);
    CHECK(isfinite(light.elongation) && isfinite(light.phase_angle) && isfinite(light.illuminated_fraction));
    CHECK(rm_sky_next_moon_quarter(2451545.0, &quarter, NULL) == 0);
    CHECK(quarter.quarter >= 0 && quarter.quarter <= 3 && isfinite(quarter.jd_tt));
}
static int32_t fixed_body(void *ctx, double jd_tt, rm_sky_body_state *out) {
    (void)jd_tt; *out = *(rm_sky_body_state *)ctx; return 0;
}
static int32_t failing_body(void *ctx, double jd_tt, rm_sky_body_state *out) {
    (void)ctx; (void)jd_tt; (void)out; return 1;
}
static void event_value(double value, int32_t has) {
    CHECK(has == 0 || has == 1); CHECK(has == 1 ? isfinite(value) : isnan(value));
}
static void events(void) {
    rm_sky_day_events ev = {0}; rm_sky_body_state body = {0.0, 1.4, 0.0}; int32_t kind;
    CHECK(rm_sky_sun_rise_set(2460000.5, 69.0, 0.8985, 0.0, &ev, NULL) == 0);
    event_value(ev.rise, ev.has_rise); event_value(ev.transit, ev.has_transit); event_value(ev.set, ev.has_set);
    CHECK(rm_sky_moon_rise_set(2460000.5, 69.0, 0.8985, 0.0, &ev, NULL) == 0);
    event_value(ev.rise, ev.has_rise); event_value(ev.transit, ev.has_transit); event_value(ev.set, ev.has_set);
    for (kind = 0; kind <= 2; ++kind) {
        CHECK(rm_sky_twilight(2460000.5, 69.0, 0.8985, 0.0, kind, &ev, NULL) == 0);
        event_value(ev.rise, ev.has_rise); event_value(ev.transit, ev.has_transit); event_value(ev.set, ev.has_set);
    }
    CHECK(rm_sky_rise_transit_set(2460000.5, 69.0, 1.0, 0.0, fixed_body, &body, &ev, NULL) == 0);
    CHECK(ev.has_rise == 0 && ev.has_set == 0 && isnan(ev.rise) && isnan(ev.set));
    CHECK(ev.has_transit == 1 && isfinite(ev.transit));
    CHECK(rm_sky_rise_transit_set(2460000.5, 69.0, 1.0, 0.0, failing_body, NULL, &ev, NULL) == 1281);
    CHECK(rm_sky_twilight(2460000.5, 69.0, 0.8985, 0.0, 3, &ev, NULL) == 1281);
}
static void part3(void) {
    double d = 0.0;
    rm_sky_horizontal hz = {0.0, 0.0}; double umbra = 0.0; double penumbra = 0.0; rm_sky_moon_apsis ap = {0, 0.0, 0.0};
    rm_sky_moon_node nd = {0, 0.0}; rm_sky_lunar_eclipse le = {0, 0.0, 0.0, 0.0, 0.0};
    rm_sky_solar_eclipse se = {0, 0.0, 0.0};
    CHECK(rm_sky_sun_horizontal(2460000.5, 69.0, 0.8985, 0.0, &hz, NULL) == 0 && isfinite(hz.azimuth));
    CHECK(rm_sky_next_moon_apsis(2451545.0, &ap, NULL) == 0 && (ap.perigee == 0 || ap.perigee == 1) && isfinite(ap.distance));
    CHECK(rm_sky_next_moon_node(2451545.0, &nd, NULL) == 0 && (nd.ascending == 0 || nd.ascending == 1) && isfinite(nd.jd_tt));
    CHECK(rm_sky_lunar_shadow_radii(2451545.0, &umbra, &penumbra, NULL) == 0 && umbra > 0.0 && penumbra > umbra);
    CHECK(rm_sky_next_lunar_eclipse(2451545.0, &le, NULL) == 0 && le.kind >= 0 && le.kind <= 2 && isfinite(le.jd_tt));
    CHECK(rm_sky_next_solar_eclipse(2451545.0, &se, NULL) == 0 && se.kind >= 0 && se.kind <= 2 && isfinite(se.jd_tt));
    CHECK(rm_sky_next_solar_longitude(2451545.0, 1.0, &d, NULL) == 0 && d > 2451545.0);
    CHECK(rm_sky_equinox_solstice(2024, 0, &d, NULL) == 0 && isfinite(d));
    CHECK(rm_sky_equinox_solstice(2024, 4, &d, NULL) == 513);
}
static void added_time_moon_sun(void) {
    uint32_t n = 0; uint32_t month = 0; uint32_t day = 0;
    double v = NAN; rm_sky_equatorial eq = {0}; rm_sky_horizontal hz = {0};
    CHECK(rm_sky_day_of_week(2440587.5, &n, NULL) == 0); CHECK(n == 4);
    CHECK(rm_sky_day_of_week(NAN, &n, NULL) == 257);
    CHECK(rm_sky_day_of_year(2000, 12, 31, &n, NULL) == 0); CHECK(n == 366);
    CHECK(rm_sky_day_of_year(2000, 13, 31, &n, NULL) == 513);
    CHECK(rm_sky_gregorian_easter(2024, &month, &day, NULL) == 0); CHECK(month == 3 && day == 31);
    CHECK(rm_sky_gregorian_easter(1582, &month, &day, NULL) == 257);
    CHECK(rm_sky_jd_from_unix(0.0, &v, NULL) == 0); CHECK(v == 0x1.29ec5c0000000p+21);
    CHECK(rm_sky_jd_from_unix(NAN, &v, NULL) == 257);
    CHECK(rm_sky_unix_from_jd(2440587.5, &v, NULL) == 0); CHECK(v == 0x0.0p+0);
    CHECK(rm_sky_unix_from_jd(NAN, &v, NULL) == 257);
    CHECK(rm_sky_equation_of_time(2451545.0, &v, NULL) == 0); CHECK(v == -0x1.d7ef273ca6a00p-7);
    CHECK(rm_sky_equation_of_time(NAN, &v, NULL) == 257);
    CHECK(rm_sky_sun_hour_angle(2451545.0, 64.0, 0.0, &v, NULL) == 0); CHECK(v == 0x1.913378c98036bp+2);
    CHECK(rm_sky_sun_hour_angle(2451545.0, 64.0, NAN, &v, NULL) == 769);
    CHECK(rm_sky_moon_topocentric(2451545.0, 64.0, 0.5, 0.0, 0.0, &eq, NULL) == 0);
    CHECK(eq.right_ascension == 0x1.ef69acb5daceap+1 && eq.declination == -0x1.97be70e65ee64p-3);
    CHECK(rm_sky_moon_topocentric(2451545.0, 64.0, 0.5, 0.0, NAN, &eq, NULL) == 1281);
    CHECK(rm_sky_moon_horizontal(2451545.0, 64.0, 0.5, 0.0, 0.0, &hz, NULL) == 0);
    CHECK(hz.azimuth == 0x1.0ffbe8e4d1adap+2 && hz.altitude == 0x1.7075b93b38664p-2);
    CHECK(rm_sky_moon_horizontal(2451545.0, 64.0, 0.5, 0.0, NAN, &hz, NULL) == 1281);
}
static void added_sun_phases_seasons(void) {
    rm_sky_horizontal hz = {0}; rm_sky_moon_apsis apsis = {0}; rm_sky_moon_node node = {0};
    rm_sky_lunar_eclipse lunar = {0}; rm_sky_solar_eclipse solar = {0};
    double v = NAN; double u = NAN; double p = NAN;
    CHECK(rm_sky_sun_horizontal(2451545.0, 64.0, 0.5, 0.0, &hz, NULL) == 0); CHECK(hz.azimuth == 0x1.8ff58b1ec0e40p+1);
    CHECK(rm_sky_sun_horizontal(NAN, 64.0, 0.5, 0.0, &hz, NULL) == 257);
    CHECK(rm_sky_next_moon_apsis(2451545.0, &apsis, NULL) == 0); CHECK(apsis.jd_tt == 0x1.2b42e022b7959p+21);
    CHECK(rm_sky_next_moon_apsis(NAN, &apsis, NULL) == 257);
    CHECK(rm_sky_next_moon_node(2451545.0, &node, NULL) == 0); CHECK(node.jd_tt == 0x1.2b42fe1011ccfp+21);
    CHECK(rm_sky_next_moon_node(NAN, &node, NULL) == 257);
    CHECK(rm_sky_next_lunar_eclipse(2451545.0, &lunar, NULL) == 0); CHECK(lunar.jd_tt == 0x1.2b4365953e488p+21);
    CHECK(rm_sky_next_lunar_eclipse(NAN, &lunar, NULL) == 257);
    CHECK(rm_sky_next_solar_eclipse(2451545.0, &solar, NULL) == 0); CHECK(solar.jd_tt == 0x1.2b43e04842c60p+21);
    CHECK(rm_sky_next_solar_eclipse(NAN, &solar, NULL) == 257);
    CHECK(rm_sky_next_solar_longitude(2451545.0, 0.0, &v, NULL) == 0); CHECK(v == 0x1.2b453e827ca97p+21);
    CHECK(rm_sky_next_solar_longitude(NAN, 0.0, &v, NULL) == 257);
    CHECK(rm_sky_equinox_solstice(2000, 0, &v, NULL) == 0); CHECK(v == 0x1.2b453e827ca97p+21);
    CHECK(rm_sky_equinox_solstice(2000, 4, &v, NULL) == 513);
    CHECK(rm_sky_lunar_shadow_radii(2451545.0, &u, &p, NULL) == 0);
    CHECK(u == 0x1.750abc725dc85p-7 && p == 0x1.58a8f4a012644p-6);
    CHECK(rm_sky_lunar_shadow_radii(NAN, &u, &p, NULL) == 257);
}
int main(void) {
    added_sun_phases_seasons();
    added_time_moon_sun();
    error_details();
    layouts(); positions(); bodies(); events(); part3();
    const char *const names[] = {"ok", "invalid_input", "no_value", "no_convergence", "null_pointer", "panic", "unknown_error"};
    double marker = 123.456; int32_t code;
    CHECK(rm_sky_julian_day(2000, 13, 1.0, &marker, NULL) == 513); CHECK(marker == 123.456);
    CHECK(rm_sky_error_kind(513) == 1 && 513 / 256 - 1 == 1);
    CHECK(strcmp(rm_sky_error_kind_name(513), "invalid_input") == 0);
    CHECK(rm_sky_mean_obliquity(2451545.0, NULL, NULL) == 516);
    for (code = 0; code <= 6; ++code) { CHECK(strcmp(rm_sky_error_kind_name(code), names[code]) == 0); }
    CHECK(strcmp(rm_sky_error_kind_name(99), "unknown") == 0); CHECK(rm_sky_version()[0] != '\0');
    (void)printf("%u checks\n", checks); return failed;
}
