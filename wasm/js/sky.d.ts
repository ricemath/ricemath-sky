/** Angles are radians; Julian days carry their time scale in the name. */
import type { F64NumberForms, SkyNumberForms } from './number-forms.d.ts';
export type { Ratio, RatioInput, SunTimesRatioInput } from './number-forms.d.ts';
export interface Equatorial { rightAscension: number; declination: number; }
export interface Horizontal { azimuth: number; altitude: number; }
export interface DayEvents { rise: number | null; transit: number | null; set: number | null; }
export interface BodyState extends Equatorial { standardAltitude: number; }
export interface CalendarDate { year: number; month: number; day: number; }
export interface Nutation { longitude: number; obliquity: number; }
export interface SunPosition extends Equatorial { trueLongitude: number; apparentLongitude: number; distance: number; }
export interface MoonPosition extends Equatorial { longitude: number; latitude: number; distance: number; parallax: number; apparentLongitude: number; }
export interface ObserverPosition { rhoSin: number; rhoCos: number; }
export interface MoonIllumination { elongation: number; phaseAngle: number; illuminatedFraction: number; }
export interface SkyPosition extends Equatorial { distance: number; }
/** `apsis`: 0 perihelion, 1 aphelion. */
/** One boundary row in the B1875.0 frame: radians and a label of three ASCII characters. */
export interface ConstellationBoundary { raLow: number; raHigh: number; decLow: number; abbreviation: string; }
export interface ApsisEvent { jdTt: number; distance: number; }
export interface PlanetTransit { exteriorIngress: number; interior: { ingress: number; egress: number } | null; greatest: number; exteriorEgress: number; minSeparation: number; }
export interface LocalContact { jdTt: number; sunAltitude: number; }
export interface LocalSolarEclipse { kind: 'partial' | 'annular' | 'total'; maximum: LocalContact; magnitude: number; moonSunRatio: number; firstContact: LocalContact; secondContact: LocalContact | null; thirdContact: LocalContact | null; fourthContact: LocalContact; }
export interface MoonQuarter { quarter: number; jdTt: number; }
/** A measured input: a value with its standard deviation. */
export interface Measurement { value: number; stdDev: number; }
/** One measured output: the gradient holds d output / d input for each real input, in argument order. */
export interface MeasuredValue { value: number; stdDev: number; gradient: number[]; }
/** A near_limit warning, naming the affected input. */
export interface MeasuredWarning { kind: 'near_limit'; input: string; output: string | null; message: string; }
/** Result of a measured call with one output. */
export type MeasuredSingle = MeasuredValue & { warnings: MeasuredWarning[] };
/** Result of a measured call with named outputs; an unavailable output is null with its reason in `unavailable`. */
export type MeasuredFields<T> = { [K in keyof T]: MeasuredValue | null } & { warnings: MeasuredWarning[]; unavailable: Record<string, string> };
/** The module's public ABI. Addresses are byte offsets into memory. */
export type WasmExports = WebAssembly.Exports & {
  memory: WebAssembly.Memory;
  rm_sky_wasm_args(count: number): number;
  rm_sky_wasm_call(functionNumber: number): number;
  rm_sky_wasm_result_ptr(): number;
  rm_sky_wasm_result_len(): number;
  rm_sky_wasm_detail_ptr(): number;
  rm_sky_wasm_function_count(): number;
  rm_sky_wasm_function_name(functionNumber: number): number;
  rm_sky_wasm_kind_name(code: number): number;
  rm_sky_wasm_batch_call(functionNumber: number, rows: number): number;
  rm_sky_wasm_batch_count(): number;
  rm_sky_wasm_batch_name(functionNumber: number): number;
  rm_sky_wasm_call_u(functionNumber: number): number;
  rm_sky_wasm_u_function_count(): number;
  rm_sky_wasm_u_function_name(functionNumber: number): number;
  rm_sky_wasm_version(): number;
};
export const KIND: Readonly<{ OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NO_CONVERGENCE: 3; NULL_POINTER: 4; PANIC: 5; UNKNOWN_ERROR: 6; BAD_CALL: 100 }>;
export const QUARTER: Readonly<{ NEW: 0; FIRST_QUARTER: 1; FULL: 2; LAST_QUARTER: 3 }>;
export const TWILIGHT: Readonly<{ CIVIL: 0; NAUTICAL: 1; ASTRONOMICAL: 2 }>;
export class SkyError extends Error {
  constructor(code: number, kindName: string, field?: string, reason?: string);
  code: number;
  kind: number;
  kindName: string;
  position: number;
  field: string;
  reason: string;
  cause?: unknown;
}
/** With no argument, loads `sky.wasm` packaged next to `sky.js`. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Sky>;
/** The inputs of `sunTimes`. */
export interface SunTimesInput {
  year: number;
  month: number;
  day: number;
  utcOffsetHours: number;
  latitudeDeg: number;
  longitudeDeg: number;
}

