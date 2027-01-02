/* XB(c function, id, number of input ranges, scalar function, arguments, help); included with different XB macros. */
#ifndef XLL_BATCH_TYPES
#define XLL_BATCH_TYPES
#define XLL_TYPES_B1 "QQ$"
#define XLL_TYPES_B2 "QQQ$"
#endif
#ifdef XB
XB(mean_obliquity_batch, MEAN_OBLIQUITY_BATCH, 1, mean_obliquity, "jd_tt", "Range in, rows out: obliquity in radians, index of the first invalid input or -1, its error code or 0. jd_tt: TT Julian days.")
XB(greenwich_mean_sidereal_time_batch, GREENWICH_MEAN_SIDEREAL_TIME_BATCH, 1, greenwich_mean_sidereal_time, "jd_ut1", "Range in, rows out: sidereal time in radians, index of the first invalid input or -1, its error code or 0. jd_ut1: UT1 Julian days.")
XB(illuminated_fraction_batch, ILLUMINATED_FRACTION_BATCH, 1, illuminated_fraction, "phase_angle", "Range in, rows out: illuminated fraction, index of the first invalid input or -1, its error code or 0. phase_angle: radians.")
XB(tt_from_ut1_batch, TT_FROM_UT1_BATCH, 2, tt_from_ut1, "jd_ut1,delta_t", "Ranges in, rows out: TT Julian day, index of the first invalid input or -1, its error code or 0. delta_t: seconds; equal lengths.")
XB(ut1_from_tt_batch, UT1_FROM_TT_BATCH, 2, ut1_from_tt, "jd_tt,delta_t", "Ranges in, rows out: UT1 Julian day, index of the first invalid input or -1, its error code or 0. delta_t: seconds; equal lengths.")
#endif
