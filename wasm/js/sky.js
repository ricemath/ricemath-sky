/** Status kinds; positioned errors encode the argument above the low byte.
 * @type {typeof import("./sky.d.ts").KIND} */
export const KIND = Object.freeze({ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NO_CONVERGENCE: 3, NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100 });
/** Apsis codes. @type {typeof import("./sky.d.ts").APSIS} */
export const APSIS = Object.freeze({ PERIHELION: 0, APHELION: 1 });
/** Lunar quarter codes.@type {typeof import("./sky.d.ts").QUARTER} */
export const QUARTER = Object.freeze({ NEW: 0, FIRST_QUARTER: 1, FULL: 2, LAST_QUARTER: 3 });
/** Twilight codes. @type {typeof import("./sky.d.ts").TWILIGHT} */
export const TWILIGHT = Object.freeze({ CIVIL: 0, NAUTICAL: 1, ASTRONOMICAL: 2 });

/** A module status with its argument position and detail texts. */
export class SkyError extends Error {
  /** @param {number} code @param {string} kindName @param {string} [field] @param {string} [reason] */
  constructor(code, kindName, field = '', reason = '') {
    const detail = [field, reason].filter(Boolean).join(': ');
    super(`${kindName} (code ${code})${detail ? `: ${detail}` : ''}`);
    this.name = 'SkyError';
    this.code = code;
    this.kind = code === 100 ? code : code & 255;
    this.kindName = kindName;
    this.position = code >= 256 ? (code >> 8) - 1 : -1;
    this.field = field;
    this.reason = reason;
  }
}

/** @type {Array<[string, string, string[] | null]>} */
const members = [
  ['calendarDate', 'calendar_date', ['year', 'month', 'day']],
  ['deltaT', 'delta_t', null],
  ['ttFromUt1', 'tt_from_ut1', null],
  ['ut1FromTt', 'ut1_from_tt', null],
  ['meanObliquity', 'mean_obliquity', null],
  ['nutation', 'nutation', ['longitude', 'obliquity']],
  ['eclipticToEquatorial', 'ecliptic_to_equatorial', ['rightAscension', 'declination']],
  ['equatorialToHorizontal', 'equatorial_to_horizontal', ['azimuth', 'altitude']],
  ['greenwichMeanSiderealTime', 'greenwich_mean_sidereal_time', null],
  ['greenwichApparentSiderealTime', 'greenwich_apparent_sidereal_time', null],
  ['angularSeparation', 'angular_separation', null],
  ['sunPosition', 'sun_position', ['trueLongitude', 'apparentLongitude', 'distance', 'rightAscension', 'declination']],
  ['moonPosition', 'moon_position', ['longitude', 'latitude', 'distance', 'parallax', 'apparentLongitude', 'rightAscension', 'declination']],
  ['geocentricObserver', 'geocentric_observer', ['rhoSin', 'rhoCos']],
  ['topocentricEquatorial', 'topocentric_equatorial', ['rightAscension', 'declination']],
  ['refractionFromApparent', 'refraction_from_apparent', null],
  ['refractionFromTrue', 'refraction_from_true', null],
  ['phaseAngle', 'phase_angle', null],
  ['illuminatedFraction', 'illuminated_fraction', null],
  ['brightLimbAngle', 'bright_limb_angle', null],
  ['moonIllumination', 'moon_illumination', ['elongation', 'phaseAngle', 'illuminatedFraction']],
  ['nextMoonQuarter', 'next_moon_quarter', ['quarter', 'jdTt']],
  ['sunRiseSet', 'sun_rise_set', ['rise', 'transit', 'set']],
  ['moonRiseSet', 'moon_rise_set', ['rise', 'transit', 'set']],
  ['twilight', 'twilight', ['rise', 'transit', 'set']],
  ['julianDay', 'julian_day', null],
  ['riseTransitSet', 'rise_transit_set', ['rise', 'transit', 'set']],
];

/** Numeric additions to the original ABI; field order follows the audit.
 * @type {Array<[string, string[] | null]>} */
const numericAdditions = [
  ['equatorial_to_ecliptic', ['longitude', 'latitude']],
  ['horizontal_to_equatorial', ['hour_angle', 'declination']],
  ['parallactic_angle', null],
  ['precess_equatorial', ['right_ascension', 'declination']],
  ['equatorial_to_galactic', ['longitude', 'latitude']],
  ['galactic_to_equatorial', ['right_ascension', 'declination']],
  ['day_of_week', null],
  ['jd_from_unix', null],
  ['unix_from_jd', null],
  ['equation_of_time', null],
  ['sun_hour_angle', null],
  ['sun_horizontal', ['azimuth', 'altitude']],
  ['moon_topocentric', ['right_ascension', 'declination']],
  ['moon_horizontal', ['azimuth', 'altitude']],
  ['next_moon_apsis', ['perigee', 'jd_tt', 'distance']],
  ['next_moon_node', ['ascending', 'jd_tt']],
  ['next_lunar_eclipse', ['kind', 'jd_tt', 'separation', 'umbral_magnitude', 'penumbral_magnitude']],
  ['next_solar_eclipse', ['kind', 'jd_tt', 'axis_distance']],
  ['next_solar_longitude', null],
  ['day_of_year', null],
  ['gregorian_easter', ['month', 'day']],
  ['equinox_solstice', null],
  ['lunar_shadow_radii', ['umbra', 'penumbra']],
];