/** The result of `sunTimes`: local hours, null when the time does not happen; dayLength in hours; deltaT in seconds. */
export interface SunTimes {
  sunrise: number | null;
  noon: number | null;
  sunset: number | null;
  civilDawn: number | null;
  civilDusk: number | null;
  nauticalDawn: number | null;
  nauticalDusk: number | null;
  astronomicalDawn: number | null;
  astronomicalDusk: number | null;
  dayLength: number;
  kind: 'normal' | 'polarDay' | 'polarNight';
  deltaT: number;
}

/** Result of a table call: one value per row, NaN for an invalid row; `error` holds the first invalid row. */
export interface BatchResult { values: Float64Array; error: { index: number; error: SkyError } | null; }
/** Table calls: arrays in, array out, run by the C batch function. */
export interface Batch {
  /** Mean obliquity in radians for TT Julian days; each day finite and within 365250 days of J2000.0. Example: `mean_obliquity_batch([2451545]) gives 0.40909...`. */
  mean_obliquity_batch(jdTt: ArrayLike<number>): BatchResult;
  /** Greenwich mean sidereal time in radians for UT1 Julian days; each day finite and within 365250 days of J2000.0. Example: `greenwich_mean_sidereal_time_batch([2451545])`. */
  greenwich_mean_sidereal_time_batch(jdUt1: ArrayLike<number>): BatchResult;
  /** Illuminated fraction for phase angles in radians; each angle finite and in [0, pi]. Example: `illuminated_fraction_batch([0]) gives 1`. */
  illuminated_fraction_batch(phaseAngle: ArrayLike<number>): BatchResult;
  /** TT Julian days from UT1 Julian days and delta T in seconds; each value finite. Example: `tt_from_ut1_batch([2451545], [64])`. */
  tt_from_ut1_batch(jdUt1: ArrayLike<number>, deltaT: ArrayLike<number>): BatchResult;
  /** UT1 Julian days from TT Julian days and delta T in seconds; each value finite. Example: `ut1_from_tt_batch([2451545], [64])`. */
  ut1_from_tt_batch(jdTt: ArrayLike<number>, deltaT: ArrayLike<number>): BatchResult;
}
export interface Sky {
  f64: F64;
  batch: Batch;
  version: string;
  exports: WasmExports;
  functionNames: readonly string[];
  call(name: string, args: number[]): Float64Array;
  calendarDate(jd: number): CalendarDate;
  deltaT(year: number): number;
  deltaT(year: number | Measurement): MeasuredSingle;
  ttFromUt1(jdUt1: number, deltaT: number): number;
  ttFromUt1(jdUt1: number | Measurement, deltaT: number | Measurement): MeasuredSingle;
  ut1FromTt(jdTt: number, deltaT: number): number;
  ut1FromTt(jdTt: number | Measurement, deltaT: number | Measurement): MeasuredSingle;
  meanObliquity(jdTt: number): number;
  meanObliquity(jdTt: number | Measurement): MeasuredSingle;
  nutation(jdTt: number): Nutation;
  nutation(jdTt: number | Measurement): MeasuredFields<Nutation>;
  eclipticToEquatorial(longitude: number, latitude: number, obliquity: number): Equatorial;
  eclipticToEquatorial(longitude: number | Measurement, latitude: number | Measurement, obliquity: number | Measurement): MeasuredFields<Equatorial>;
  equatorialToHorizontal(hourAngle: number, declination: number, latitude: number): Horizontal;
  equatorialToHorizontal(hourAngle: number | Measurement, declination: number | Measurement, latitude: number | Measurement): MeasuredFields<Horizontal>;
  greenwichMeanSiderealTime(jdUt1: number): number;
  greenwichMeanSiderealTime(jdUt1: number | Measurement): MeasuredSingle;
  greenwichApparentSiderealTime(jdUt1: number, jdTt: number): number;
  greenwichApparentSiderealTime(jdUt1: number | Measurement, jdTt: number | Measurement): MeasuredSingle;
  angularSeparation(ra1: number, dec1: number, ra2: number, dec2: number): number;
  angularSeparation(ra1: number | Measurement, dec1: number | Measurement, ra2: number | Measurement, dec2: number | Measurement): MeasuredSingle;
  sunPosition(jdTt: number): SunPosition;
  sunPosition(jdTt: number | Measurement): MeasuredFields<SunPosition>;
  moonPosition(jdTt: number): MoonPosition;
  moonPosition(jdTt: number | Measurement): MeasuredFields<MoonPosition>;
  geocentricObserver(latitude: number, heightM: number): ObserverPosition;
  geocentricObserver(latitude: number | Measurement, heightM: number | Measurement): MeasuredFields<ObserverPosition>;
  topocentricEquatorial(rightAscension: number, declination: number, distanceKm: number, latitude: number, heightM: number, localSiderealTime: number): Equatorial;
  topocentricEquatorial(rightAscension: number | Measurement, declination: number | Measurement, distanceKm: number | Measurement, latitude: number | Measurement, heightM: number | Measurement, localSiderealTime: number | Measurement): MeasuredFields<Equatorial>;
  refractionFromApparent(altitude: number, pressureHpa: number, temperatureC: number): number;
  refractionFromApparent(altitude: number | Measurement, pressureHpa: number | Measurement, temperatureC: number | Measurement): MeasuredSingle;
  refractionFromTrue(altitude: number, pressureHpa: number, temperatureC: number): number;
  refractionFromTrue(altitude: number | Measurement, pressureHpa: number | Measurement, temperatureC: number | Measurement): MeasuredSingle;
  phaseAngle(elongation: number, sunDistanceKm: number, moonDistanceKm: number): number;
  phaseAngle(elongation: number | Measurement, sunDistanceKm: number | Measurement, moonDistanceKm: number | Measurement): MeasuredSingle;
  illuminatedFraction(phaseAngle: number): number;
  illuminatedFraction(phaseAngle: number | Measurement): MeasuredSingle;
  brightLimbAngle(sunRightAscension: number, sunDeclination: number, moonRightAscension: number, moonDeclination: number): number;
  brightLimbAngle(sunRightAscension: number | Measurement, sunDeclination: number | Measurement, moonRightAscension: number | Measurement, moonDeclination: number | Measurement): MeasuredSingle;
  moonIllumination(jdTt: number): MoonIllumination;
  moonIllumination(jdTt: number | Measurement): MeasuredFields<MoonIllumination>;
  nextMoonQuarter(jdTt: number): MoonQuarter;
  nextMoonQuarter(jdTt: number | Measurement): MeasuredFields<{ jdTt: number; }>;
  sunRiseSet(jdUt1Start: number, deltaT: number, latitude: number, longitude: number): DayEvents;
  moonRiseSet(jdUt1Start: number, deltaT: number, latitude: number, longitude: number): DayEvents;
  twilight(jdUt1Start: number, deltaT: number, latitude: number, longitude: number, kind: number): DayEvents;
  julianDay(year: number, month: number, day: number): number;
  julianDay(year: number, month: number, day: number | Measurement): MeasuredSingle;
  riseTransitSet(jdUt1Start: number, deltaT: number, latitude: number, longitude: number, body: (jdTt: number) => BodyState): DayEvents;
  nextApsisKepler(jdTt: number, apsis: number, epochJdTt: number, meanAnomaly: number, meanMotion: number, semiMajorAxis: number, eccentricity: number): ApsisEvent;
  nextApsisKepler(jdTt: number | Measurement, apsis: number, epochJdTt: number | Measurement, meanAnomaly: number | Measurement, meanMotion: number | Measurement, semiMajorAxis: number | Measurement, eccentricity: number | Measurement): MeasuredFields<{ jdTt: number; distance: number; }>;
  nextApsisSearch(jdTt: number, apsis: number, stepDays: number, distanceAu: (jdTt: number) => number): ApsisEvent;
  /** Returns null when there is no transit in the window. */
  /** Constellation label of a direction of the equinox of `jdTt`, or null when no row matches. */
  constellationAt(rightAscension: number, declination: number, jdTt: number, boundaries: readonly ConstellationBoundary[]): string | null;
  /** Constellation label of a B1875.0 direction, or null when no row matches. */
  constellationAtB1875(rightAscension: number, declination: number, boundaries: readonly ConstellationBoundary[]): string | null;
  planetTransitSearch(jdTtStart: number, jdTtEnd: number, sunRadiusKm: number, planetRadiusKm: number, sun: (jdTt: number) => SkyPosition, planet: (jdTt: number) => SkyPosition): PlanetTransit | null;
  /**
   * Solar eclipse seen by an observer near a TT Julian day, or null. Delta T seconds, angles radians, height metres.
   * Range: jdTt within 365250 days of J2000.0, |deltaT| <= 1e6, heightM in [-10000, 100000].
   * Example: sky.localSolarEclipse(jdTt, 69.2, latitude, longitude, 0);
   */
  localSolarEclipse(jdTt: number, deltaT: number, latitude: number, longitude: number, heightM: number): LocalSolarEclipse | null;
  /**
   * Sunrise, solar noon, sunset, the three twilights and the day length of one clock day, in one call.
   * Times are local hours; an absent time is null. Angles in degrees, the UTC offset in hours.
   * Range: month 1 to 12, a real day of that month, |utcOffsetHours| <= 24, |latitudeDeg| <= 90, |longitudeDeg| <= 180.
   * Example: sky.sunTimes({ year: 2026, month: 6, day: 21, utcOffsetHours: 1, latitudeDeg: 51.5, longitudeDeg: -0.1 });
   */
  sunTimes(input: SunTimesInput): SunTimes;
}

