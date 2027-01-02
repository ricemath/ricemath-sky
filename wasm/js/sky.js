import { MEASURED } from './measured-table.js';
import { attachNumberForms } from './number-forms.js';

/** Status kinds; positioned errors encode the argument above the low byte.
 * @type {typeof import("./sky.d.ts").KIND} */
export const KIND = Object.freeze({ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NO_CONVERGENCE: 3, NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100 });
/** Lunar quarter codes. @type {typeof import("./sky.d.ts").QUARTER} */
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
  ['nextApsisKepler', 'next_apsis_kepler', ['jdTt', 'distance']],
  ['nextApsisSearch', 'next_apsis_search', ['jdTt', 'distance']],
  ['planetTransitSearch', 'planet_transit_search', null],
  ['constellationAt', 'constellation_at', null],
  ['constellationAtB1875', 'constellation_at_b1875', null],
  ['localSolarEclipse', 'local_solar_eclipse', null],
  ['sunTimes', 'sun_times', null],
];

/** Functions that take host callbacks: Sky members only, no F64 entry.
 * The value is the argument position of the first handle. */
const CALLBACK_AT = Object.freeze({ rise_transit_set: 4, next_apsis_search: 3, planet_transit_search: 4 });
/** Functions with no F64 entry: the callback functions and the orbit function that has Sky object results only. */
const SKY_ONLY = new Set([...Object.keys(CALLBACK_AT), 'next_apsis_kepler', 'constellation_at', 'constellation_at_b1875', 'local_solar_eclipse', 'sun_times']);

/**
 * Flatten boundary rows to four numbers each: raLow, raHigh, decLow and the label as b0 * 65536 + b1 * 256 + b2.
 * @param {unknown} rows
 * @returns {number[]}
 */