/** File name of the module packaged next to this file. */
const PACKAGED_WASM = 'sky.wasm';

/**
 * Read the bytes of the packaged module: node:fs in Node, fetch in a browser.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(PACKAGED_WASM, import.meta.url);
  const proc = /** @type {{ versions?: { node?: string } } | undefined} */ (Reflect.get(globalThis, 'process'));
  if (proc?.versions?.node) {
    // Specifiers in variables: the wrapper is checked without Node type declarations.
    const fsName = 'node:fs/promises', urlName = 'node:url';
    const fs = /** @type {{ readFile: (path: string) => Promise<Uint8Array> }} */ (await import(fsName));
    const nodeUrl = /** @type {{ fileURLToPath: (url: URL) => string }} */ (await import(urlName));
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiate bytes or a compiled module. With no argument, load the packaged `sky.wasm`.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<import('./sky.d.ts').Sky>}
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  /** @typedef {{ body: (jdTt: number) => import('./sky.d.ts').BodyState, failed: boolean, cause: unknown }} Callback */
  /** @type {Map<number, Callback>} */
  const callbacks = new Map();
  let nextHandle = 1;
  /** @type {import('./sky.d.ts').WasmExports} */
  let exports;
  /** @param {number} address @param {number} [length] */
  function text(address, length) {
    const bytes = new Uint8Array(exports.memory.buffer, address, length);
    const end = bytes.indexOf(0);
    return new TextDecoder().decode(end < 0 ? bytes : bytes.subarray(0, end));
  }
  /** @param {number} handle @param {number} jdTt @param {number} state */
  function rm_sky_host(handle, jdTt, state) {
    const callback = callbacks.get(handle >>> 0);
    try {
      if (!callback) throw new TypeError('unknown body handle');
      const value = callback.body(jdTt);
      if (value === null || typeof value !== 'object') throw new TypeError('body must return a state object');
      const values = [value.rightAscension, value.declination, value.standardAltitude];
      if (!values.every(v => typeof v === 'number')) throw new TypeError('body state fields must be numbers');
      new Float64Array(exports.memory.buffer, state, 3).set(values);
      return 0;
    } catch (cause) {
      if (callback) { callback.failed = true; callback.cause = cause; }
      return 1;
    }
  }
  const imports = { env: { rm_sky_host } };
  // `Module` is an empty interface, so the source union matches only that overload.
  const result = /** @type {WebAssembly.Instance | WebAssembly.WebAssemblyInstantiatedSource} */ (
    await WebAssembly.instantiate(source, imports)
  );
  const instance = result instanceof WebAssembly.Instance ? result : result.instance;
  exports = /** @type {import('./sky.d.ts').WasmExports} */ (instance.exports);
  const count = exports.rm_sky_wasm_function_count();
  const functionNames = Object.freeze(Array.from({ length: count }, (_, i) => text(exports.rm_sky_wasm_function_name(i))));
  /** @param {string} name @param {number[]} args */
  function call(name, args) {
    const number = functionNames.indexOf(name);
    if (number < 0) throw new SkyError(100, text(exports.rm_sky_wasm_kind_name(100)), '', 'unknown function');
    if (!Array.isArray(args) || !args.every(v => typeof v === 'number')) throw new TypeError('args must be an array of numbers');
    const address = exports.rm_sky_wasm_args(args.length);
    new Float64Array(exports.memory.buffer, address, args.length).set(args);
    const code = exports.rm_sky_wasm_call(number);
    if (code !== 0) {
      const detail = exports.rm_sky_wasm_detail_ptr();
      const field = text(detail + 48, 32), reason = text(detail + 80, 128);
      const error = new SkyError(code, text(exports.rm_sky_wasm_kind_name(code)), field, reason);
      const callback = name === 'rise_transit_set' ? callbacks.get(args[4]) : undefined;
      if (code === 1281 && callback?.failed) error.cause = callback.cause;
      throw error;
    }
    const length = exports.rm_sky_wasm_result_len();
    const pointer = exports.rm_sky_wasm_result_ptr();
    return new Float64Array(new Float64Array(exports.memory.buffer, pointer, length));
  }
  /**
   * Run a planet operation. Its callbacks use the body host: the three state values carry
   * the right ascension, the declination and the distance.
   * @param {number} operation
   * @param {(register: (read: (jdTt: number) => import('./sky.d.ts').BodyState) => number) => number[]} inputs
   */
  function planet(operation, inputs) {
    /** @type {number[]} */
    const handles = [];
    try {
      const args = inputs(body => {
        if (nextHandle > 0xffffffff) throw new RangeError('body handles exhausted');
        const handle = nextHandle++;
        handles.push(handle);
        callbacks.set(handle, { body, failed: false, cause: undefined });
        return handle;
      });
      if (!args.every(v => typeof v === 'number')) throw new TypeError('arguments must be numbers');
      const address = exports.rm_sky_wasm_args(args.length);
      new Float64Array(exports.memory.buffer, address, args.length).set(args);
      const code = exports.rm_sky_wasm_planet(operation);
      if (code !== 0) {
        const detail = exports.rm_sky_wasm_detail_ptr();
        const field = text(detail + 48, 32), reason = text(detail + 80, 128);
        const error = new SkyError(code, text(exports.rm_sky_wasm_kind_name(code)), field, reason);
        const failed = handles.map(handle => callbacks.get(handle)).find(callback => callback?.failed);
        if (failed) error.cause = failed.cause;
        throw error;
      }
      const length = exports.rm_sky_wasm_result_len();
      const pointer = exports.rm_sky_wasm_result_ptr();
      return Array.from(new Float64Array(exports.memory.buffer, pointer, length));
    } finally {
      for (const handle of handles) callbacks.delete(handle);
    }
  }
  /** @param {(jdTt: number) => import('./sky.d.ts').SkyPosition} place */
  function asBody(place) {
    if (typeof place !== 'function') throw new TypeError('sun and planet must be functions');
    return (/** @type {number} */ jdTt) => {
      const value = place(jdTt);
      return { rightAscension: value.rightAscension, declination: value.declination, standardAltitude: value.distance };
    };
  }
  /** @type {import('./sky.d.ts').PlanetEvents} */
  const planetEvents = {
    nextApsisKepler(jdTt, apsis, orbit) {
      const [time, distance] = planet(0, () => [jdTt, apsis, orbit.epochJdTt, orbit.meanAnomaly, orbit.meanMotion, orbit.semiMajorAxis, orbit.eccentricity]);
      return { jdTt: time, distance };
    },
    nextApsisSearch(jdTt, apsis, stepDays, distanceAu) {
      if (typeof distanceAu !== 'function') throw new TypeError('distanceAu must be a function');
      const [time, distance] = planet(1, register => [jdTt, apsis, stepDays,
        register(t => ({ rightAscension: distanceAu(t), declination: 0, standardAltitude: 0 }))]);
      return { jdTt: time, distance };
    },
    planetTransitSearch(query, sun, other) {
      const [found, hasInterior, exteriorIngress, ingress, greatest, egress, exteriorEgress, minSeparation] = planet(2, register =>
        [query.jdTtStart, query.jdTtEnd, query.sunRadiusKm, query.planetRadiusKm, register(asBody(sun)), register(asBody(other))]);
      if (!found) return null;
      /** @type {[number, number] | null} */
      const interior = hasInterior ? [ingress, egress] : null;
      return { exteriorIngress, interior, greatest, exteriorEgress, minSeparation };
    },
  };
  /** @type {Record<string, (...args: number[]) => unknown>} */
  const f64 = {};
  /** @type {Array<[string, string[] | null]>} */
  const numericMembers = members.filter(([, name]) => name !== 'rise_transit_set')
    .map(([, name, shape]) => {
      const keys = shape?.map(key => key.replace(/[A-Z]/g, letter => `_${letter.toLowerCase()}`)) ?? null;
      if (keys?.[0] === 'rise') keys.push('has_rise', 'has_transit', 'has_set');
      return [name, keys];
    });
  for (const [name, keys] of [...numericMembers, ...numericAdditions]) {
    f64[name] = (...args) => {
      const values = call(name, args);
      return keys === null ? values[0] : Object.fromEntries(keys.map((key, i) => [key, values[i]]));
    };
  }
  /** @type {Record<string, unknown>} */
  const sky = { f64, version: text(exports.rm_sky_wasm_version()), exports, functionNames, call, ...planetEvents };
  for (const [member, name, shape] of members) {
    /** @param {...(number | ((jdTt: number) => import('./sky.d.ts').BodyState))} args */
    sky[member] = (...args) => {
      let handle;
      try {
        if (name === 'rise_transit_set') {
          const body = args[4];
          if (typeof body !== 'function') throw new TypeError('body must be a function');
          if (nextHandle > 0xffffffff) throw new RangeError('body handles exhausted');
          handle = nextHandle++;
          callbacks.set(handle, { body, failed: false, cause: undefined });
          args[4] = handle;
        }
        const values = call(name, /** @type {number[]} */ (args));
        if (shape === null) return values[0];
        const events = shape[0] === 'rise';
        return Object.fromEntries(shape.map((key, i) => [key, events && !values[i + 3] ? null : values[i]]));
      } finally {
        if (handle !== undefined) callbacks.delete(handle);
      }
    };
  }
  return /** @type {import('./sky.d.ts').Sky} */ (/** @type {unknown} */ (sky));
}
