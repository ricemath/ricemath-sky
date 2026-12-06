/* The UDF rows: X(c function, id, shape, output type, argument names, help).
 * Shapes: S1 = one double, S3 = three doubles. Excel name SKY.<id>, procedure xll_<c function>.
 * Included more than once with a different X. */
#ifndef XLL_SHAPES
#define XLL_SHAPES
#define XLL_NARGS_S1 1U
#define XLL_NARGS_S3 3U
#define XLL_TYPES_S1 "QB$"
#define XLL_TYPES_S3 "QBBB$"
#endif
#ifdef X
X(mean_obliquity, MEAN_OBLIQUITY, S1, double, "jd_tt",
  "Mean obliquity of the ecliptic in radians. jd_tt: TT Julian day.")
X(nutation, NUTATION, S1, rm_sky_nutation_values, "jd_tt",
  "Nutation as one row: longitude, obliquity, both in radians. jd_tt: TT Julian day.")
X(ecliptic_to_equatorial, ECLIPTIC_TO_EQUATORIAL, S3, rm_sky_equatorial,
  "longitude,latitude,obliquity",
  "One row: right ascension, declination in radians. Inputs in radians.")
X(equatorial_to_ecliptic, EQUATORIAL_TO_ECLIPTIC, S3, rm_sky_ecliptic,
  "right_ascension,declination,obliquity",
  "One row: longitude, latitude in radians. Inputs in radians.")
#endif