function flattenRows(rows) {
  if (!Array.isArray(rows)) throw new TypeError('boundaries must be an array');
  return rows.flatMap(row => {
    if (row === null || typeof row !== 'object') throw new TypeError('a boundary must be an object');
    const { raLow, raHigh, decLow, abbreviation } = row;
    if (![raLow, raHigh, decLow].every(v => typeof v === 'number')) throw new TypeError('boundary angles must be numbers');
    if (typeof abbreviation !== 'string' || !/^[\x20-\x7e]{3}$/.test(abbreviation)) throw new TypeError('abbreviation must be three ASCII characters');
    const [a, b, c] = Array.from(abbreviation, ch => ch.charCodeAt(0));
    return [raLow, raHigh, decLow, a * 65536 + b * 256 + c];
  });
}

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
  /** @typedef {{ read: (jdTt: number) => number[], failed: boolean, cause: unknown }} Callback */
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
      const values = callback.read(jdTt);
      new Float64Array(exports.memory.buffer, state, 3).set(values);
      return 0;
    } catch (cause) {
      if (callback) { callback.failed = true; callback.cause = cause; }
      return 1;
    }
  }
  /** Registers a host reader under a new handle. @param {(jdTt: number) => number[]} read */
  function register(read) {
    if (nextHandle > 0xfffffffe) throw new RangeError('body handles exhausted');
    const handle = nextHandle++;
    callbacks.set(handle, { read, failed: false, cause: undefined });
    return handle;
  }
  /** @param {(jdTt: number) => { rightAscension: number, declination: number, distance: number }} fn */
  function position(fn) {
    return /** @param {number} jdTt */ jdTt => {
      const value = fn(jdTt);
      if (value === null || typeof value !== 'object') throw new TypeError('position must be an object');
      const values = [value.rightAscension, value.declination, value.distance];
      if (!values.every(v => typeof v === 'number')) throw new TypeError('position fields must be numbers');
      return values;
    };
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
      const at = CALLBACK_AT[/** @type {keyof typeof CALLBACK_AT} */ (name)];
      const used = at === undefined ? [] : [callbacks.get(args[at]), callbacks.get(args[at] + 1)];
      const callback = used.find(c => c?.failed);
      if (code % 256 === 1 && callback) error.cause = callback.cause;
      throw error;
    }
    const length = exports.rm_sky_wasm_result_len();
    const pointer = exports.rm_sky_wasm_result_ptr();
    return new Float64Array(new Float64Array(exports.memory.buffer, pointer, length));
  }
  const batchNames = Object.freeze(Array.from({ length: exports.rm_sky_wasm_batch_count() }, (_, i) => text(exports.rm_sky_wasm_batch_name(i))));
  /** Runs one table call in the C batch function; invalid rows are NaN and the first one is reported.
   * @param {string} name @param {ArrayLike<number>[]} columns */
  function batchCall(name, columns) {
    const number = batchNames.indexOf(name);
    const rows = columns[0]?.length ?? 0;
    if (!columns.every(c => c.length === rows)) throw new RangeError('input arrays must have the same length');
    const address = exports.rm_sky_wasm_args(rows * columns.length);
    columns.forEach((column, i) => new Float64Array(exports.memory.buffer, address + 8 * rows * i, rows).set(column));
    const code = exports.rm_sky_wasm_batch_call(number, rows);
    const detail = exports.rm_sky_wasm_detail_ptr();
    const pointer = exports.rm_sky_wasm_result_ptr();
    const values = new Float64Array(new Float64Array(exports.memory.buffer, pointer, exports.rm_sky_wasm_result_len()));
    if (code === 0) return { values, error: null };
    const field = text(detail + 48, 32), reason = text(detail + 80, 128);
    const error = new SkyError(code, text(exports.rm_sky_wasm_kind_name(code)), field, reason);
    if (values.length !== rows) throw error;
    const index = Number(new DataView(exports.memory.buffer).getBigUint64(detail + 24, true));
    return { values, error: { index, error } };
  }
  /** @type {Record<string, (...columns: ArrayLike<number>[]) => unknown>} */
  const batch = {};
  for (const name of batchNames) batch[name] = (...columns) => batchCall(name, columns);
  /** @type {Record<string, (...args: number[]) => unknown>} */
  const f64 = {};
  /** @type {Array<[string, string[] | null]>} */
  const numericMembers = members.filter(([, name]) => !SKY_ONLY.has(name))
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
  const sky = { f64, batch, version: text(exports.rm_sky_wasm_version()), exports, functionNames, call };
  for (const [member, name, shape] of members) {
    /** @param {...(number | Function)} args */
    sky[member] = (...args) => {
      /** @type {number[]} */
      const handles = [];
      try {
        if (name === 'rise_transit_set') {
          const body = args[4];
          if (typeof body !== 'function') throw new TypeError('body must be a function');
          handles.push(register(state => {
            const value = body(state);
            if (value === null || typeof value !== 'object') throw new TypeError('body must return a state object');
            const values = [value.rightAscension, value.declination, value.standardAltitude];
            if (!values.every(v => typeof v === 'number')) throw new TypeError('body state fields must be numbers');
            return values;
          }));
          args[4] = handles[0];
        } else if (name === 'next_apsis_search') {
          const distance = args[3];
          if (typeof distance !== 'function') throw new TypeError('distance must be a function');
          handles.push(register(jdTt => {
            const value = distance(jdTt);
            if (typeof value !== 'number') throw new TypeError('distance must return a number');
            return [value, 0, 0];
          }));
          args[3] = handles[0];
        } else if (name === 'planet_transit_search') {
          const [sun, planet] = [args[4], args[5]];
          if (typeof sun !== 'function' || typeof planet !== 'function') throw new TypeError('sun and planet must be functions');
          // Two consecutive handles: the module asks the Sun at the first and the planet at the next.
          const asPosition = /** @type {Parameters<typeof position>[0]} */ (sun);
          const asPlanet = /** @type {Parameters<typeof position>[0]} */ (planet);
          handles.push(register(position(asPosition)), register(position(asPlanet)));
          args.length = 5;
          args[4] = handles[0];
        }
        if (name === 'constellation_at' || name === 'constellation_at_b1875') {
          const fixed = name === 'constellation_at' ? 3 : 2;
          const numbers = /** @type {number[]} */ (args.slice(0, fixed));
          const values = call(name, [...numbers, ...flattenRows(args[fixed])]);
          if (!values[0]) return null;
          const n = values[1];
          return String.fromCharCode(n >> 16, (n >> 8) & 255, n & 255);
        }
        if (name === 'sun_times') {
          const input = args[0];
          if (args.length !== 1 || input === null || typeof input !== 'object') throw new TypeError('sunTimes takes one object with year, month, day, utcOffsetHours, latitudeDeg and longitudeDeg');
          /** @type {Record<string, number>} */
          const named = /** @type {any} */ (input);
          const order = ['year', 'month', 'day', 'utcOffsetHours', 'latitudeDeg', 'longitudeDeg'];
          for (const key of order) if (typeof named[key] !== 'number') throw new TypeError(`${key} must be a number`);
          const v = call(name, order.map(key => named[key]));
          const keys = ['sunrise', 'noon', 'sunset', 'civilDawn', 'civilDusk', 'nauticalDawn', 'nauticalDusk', 'astronomicalDawn', 'astronomicalDusk'];
          return {
            ...Object.fromEntries(keys.map((key, i) => [key, v[9 + i] ? v[i] : null])),
            dayLength: v[18],
            kind: ['normal', 'polarDay', 'polarNight'][v[19]],
            deltaT: v[20],
          };
        }
        const values = call(name, /** @type {number[]} */ (args));
        if (name === 'planet_transit_search') {
          if (!values[0]) return null;
          const [, interior, first, second, greatest, third, last, minSeparation] = values;
          return {
            exteriorIngress: first,
            interior: interior ? { ingress: second, egress: third } : null,
            greatest,
            exteriorEgress: last,
            minSeparation,
          };
        }
        if (name === 'local_solar_eclipse') {
          if (!values[0]) return null;
          /** @param {number} at */
          const contact = at => ({ jdTt: values[at], sunAltitude: values[at + 1] });
          return {
            kind: ['partial', 'annular', 'total'][values[3]],
            maximum: contact(4),
            magnitude: values[6],
            moonSunRatio: values[7],
            firstContact: contact(8),
            secondContact: values[1] ? contact(10) : null,
            thirdContact: values[2] ? contact(12) : null,
            fourthContact: contact(14),
          };
        }
        if (shape === null) return values[0];
        const events = shape[0] === 'rise';
        return Object.fromEntries(shape.map((key, i) => [key, events && !values[i + 3] ? null : values[i]]));
      } finally {
        for (const handle of handles) callbacks.delete(handle);
      }
    };
  }
  const uCount = exports.rm_sky_wasm_u_function_count();
  const measuredNames = Array.from({ length: uCount }, (_, i) => text(exports.rm_sky_wasm_u_function_name(i)));
  /**
   * Runs a measured function: integer inputs, values, then standard deviations.
   * @param {string} name @param {number[]} args
   */
  function callMeasured(name, args) {
    const address = exports.rm_sky_wasm_args(args.length);
    new Float64Array(exports.memory.buffer, address, args.length).set(args);
    const code = exports.rm_sky_wasm_call_u(measuredNames.indexOf(name));
    if (code !== 0) {
      const detail = exports.rm_sky_wasm_detail_ptr();
      throw new SkyError(code, text(exports.rm_sky_wasm_kind_name(code)), text(detail + 48, 32), text(detail + 80, 128));
    }
    const pointer = exports.rm_sky_wasm_result_ptr();
    return new Float64Array(new Float64Array(exports.memory.buffer, pointer, exports.rm_sky_wasm_result_len()));
  }
  /**
   * Same-name measured form of a plain function. A call with only numbers goes straight to the plain function.
   * @param {(...args: any[]) => unknown} plain @param {string} name @param {string[] | null} keys
   * @param {boolean} camelCase
   * @returns {(...args: any[]) => unknown}
   */
  function withMeasured(plain, name, keys, camelCase) {
    /** @type {{ pre: number, inputs: readonly string[], outputs?: readonly string[], order?: readonly number[] }} */
    const entry = MEASURED[name];
    const { pre, inputs, outputs, order } = entry;
    // An event function: the measured form gives the event time only, not the plain record.
    if (outputs !== undefined) keys = outputs.map((/** @type {string} */ output) => (camelCase ? output.replace(/_([a-z0-9])/g, (/** @type {string} */ _, /** @type {string} */ c) => c.toUpperCase()) : output));
    const styled = inputs.map(input => (camelCase ? input.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase()) : input));
    return (...plainArgs) => {
      if (plainArgs.every(v => typeof v === 'number')) return plain(...plainArgs);
      // Records are inspected only now, after the numeric check found a non-number.
      if (!plainArgs.some(v => v !== null && typeof v === 'object')) return plain(...plainArgs);
      // A function whose plain argument order differs from the measured order is put in the measured order.
      const args = order !== undefined && plainArgs.length === order.length ? order.map((/** @type {number} */ i) => plainArgs[i]) : plainArgs;
      if (args.length !== pre + inputs.length) throw new TypeError(`${name} takes ${pre + inputs.length} arguments`);
      /** @type {number[]} */
      const values = [];
      /** @type {number[]} */
      const deviations = [];
      args.forEach((/** @type {any} */ arg, /** @type {number} */ at) => {
        if (at < pre) {
          if (typeof arg !== 'number') throw new TypeError(`argument ${at + 1} of ${name} must be a number`);
          values.push(arg);
        } else if (typeof arg === 'number') {
          values.push(arg); deviations.push(0);
        } else if (arg !== null && typeof arg === 'object' && (arg.constructor?.name === 'Uncertain' || 'std_dev' in arg || 'nominal' in arg)) {
          throw new TypeError(`${styled[at - pre]}: a RiceMath Uncertain object is not accepted, because its correlation would be lost; pass a { value, stdDev } record and use the gradient for correlated inputs`);
        } else if (arg !== null && typeof arg === 'object' && typeof arg.value === 'number' && typeof arg.stdDev === 'number') {
          values.push(arg.value); deviations.push(arg.stdDev);
        } else {
          throw new TypeError(`${styled[at - pre]} must be a number or a { value, stdDev } record of numbers`);
        }
      });
      const flat = callMeasured(name, [...values, ...deviations]);
      const n = inputs.length, stride = 3 + n;
      /** @type {Array<{ kind: string, input: string, output: string | null, message: string }>} */
      const warnings = [];
      /** @type {Record<string, string>} */
      const unavailable = {};
      /** @param {number} k */
      const item = k => {
        const at = k * stride, note = flat[at + 2], kind = note & 255, input = note >= 256 ? styled[(note >> 8) - 1] : '';
        const key = keys === null ? '' : keys[k];
        if (kind === 2) {
          unavailable[key || name] = input ? `no single slope with respect to ${input}` : 'the output has a jump';
          return null;
        }
        if (kind === 1) {
          const message = `near_limit: ${input || 'an input'} is within two standard deviations of a limit or a corner in ${name}`;
          if (!warnings.some(w => w.input === input)) console.warn(message);
          warnings.push({ kind: 'near_limit', input, output: key || null, message });
        }
        return { value: flat[at], stdDev: flat[at + 1], gradient: Array.from(flat.subarray(at + 3, at + stride)) };
      };
      if (keys === null) {
        const single = item(0);
        if (single === null) throw new SkyError(8, 'unavailable', '', unavailable[name]);
        return { ...single, warnings };
      }
      const result = Object.fromEntries(keys.map((key, k) => [key, item(k)]));
      if (Object.values(result).every(v => v === null)) throw new SkyError(8, 'unavailable', '', Object.values(unavailable)[0]);
      return { ...result, warnings, unavailable };
    };
  }
  for (const [member, name, shape] of members) {
    if (name in MEASURED) sky[member] = withMeasured(/** @type {(...args: any[]) => unknown} */ (sky[member]), name, shape, true);
  }
  for (const [name, keys] of [...numericMembers, ...numericAdditions]) {
    if (name in MEASURED) f64[name] = withMeasured(f64[name], name, keys, false);
  }
  attachNumberForms(sky, f64, SkyError);
  return /** @type {import('./sky.d.ts').Sky} */ (/** @type {unknown} */ (sky));
}
