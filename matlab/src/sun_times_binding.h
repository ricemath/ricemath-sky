/* Calendar-day Sun times adapter. Copyright (c) 2026 Kevin J. Rice */
static int32_t call_sun_times(const double *a, double *v, rm_sky_error_detail *d, void *ctx)
{
    (void)ctx;
    for (int i = 0; i < 3; ++i) {
        if (!isfinite(a[i]) || a[i] < INT32_MIN || a[i] > INT32_MAX || trunc(a[i]) != a[i]) {
            mexErrMsgIdAndTxt("ricemath:sky:invalid_input", "Date arguments must be finite 32-bit integers");
        }
    }
    rm_sky_sun_times_values out = {0};
    const int32_t code = rm_sky_sun_times((int32_t)a[0], (int32_t)a[1], (int32_t)a[2], a[3], a[4], a[5], &out, d);
    if (code == 0) {
        v[0] = out.sunrise;
        v[1] = out.noon;
        v[2] = out.sunset;
        v[3] = out.civil_dawn;
        v[4] = out.civil_dusk;
        v[5] = out.nautical_dawn;
        v[6] = out.nautical_dusk;
        v[7] = out.astronomical_dawn;
        v[8] = out.astronomical_dusk;
        v[9] = out.has_sunrise;
        v[10] = out.has_noon;
        v[11] = out.has_sunset;
        v[12] = out.has_civil_dawn;
        v[13] = out.has_civil_dusk;
        v[14] = out.has_nautical_dawn;
        v[15] = out.has_nautical_dusk;
        v[16] = out.has_astronomical_dawn;
        v[17] = out.has_astronomical_dusk;
        v[18] = out.day_length;
        v[19] = out.kind;
        v[20] = out.delta_t;
    }
    return code;
}

static const struct binding sun_times_binding = {
    "sun_times", 6, 21,
    {"sunrise", "noon", "sunset", "civil_dawn", "civil_dusk", "nautical_dawn", "nautical_dusk", "astronomical_dawn", "astronomical_dusk", "has_sunrise", "has_noon", "has_sunset", "has_civil_dawn", "has_civil_dusk", "has_nautical_dawn", "has_nautical_dusk", "has_astronomical_dawn", "has_astronomical_dusk", "day_length", "kind", "delta_t"},
    call_sun_times, 0, 0
};
