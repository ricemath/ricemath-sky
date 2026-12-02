#include "ricemath_sky.h"
#include <stdio.h>

static void event(const char *name, int32_t present, double jd) {
    if (present != 0) { (void)printf("%s %.9f\n", name, jd); }
    else { (void)printf("%s none\n", name); }
}

int main(void) {
    double jd = 0.0;
    double delta = 0.0;
    double tt = 0.0;
    const double latitude = 51.48 * (3.141592653589793 / 180.0);
    rm_sky_sun_position_values sun = {0};
    rm_sky_day_events events = {0};
    rm_sky_moon_quarter quarter = {0};
    rm_sky_error_detail detail = {0};
    int32_t code;
    if (rm_sky_julian_day(2024, 6, 21.0, &jd, NULL) != 0) { return 1; }
    (void)printf("julian_day %.9f\n", jd);
    if (rm_sky_delta_t(2024.5, &delta, NULL) != 0) { return 1; }
    (void)printf("delta_t %.9f\n", delta);
    if (rm_sky_tt_from_ut1(jd, delta, &tt, NULL) != 0) { return 1; }
    (void)printf("tt_from_ut1 %.9f\n", tt);
    if (rm_sky_sun_position(tt, &sun, NULL) != 0) { return 1; }
    (void)printf("sun_position %.15g %.15g %.15g\n",
                 sun.right_ascension, sun.declination, sun.distance);
    if (rm_sky_sun_rise_set(jd, delta, latitude, 0.0, &events, NULL) != 0) { return 1; }
    event("sun_rise", events.has_rise, events.rise);
    event("sun_transit", events.has_transit, events.transit);
    event("sun_set", events.has_set, events.set);
    if (rm_sky_twilight(jd, delta, latitude, 0.0, RM_SKY_TWILIGHT_ASTRONOMICAL,
                        &events, NULL) != 0) { return 1; }
    event("twilight_rise", events.has_rise, events.rise);
    event("twilight_transit", events.has_transit, events.transit);
    event("twilight_set", events.has_set, events.set);
    if (rm_sky_next_moon_quarter(tt, &quarter, NULL) != 0) { return 1; }
    (void)printf("next_moon_quarter %d %.9f\n", (int)quarter.quarter, quarter.jd_tt);
    code = rm_sky_julian_day(2024, 13, 1.0, &jd, &detail);
    (void)printf("error %d %d %s %d %s\n", (int)code,
                 (int)rm_sky_error_kind(code), rm_sky_error_kind_name(code),
                 (int)code / 256 - 1, detail.field);
    return 0;
}
