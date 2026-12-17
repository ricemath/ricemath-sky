/** Angles are radians; Julian days carry their time scale in the name. */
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
export interface Sky {
  f64: F64;
  version: string;
  exports: WasmExports;
  functionNames: readonly string[];
  call(name: string, args: number[]): Float64Array;
  calendarDate(jd: number): CalendarDate;
  deltaT(year: number): number;
  ttFromUt1(jdUt1: number, deltaT: number): number;
  ut1FromTt(jdTt: number, deltaT: number): number;
  meanObliquity(jdTt: number): number;
  nutation(jdTt: number): Nutation;
  eclipticToEquatorial(longitude: number, latitude: number, obliquity: number): Equatorial;
  equatorialToHorizontal(hourAngle: number, declination: number, latitude: number): Horizontal;
  greenwichMeanSiderealTime(jdUt1: number): number;
  greenwichApparentSiderealTime(jdUt1: number, jdTt: number): number;
  angularSeparation(ra1: number, dec1: number, ra2: number, dec2: number): number;
  sunPosition(jdTt: number): SunPosition;
  moonPosition(jdTt: number): MoonPosition;
  geocentricObserver(latitude: number, heightM: number): ObserverPosition;
  topocentricEquatorial(rightAscension: number, declination: number, distanceKm: number, latitude: number, heightM: number, localSiderealTime: number): Equatorial;
  refractionFromApparent(altitude: number, pressureHpa: number, temperatureC: number): number;
  refractionFromTrue(altitude: number, pressureHpa: number, temperatureC: number): number;
  phaseAngle(elongation: number, sunDistanceKm: number, moonDistanceKm: number): number;
  illuminatedFraction(phaseAngle: number): number;
  brightLimbAngle(sunRightAscension: number, sunDeclination: number, moonRightAscension: number, moonDeclination: number): number;
  moonIllumination(jdTt: number): MoonIllumination;
  nextMoonQuarter(jdTt: number): MoonQuarter;
  sunRiseSet(jdUt1Start: number, deltaT: number, latitude: number, longitude: number): DayEvents;
  moonRiseSet(jdUt1Start: number, deltaT: number, latitude: number, longitude: number): DayEvents;
  twilight(jdUt1Start: number, deltaT: number, latitude: number, longitude: number, kind: number): DayEvents;
  julianDay(year: number, month: number, day: number): number;
  riseTransitSet(jdUt1Start: number, deltaT: number, latitude: number, longitude: number, body: (jdTt: number) => BodyState): DayEvents;
  nextApsisKepler(jdTt: number, apsis: number, epochJdTt: number, meanAnomaly: number, meanMotion: number, semiMajorAxis: number, eccentricity: number): ApsisEvent;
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
}

/** Numeric ABI: radians, Julian days, and snake_case result fields.
 * Flags and kinds are numbers; absent daily events are NaN with a zero has_* flag.
 * Invalid calls throw TypeError or SkyError, as in the original wrapper.
 */
