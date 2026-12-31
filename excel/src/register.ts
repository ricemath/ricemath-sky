import { load } from "../../wasm/js/sky.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import type { ExcelErrorCode } from "./engine.ts";
import * as functions from "./functions.ts";

declare const Office: { onReady(callback?: () => void): Promise<unknown> };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message?: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

const codes = (): Record<ExcelErrorCode, string> => ({
  "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
  "#N/A": CustomFunctions.ErrorCode.notAvailable,
  "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
});

// One map: custom function id -> implementation. The test keeps it equal to functions.json.
const associations: Record<string, (...args: never[]) => unknown> = {
  CONSTELLATION_AT: functions.constellation_at,
  CONSTELLATION_AT_B1875: functions.constellation_at_b1875,
  MEAN_OBLIQUITY: functions.mean_obliquity,
  NUTATION: functions.nutation,
  ECLIPTIC_TO_EQUATORIAL: functions.ecliptic_to_equatorial,
  EQUATORIAL_TO_ECLIPTIC: functions.equatorial_to_ecliptic,
  EQUATORIAL_TO_HORIZONTAL: functions.equatorial_to_horizontal,
  HORIZONTAL_TO_EQUATORIAL: functions.horizontal_to_equatorial,
  PARALLACTIC_ANGLE: functions.parallactic_angle,
  GREENWICH_MEAN_SIDEREAL_TIME: functions.greenwich_mean_sidereal_time,
  GREENWICH_APPARENT_SIDEREAL_TIME: functions.greenwich_apparent_sidereal_time,
  ANGULAR_SEPARATION: functions.angular_separation,
  PRECESS_EQUATORIAL: functions.precess_equatorial,
  EQUATORIAL_TO_GALACTIC: functions.equatorial_to_galactic,
  GALACTIC_TO_EQUATORIAL: functions.galactic_to_equatorial,
  PHASE_ANGLE: functions.phase_angle,
  ILLUMINATED_FRACTION: functions.illuminated_fraction,
  BRIGHT_LIMB_ANGLE: functions.bright_limb_angle,
  GEOCENTRIC_OBSERVER: functions.geocentric_observer,
  TOPOCENTRIC_EQUATORIAL: functions.topocentric_equatorial,
  REFRACTION_FROM_APPARENT: functions.refraction_from_apparent,
  REFRACTION_FROM_TRUE: functions.refraction_from_true,
  JULIAN_DAY: functions.julian_day,
  CALENDAR_DATE: functions.calendar_date,
  DELTA_T: functions.delta_t,
  TT_FROM_UT1: functions.tt_from_ut1,
  UT1_FROM_TT: functions.ut1_from_tt,
  DAY_OF_WEEK: functions.day_of_week,
  DAY_OF_YEAR: functions.day_of_year,
  GREGORIAN_EASTER: functions.gregorian_easter,
  JD_FROM_UNIX: functions.jd_from_unix,
  UNIX_FROM_JD: functions.unix_from_jd,
  MOON_POSITION: functions.moon_position,
  MOON_TOPOCENTRIC: functions.moon_topocentric,
  MOON_HORIZONTAL: functions.moon_horizontal,
  MOON_RISE_SET: functions.moon_rise_set,
  SUN_POSITION: functions.sun_position,
  EQUATION_OF_TIME: functions.equation_of_time,
  SUN_HOUR_ANGLE: functions.sun_hour_angle,
  SUN_HORIZONTAL: functions.sun_horizontal,
  MOON_ILLUMINATION: functions.moon_illumination,
  NEXT_MOON_QUARTER: functions.next_moon_quarter,
  NEXT_MOON_APSIS: functions.next_moon_apsis,
  NEXT_APSIS_KEPLER: functions.next_apsis_kepler,
  NEXT_MOON_NODE: functions.next_moon_node,
  LUNAR_SHADOW_RADII: functions.lunar_shadow_radii,
  NEXT_LUNAR_ECLIPSE: functions.next_lunar_eclipse,
  NEXT_SOLAR_ECLIPSE: functions.next_solar_eclipse,
  LOCAL_SOLAR_ECLIPSE: functions.local_solar_eclipse,
  SUN_TIMES: functions.sun_times,
  SUN_RISE_SET: functions.sun_rise_set,
  TWILIGHT: functions.twilight,
  NEXT_SOLAR_LONGITUDE: functions.next_solar_longitude,
  EQUINOX_SOLSTICE: functions.equinox_solstice,
  JULIAN_DAY_U: functions.julian_day_u,
  DELTA_T_U: functions.delta_t_u,
  TT_FROM_UT1_U: functions.tt_from_ut1_u,
  UT1_FROM_TT_U: functions.ut1_from_tt_u,
  JD_FROM_UNIX_U: functions.jd_from_unix_u,
  UNIX_FROM_JD_U: functions.unix_from_jd_u,
  MEAN_OBLIQUITY_U: functions.mean_obliquity_u,
  NUTATION_U: functions.nutation_u,
  ECLIPTIC_TO_EQUATORIAL_U: functions.ecliptic_to_equatorial_u,
  EQUATORIAL_TO_HORIZONTAL_U: functions.equatorial_to_horizontal_u,
  HORIZONTAL_TO_EQUATORIAL_U: functions.horizontal_to_equatorial_u,
  PARALLACTIC_ANGLE_U: functions.parallactic_angle_u,
  GREENWICH_MEAN_SIDEREAL_TIME_U: functions.greenwich_mean_sidereal_time_u,
  GREENWICH_APPARENT_SIDEREAL_TIME_U: functions.greenwich_apparent_sidereal_time_u,
  ANGULAR_SEPARATION_U: functions.angular_separation_u,
  PRECESS_EQUATORIAL_U: functions.precess_equatorial_u,
  EQUATORIAL_TO_ECLIPTIC_U: functions.equatorial_to_ecliptic_u,
  EQUATORIAL_TO_GALACTIC_U: functions.equatorial_to_galactic_u,
  GALACTIC_TO_EQUATORIAL_U: functions.galactic_to_equatorial_u,
  SUN_POSITION_U: functions.sun_position_u,
  EQUATION_OF_TIME_U: functions.equation_of_time_u,
  SUN_HOUR_ANGLE_U: functions.sun_hour_angle_u,
  SUN_HORIZONTAL_U: functions.sun_horizontal_u,
  MOON_POSITION_U: functions.moon_position_u,
  MOON_TOPOCENTRIC_U: functions.moon_topocentric_u,
  MOON_HORIZONTAL_U: functions.moon_horizontal_u,
  GEOCENTRIC_OBSERVER_U: functions.geocentric_observer_u,
  TOPOCENTRIC_EQUATORIAL_U: functions.topocentric_equatorial_u,
  REFRACTION_FROM_APPARENT_U: functions.refraction_from_apparent_u,
  REFRACTION_FROM_TRUE_U: functions.refraction_from_true_u,
  PHASE_ANGLE_U: functions.phase_angle_u,
  ILLUMINATED_FRACTION_U: functions.illuminated_fraction_u,
  BRIGHT_LIMB_ANGLE_U: functions.bright_limb_angle_u,
  MOON_ILLUMINATION_U: functions.moon_illumination_u,
  LUNAR_SHADOW_RADII_U: functions.lunar_shadow_radii_u,
  NEXT_SOLAR_LONGITUDE_U: functions.next_solar_longitude_u,
  NEXT_MOON_QUARTER_U: functions.next_moon_quarter_u,
  NEXT_MOON_APSIS_U: functions.next_moon_apsis_u,
  NEXT_MOON_NODE_U: functions.next_moon_node_u,
  NEXT_LUNAR_ECLIPSE_U: functions.next_lunar_eclipse_u,
  NEXT_SOLAR_ECLIPSE_U: functions.next_solar_eclipse_u,
  NEXT_APSIS_KEPLER_U: functions.next_apsis_kepler_u,
};

await Office.onReady();
const response = await fetch("ricemath_sky_wasm.wasm");
setEngine(await load(await response.arrayBuffer()));
setErrorFactory((code, message) => new CustomFunctions.Error(codes()[code], message));
for (const [id, fn] of Object.entries(associations)) CustomFunctions.associate(id, fn);
