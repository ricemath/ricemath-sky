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
export function load(source: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Sky>;
export interface Sky {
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
}