export interface F64 {
  calendar_date(jd: number): { year: number; month: number; day: number; };
  delta_t(year: number): number;
  tt_from_ut1(jd_ut1: number, delta_t: number): number;
  ut1_from_tt(jd_tt: number, delta_t: number): number;
  mean_obliquity(jd_tt: number): number;
  nutation(jd_tt: number): { longitude: number; obliquity: number; };
  ecliptic_to_equatorial(longitude: number, latitude: number, obliquity: number): { right_ascension: number; declination: number; };
  equatorial_to_horizontal(hour_angle: number, declination: number, latitude: number): { azimuth: number; altitude: number; };
  greenwich_mean_sidereal_time(jd_ut1: number): number;
  greenwich_apparent_sidereal_time(jd_ut1: number, jd_tt: number): number;
  angular_separation(ra1: number, dec1: number, ra2: number, dec2: number): number;
  sun_position(jd_tt: number): { true_longitude: number; apparent_longitude: number; distance: number; right_ascension: number; declination: number; };
  moon_position(jd_tt: number): { longitude: number; latitude: number; distance: number; parallax: number; apparent_longitude: number; right_ascension: number; declination: number; };
  geocentric_observer(latitude: number, height_m: number): { rho_sin: number; rho_cos: number; };
  topocentric_equatorial(right_ascension: number, declination: number, distance_km: number, latitude: number, height_m: number, local_sidereal_time: number): { right_ascension: number; declination: number; };
  refraction_from_apparent(altitude: number, pressure_hpa: number, temperature_c: number): number;
  refraction_from_true(altitude: number, pressure_hpa: number, temperature_c: number): number;
  phase_angle(elongation: number, sun_distance_km: number, moon_distance_km: number): number;
  illuminated_fraction(phase_angle: number): number;
  bright_limb_angle(sun_right_ascension: number, sun_declination: number, moon_right_ascension: number, moon_declination: number): number;
  moon_illumination(jd_tt: number): { elongation: number; phase_angle: number; illuminated_fraction: number; };
  next_moon_quarter(jd_tt: number): { quarter: number; jd_tt: number; };
  sun_rise_set(jd_ut1_start: number, delta_t: number, latitude: number, longitude: number): { rise: number; transit: number; set: number; has_rise: number; has_transit: number; has_set: number; };
  moon_rise_set(jd_ut1_start: number, delta_t: number, latitude: number, longitude: number): { rise: number; transit: number; set: number; has_rise: number; has_transit: number; has_set: number; };
  twilight(jd_ut1_start: number, delta_t: number, latitude: number, longitude: number, kind: number): { rise: number; transit: number; set: number; has_rise: number; has_transit: number; has_set: number; };
  julian_day(year: number, month: number, day: number): number;
  equatorial_to_ecliptic(right_ascension: number, declination: number, obliquity: number): { longitude: number; latitude: number; };
  horizontal_to_equatorial(azimuth: number, altitude: number, latitude: number): { hour_angle: number; declination: number; };
  parallactic_angle(hour_angle: number, declination: number, latitude: number): number;
  precess_equatorial(right_ascension: number, declination: number, jd_tt_from: number, jd_tt_to: number): { right_ascension: number; declination: number; };
  equatorial_to_galactic(right_ascension: number, declination: number): { longitude: number; latitude: number; };
  galactic_to_equatorial(longitude: number, latitude: number): { right_ascension: number; declination: number; };
  day_of_week(jd: number): number;
  jd_from_unix(seconds: number): number;
  unix_from_jd(jd: number): number;
  equation_of_time(jd_tt: number): number;
  sun_hour_angle(jd_ut1: number, delta_t: number, longitude: number): number;
  sun_horizontal(jd_ut1: number, delta_t: number, latitude: number, longitude: number): { azimuth: number; altitude: number; };
  moon_topocentric(jd_ut1: number, delta_t: number, latitude: number, longitude: number, height_m: number): { right_ascension: number; declination: number; };
  moon_horizontal(jd_ut1: number, delta_t: number, latitude: number, longitude: number, height_m: number): { azimuth: number; altitude: number; };
  next_moon_apsis(jd_tt: number): { perigee: number; jd_tt: number; distance: number; };
  next_moon_node(jd_tt: number): { ascending: number; jd_tt: number; };
  next_lunar_eclipse(jd_tt: number): { kind: number; jd_tt: number; separation: number; umbral_magnitude: number; penumbral_magnitude: number; };
  next_solar_eclipse(jd_tt: number): { kind: number; jd_tt: number; axis_distance: number; };
  next_solar_longitude(jd_tt: number, longitude: number): number;
  day_of_year(year: number, month: number, day: number): number;
  gregorian_easter(year: number): { month: number; day: number; };
  equinox_solstice(year: number, k: number): number;
  lunar_shadow_radii(jd_tt: number): { umbra: number; penumbra: number; };
}
