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
  SUN_RISE_SET: functions.sun_rise_set,
  TWILIGHT: functions.twilight,
  NEXT_SOLAR_LONGITUDE: functions.next_solar_longitude,
  EQUINOX_SOLSTICE: functions.equinox_solstice,
};

await Office.onReady();
const response = await fetch("ricemath_sky_wasm.wasm");
setEngine(await load(await response.arrayBuffer()));
setErrorFactory((code, message) => new CustomFunctions.Error(codes()[code], message));
for (const [id, fn] of Object.entries(associations)) CustomFunctions.associate(id, fn);
