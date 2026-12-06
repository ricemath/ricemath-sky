import { call, engine } from "./engine.ts";

/**
 * Return the mean obliquity of the ecliptic.
 * @customfunction MEAN_OBLIQUITY
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns Mean obliquity in radians.
 */
export function mean_obliquity(jd_tt: number): number {
  return call(() => engine().f64.mean_obliquity(jd_tt));
}

/**
 * Return the nutation in longitude and obliquity.
 * @customfunction NUTATION
 * @param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).
 * @returns One row [longitude, obliquity], both corrections in radians.
 */
export function nutation(jd_tt: number): number[][] {
  return call(() => {
    const result = engine().f64.nutation(jd_tt);
    return [[result.longitude, result.obliquity]];
  });
}

/**
 * Rotate an ecliptic direction into equatorial coordinates.
 * @customfunction ECLIPTIC_TO_EQUATORIAL
 * @param longitude Ecliptic longitude in radians, finite.
 * @param latitude Ecliptic latitude in radians, finite and in [-pi/2, pi/2].
 * @param obliquity Obliquity in radians, finite and in [-pi/2, pi/2].
 * @returns One row [right_ascension, declination] in radians; right ascension in [0, 2 pi), declination in [-pi/2, pi/2].
 */
export function ecliptic_to_equatorial(
  longitude: number,
  latitude: number,
  obliquity: number,
): number[][] {
  return call(() => {
    const result = engine().f64.ecliptic_to_equatorial(longitude, latitude, obliquity);
    return [[result.right_ascension, result.declination]];
  });
}

/**
 * Rotate an equatorial direction into ecliptic coordinates.
 * @customfunction EQUATORIAL_TO_ECLIPTIC
 * @param right_ascension Right ascension in radians, finite.
 * @param declination Declination in radians, finite and in [-pi/2, pi/2].
 * @param obliquity Obliquity in radians, finite and in [-pi/2, pi/2].
 * @returns One row [longitude, latitude] in radians; longitude in [0, 2 pi), latitude in [-pi/2, pi/2].
 */
export function equatorial_to_ecliptic(
  right_ascension: number,
  declination: number,
  obliquity: number,
): number[][] {
  return call(() => {
    const result = engine().f64.equatorial_to_ecliptic(right_ascension, declination, obliquity);
    return [[result.longitude, result.latitude]];
  });
}