/** Numeric ABI: radians, Julian days, and snake_case result fields.
 * Flags and kinds are numbers; absent daily events are NaN with a zero has_* flag.
 * Invalid calls throw TypeError or SkyError, as in the original wrapper.
 */
export interface F64 {
  calendar_date(jd: number): { year: number; month: number; day: number; };
  delta_t(year: number): number;
  delta_t(year: number | Measurement): MeasuredSingle;
  tt_from_ut1(jd_ut1: number, delta_t: number): number;
  tt_from_ut1(jd_ut1: number | Measurement, delta_t: number | Measurement): MeasuredSingle;
  ut1_from_tt(jd_tt: number, delta_t: number): number;
  ut1_from_tt(jd_tt: number | Measurement, delta_t: number | Measurement): MeasuredSingle;
  mean_obliquity(jd_tt: number): number;
  mean_obliquity(jd_tt: number | Measurement): MeasuredSingle;
  nutation(jd_tt: number): { longitude: number; obliquity: number; };
  nutation(jd_tt: number | Measurement): MeasuredFields<{ longitude: number; obliquity: number; }>;
  ecliptic_to_equatorial(longitude: number, latitude: number, obliquity: number): { right_ascension: number; declination: number; };
  ecliptic_to_equatorial(longitude: number | Measurement, latitude: number | Measurement, obliquity: number | Measurement): MeasuredFields<{ right_ascension: number; declination: number; }>;
  equatorial_to_horizontal(hour_angle: number, declination: number, latitude: number): { azimuth: number; altitude: number; };
  equatorial_to_horizontal(hour_angle: number | Measurement, declination: number | Measurement, latitude: number | Measurement): MeasuredFields<{ azimuth: number; altitude: number; }>;
  greenwich_mean_sidereal_time(jd_ut1: number): number;
  greenwich_mean_sidereal_time(jd_ut1: number | Measurement): MeasuredSingle;
  greenwich_apparent_sidereal_time(jd_ut1: number, jd_tt: number): number;
  greenwich_apparent_sidereal_time(jd_ut1: number | Measurement, jd_tt: number | Measurement): MeasuredSingle;
  angular_separation(ra1: number, dec1: number, ra2: number, dec2: number): number;
  angular_separation(ra1: number | Measurement, dec1: number | Measurement, ra2: number | Measurement, dec2: number | Measurement): MeasuredSingle;
  sun_position(jd_tt: number): { true_longitude: number; apparent_longitude: number; distance: number; right_ascension: number; declination: number; };
  sun_position(jd_tt: number | Measurement): MeasuredFields<{ true_longitude: number; apparent_longitude: number; distance: number; right_ascension: number; declination: number; }>;
  moon_position(jd_tt: number): { longitude: number; latitude: number; distance: number; parallax: number; apparent_longitude: number; right_ascension: number; declination: number; };
  moon_position(jd_tt: number | Measurement): MeasuredFields<{ longitude: number; latitude: number; distance: number; parallax: number; apparent_longitude: number; right_ascension: number; declination: number; }>;
  geocentric_observer(latitude: number, height_m: number): { rho_sin: number; rho_cos: number; };
  geocentric_observer(latitude: number | Measurement, height_m: number | Measurement): MeasuredFields<{ rho_sin: number; rho_cos: number; }>;
  topocentric_equatorial(right_ascension: number, declination: number, distance_km: number, latitude: number, height_m: number, local_sidereal_time: number): { right_ascension: number; declination: number; };
  topocentric_equatorial(right_ascension: number | Measurement, declination: number | Measurement, distance_km: number | Measurement, latitude: number | Measurement, height_m: number | Measurement, local_sidereal_time: number | Measurement): MeasuredFields<{ right_ascension: number; declination: number; }>;
  refraction_from_apparent(altitude: number, pressure_hpa: number, temperature_c: number): number;
  refraction_from_apparent(altitude: number | Measurement, pressure_hpa: number | Measurement, temperature_c: number | Measurement): MeasuredSingle;
  refraction_from_true(altitude: number, pressure_hpa: number, temperature_c: number): number;
  refraction_from_true(altitude: number | Measurement, pressure_hpa: number | Measurement, temperature_c: number | Measurement): MeasuredSingle;
  phase_angle(elongation: number, sun_distance_km: number, moon_distance_km: number): number;
  phase_angle(elongation: number | Measurement, sun_distance_km: number | Measurement, moon_distance_km: number | Measurement): MeasuredSingle;
  illuminated_fraction(phase_angle: number): number;
  illuminated_fraction(phase_angle: number | Measurement): MeasuredSingle;
  bright_limb_angle(sun_right_ascension: number, sun_declination: number, moon_right_ascension: number, moon_declination: number): number;
  bright_limb_angle(sun_right_ascension: number | Measurement, sun_declination: number | Measurement, moon_right_ascension: number | Measurement, moon_declination: number | Measurement): MeasuredSingle;
  moon_illumination(jd_tt: number): { elongation: number; phase_angle: number; illuminated_fraction: number; };
  moon_illumination(jd_tt: number | Measurement): MeasuredFields<{ elongation: number; phase_angle: number; illuminated_fraction: number; }>;
  next_moon_quarter(jd_tt: number): { quarter: number; jd_tt: number; };
  next_moon_quarter(jd_tt: number | Measurement): MeasuredFields<{ jd_tt: number; }>;
  sun_rise_set(jd_ut1_start: number, delta_t: number, latitude: number, longitude: number): { rise: number; transit: number; set: number; has_rise: number; has_transit: number; has_set: number; };
  moon_rise_set(jd_ut1_start: number, delta_t: number, latitude: number, longitude: number): { rise: number; transit: number; set: number; has_rise: number; has_transit: number; has_set: number; };
  twilight(jd_ut1_start: number, delta_t: number, latitude: number, longitude: number, kind: number): { rise: number; transit: number; set: number; has_rise: number; has_transit: number; has_set: number; };
  julian_day(year: number, month: number, day: number): number;
  julian_day(year: number, month: number, day: number | Measurement): MeasuredSingle;
  equatorial_to_ecliptic(right_ascension: number, declination: number, obliquity: number): { longitude: number; latitude: number; };
  equatorial_to_ecliptic(right_ascension: number | Measurement, declination: number | Measurement, obliquity: number | Measurement): MeasuredFields<{ longitude: number; latitude: number; }>;
  horizontal_to_equatorial(azimuth: number, altitude: number, latitude: number): { hour_angle: number; declination: number; };
  horizontal_to_equatorial(azimuth: number | Measurement, altitude: number | Measurement, latitude: number | Measurement): MeasuredFields<{ hour_angle: number; declination: number; }>;
  parallactic_angle(hour_angle: number, declination: number, latitude: number): number;
  parallactic_angle(hour_angle: number | Measurement, declination: number | Measurement, latitude: number | Measurement): MeasuredSingle;
  precess_equatorial(right_ascension: number, declination: number, jd_tt_from: number, jd_tt_to: number): { right_ascension: number; declination: number; };
  precess_equatorial(right_ascension: number | Measurement, declination: number | Measurement, jd_tt_from: number | Measurement, jd_tt_to: number | Measurement): MeasuredFields<{ right_ascension: number; declination: number; }>;
  equatorial_to_galactic(right_ascension: number, declination: number): { longitude: number; latitude: number; };
  equatorial_to_galactic(right_ascension: number | Measurement, declination: number | Measurement): MeasuredFields<{ longitude: number; latitude: number; }>;
  galactic_to_equatorial(longitude: number, latitude: number): { right_ascension: number; declination: number; };
  galactic_to_equatorial(longitude: number | Measurement, latitude: number | Measurement): MeasuredFields<{ right_ascension: number; declination: number; }>;
  day_of_week(jd: number): number;
  jd_from_unix(seconds: number): number;
  jd_from_unix(seconds: number | Measurement): MeasuredSingle;
  unix_from_jd(jd: number): number;
  unix_from_jd(jd: number | Measurement): MeasuredSingle;
  equation_of_time(jd_tt: number): number;
  equation_of_time(jd_tt: number | Measurement): MeasuredSingle;
  sun_hour_angle(jd_ut1: number, delta_t: number, longitude: number): number;
  sun_hour_angle(jd_ut1: number | Measurement, delta_t: number | Measurement, longitude: number | Measurement): MeasuredSingle;
  sun_horizontal(jd_ut1: number, delta_t: number, latitude: number, longitude: number): { azimuth: number; altitude: number; };
  sun_horizontal(jd_ut1: number | Measurement, delta_t: number | Measurement, latitude: number | Measurement, longitude: number | Measurement): MeasuredFields<{ azimuth: number; altitude: number; }>;
  moon_topocentric(jd_ut1: number, delta_t: number, latitude: number, longitude: number, height_m: number): { right_ascension: number; declination: number; };
  moon_topocentric(jd_ut1: number | Measurement, delta_t: number | Measurement, latitude: number | Measurement, longitude: number | Measurement, height_m: number | Measurement): MeasuredFields<{ right_ascension: number; declination: number; }>;
  moon_horizontal(jd_ut1: number, delta_t: number, latitude: number, longitude: number, height_m: number): { azimuth: number; altitude: number; };
  moon_horizontal(jd_ut1: number | Measurement, delta_t: number | Measurement, latitude: number | Measurement, longitude: number | Measurement, height_m: number | Measurement): MeasuredFields<{ azimuth: number; altitude: number; }>;
  next_moon_apsis(jd_tt: number): { perigee: number; jd_tt: number; distance: number; };
  next_moon_apsis(jd_tt: number | Measurement): MeasuredFields<{ jd_tt: number; }>;
  next_moon_node(jd_tt: number): { ascending: number; jd_tt: number; };
  next_moon_node(jd_tt: number | Measurement): MeasuredFields<{ jd_tt: number; }>;
  next_lunar_eclipse(jd_tt: number): { kind: number; jd_tt: number; separation: number; umbral_magnitude: number; penumbral_magnitude: number; };
  next_lunar_eclipse(jd_tt: number | Measurement): MeasuredFields<{ jd_tt: number; }>;
  next_solar_eclipse(jd_tt: number): { kind: number; jd_tt: number; axis_distance: number; };
  next_solar_eclipse(jd_tt: number | Measurement): MeasuredFields<{ jd_tt: number; }>;
  next_solar_longitude(jd_tt: number, longitude: number): number;
  next_solar_longitude(jd_tt: number | Measurement, longitude: number | Measurement): MeasuredSingle;
  day_of_year(year: number, month: number, day: number): number;
  gregorian_easter(year: number): { month: number; day: number; };
  equinox_solstice(year: number, k: number): number;
  lunar_shadow_radii(jd_tt: number): { umbra: number; penumbra: number; };
  lunar_shadow_radii(jd_tt: number | Measurement): MeasuredFields<{ umbra: number; penumbra: number; }>;
}
/** The f32 and ratio forms, in `number-forms.d.ts`. */
export interface Sky extends SkyNumberForms {}
export interface F64 extends F64NumberForms {}
