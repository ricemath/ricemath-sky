// Contract tests for the audited numeric surface and the original wrapper.
import assert from 'node:assert/strict';
import { mkdir, writeFile } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { SkyError } from '../js/sky.js';
import { MEASURED } from '../js/measured-table.js';
import { checkF64Fixtures } from './f64-fixtures.mjs';

// Independent contract: name, arguments, result keys, original member (if any).
const jd = 2451545, dt = 63.8;
const contract = [
  ['calendar_date', [jd], ['year', 'month', 'day'], 'calendarDate'],
  ['delta_t', [2000], null, 'deltaT'],
  ['tt_from_ut1', [jd, dt], null, 'ttFromUt1'],
  ['ut1_from_tt', [jd, dt], null, 'ut1FromTt'],
  ['mean_obliquity', [jd], null, 'meanObliquity'],
  ['nutation', [jd], ['longitude', 'obliquity'], 'nutation'],
  ['ecliptic_to_equatorial', [1.2, -0.3, 0.409], ['right_ascension', 'declination'], 'eclipticToEquatorial'],
  ['equatorial_to_horizontal', [1.2, -0.3, 0.5], ['azimuth', 'altitude'], 'equatorialToHorizontal'],
  ['greenwich_mean_sidereal_time', [jd], null, 'greenwichMeanSiderealTime'],
  ['greenwich_apparent_sidereal_time', [jd, jd], null, 'greenwichApparentSiderealTime'],
  ['angular_separation', [1.2, -0.3, 2.3, 0.4], null, 'angularSeparation'],
  ['sun_position', [jd], ['true_longitude', 'apparent_longitude', 'distance', 'right_ascension', 'declination'], 'sunPosition'],
  ['moon_position', [jd], ['longitude', 'latitude', 'distance', 'parallax', 'apparent_longitude', 'right_ascension', 'declination'], 'moonPosition'],
  ['geocentric_observer', [0.5, 123], ['rho_sin', 'rho_cos'], 'geocentricObserver'],
  ['topocentric_equatorial', [1.2, -0.3, 384000, 0.5, 123, 2.3], ['right_ascension', 'declination'], 'topocentricEquatorial'],
  ['refraction_from_apparent', [0.1, 1010, 10], null, 'refractionFromApparent'],
  ['refraction_from_true', [0.1, 1010, 10], null, 'refractionFromTrue'],
  ['phase_angle', [1.2, 149600000, 384000], null, 'phaseAngle'],
  ['illuminated_fraction', [1.2], null, 'illuminatedFraction'],
  ['bright_limb_angle', [1.2, -0.3, 2.3, 0.4], null, 'brightLimbAngle'],
  ['moon_illumination', [jd], ['elongation', 'phase_angle', 'illuminated_fraction'], 'moonIllumination'],
  ['next_moon_quarter', [jd], ['quarter', 'jd_tt'], 'nextMoonQuarter'],
  ['sun_rise_set', [jd, dt, 0.5, 0.7], ['rise', 'transit', 'set', 'has_rise', 'has_transit', 'has_set'], 'sunRiseSet'],
  ['moon_rise_set', [jd, dt, 0.5, 0.7], ['rise', 'transit', 'set', 'has_rise', 'has_transit', 'has_set'], 'moonRiseSet'],
  ['twilight', [jd, dt, 0.5, 0.7, 2], ['rise', 'transit', 'set', 'has_rise', 'has_transit', 'has_set'], 'twilight'],
  ['julian_day', [2024, 6, 21.5], null, 'julianDay'],
  ['equatorial_to_ecliptic', [1.2, -0.3, 0.409], ['longitude', 'latitude']],
  ['horizontal_to_equatorial', [1.2, -0.3, 0.5], ['hour_angle', 'declination']],
  ['parallactic_angle', [1.2, -0.3, 0.5], null],
  ['precess_equatorial', [1.2, -0.3, jd, jd + 1234.5], ['right_ascension', 'declination']],
  ['equatorial_to_galactic', [1.2, -0.3], ['longitude', 'latitude']],
  ['galactic_to_equatorial', [1.2, -0.3], ['right_ascension', 'declination']],
  ['day_of_week', [jd], null],
  ['jd_from_unix', [1234567890.125], null],
  ['unix_from_jd', [jd], null],
  ['equation_of_time', [jd], null],
  ['sun_hour_angle', [jd, dt, 0.7], null],
  ['sun_horizontal', [jd, dt, -0.4, 0.7], ['azimuth', 'altitude']],
  ['moon_topocentric', [jd, dt, -0.4, 0.7, 123], ['right_ascension', 'declination']],
  ['moon_horizontal', [jd, dt, -0.4, 0.7, 123], ['azimuth', 'altitude']],
  ['next_moon_apsis', [jd], ['perigee', 'jd_tt', 'distance']],
  ['next_moon_node', [jd], ['ascending', 'jd_tt']],
  ['next_lunar_eclipse', [jd], ['kind', 'jd_tt', 'separation', 'umbral_magnitude', 'penumbral_magnitude']],
  ['next_solar_eclipse', [jd], ['kind', 'jd_tt', 'axis_distance']],
  ['next_solar_longitude', [jd, 0.7], null],
  ['day_of_year', [2024, 3, 1], null],
  ['gregorian_easter', [2024], ['month', 'day']],
  ['equinox_solstice', [2024, 2], null],
  ['lunar_shadow_radii', [jd], ['umbra', 'penumbra']],
];
const camel = key => key.replace(/_([a-z])/g, (_, c) => c.toUpperCase());

export async function checkF64(sky) {
  const start = performance.now();
  // Given an initialized wrapper, inspection exposes exactly the approved surface.
  assert.equal(contract.length, 49);
  // The f32 and ratio forms are listed by pattern: each one is the plain name and an ending.
  // tests/number-forms.mjs calls each of them.
  const plainNames = Object.keys(sky.f64).filter(name => !/_(f32|ratio)$/.test(name));
  assert.deepEqual(plainNames.sort(), contract.map(([name]) => name).sort());
  for (const name of Object.keys(sky.f64)) {
    assert.ok(plainNames.includes(name.replace(/_(f32|ratio)$/, '')), `${name} has no plain function`);
  }
  for (const [name, args, keys, legacy] of contract) {
    assert.equal(typeof sky.f64[name], 'function', name);
    const raw = Array.from(sky.call(name, args));
    const expected = keys ? Object.fromEntries(keys.map((key, i) => [key, raw[i]])) : raw[0];
    assert.deepEqual(sky.f64[name](...args), expected, name);
    if (legacy) {
      assert.equal(typeof sky[legacy], 'function', legacy);
      const events = keys?.[0] === 'rise';
      const old = keys ? Object.fromEntries(keys.slice(0, events ? 3 : keys.length)
        .map((key, i) => [camel(key), events && !raw[i + 3] ? null : raw[i]])) : raw[0];
      assert.deepEqual(sky[legacy](...args), old, legacy);
    }
    for (const bad of [[], [...args, 0]]) {
      assert.throws(() => sky.f64[name](...bad), e => e instanceof SkyError && e.code === 100, name);
    }
    for (let i = 0; i < args.length; i++) {
      const bad = args.map((value, index) => index === i ? 'bad' : value);
      assert.throws(() => sky.f64[name](...bad), TypeError, `${name}: argument ${i}`);
    }
  }
  // Given absent polar events, numeric results keep NaN and zero flags; legacy keeps null.
  const polarArgs = [sky.julianDay(2024, 6, 21), dt, Math.PI / 2, 0];
  const polar = sky.f64.sun_rise_set(...polarArgs);
  assert.equal(polar.has_rise, 0);
  assert.equal(polar.has_set, 0);
  assert.ok(Number.isNaN(polar.rise) && Number.isNaN(polar.set));
  assert.equal(sky.sunRiseSet(...polarArgs).rise, null);
  assert.throws(() => sky.f64.julian_day(2024, 13, 1), e =>
    e instanceof SkyError && e.code === 513 && e.kind === 1 && e.position === 1 &&
    e.field === 'month' && e.reason.length > 0);
  for (const name of ['day_of_year', 'julian_day', 'gregorian_easter', 'equinox_solstice']) {
    const args = contract.find(row => row[0] === name)[1];
    for (const value of [2024.5, NaN, Infinity, 2147483648]) {
      assert.throws(() => sky.f64[name](value, ...args.slice(1)), e => e instanceof SkyError && e.code === 100);
    }
  }
  // Given a legacy callback, the original member remains callable with its old result map.
  const body = () => ({ rightAscension: 1.2, declination: -0.3, standardAltitude: -0.01 });
  const events = sky.riseTransitSet(jd, dt, 0.5, 0.7, body);
  assert.deepEqual(Object.keys(events), ['rise', 'transit', 'set']);
  const cause = new Error('callback failed');
  assert.throws(() => sky.riseTransitSet(jd, dt, 0.5, 0.7, () => { throw cause; }),
    e => e instanceof SkyError && e.cause === cause);

  // Given generated fixtures, numeric calls retain oracle tolerances and documented errors.
  await checkF64Fixtures(sky, contract);

  // Given TypeScript consumers, every exact signature and result shape must type-check.
  const lines = [
    `import type { Sky, Measurement, MeasuredFields, MeasuredSingle } from ${JSON.stringify(fileURLToPath(new URL('../js/sky.js', import.meta.url)))};`,
    'declare const sky: Sky;',
    'type Equal<A, B> = (<T>() => T extends A ? 1 : 2) extends (<T>() => T extends B ? 1 : 2) ? true : false;',
    'type Check<T extends true> = T;',
    `type Surface = Check<Equal<Exclude<keyof Sky['f64'], \`\${string}_f32\` | \`\${string}_ratio\`>, ${contract.map(([name]) => JSON.stringify(name)).join(' | ')}>>;`,
  ];
  for (const [name, args, keys, legacy] of contract) {
    const result = keys ? `{ ${keys.map(key => `${key}: number`).join('; ')} }` : 'number';
    const params = args.map((_, i) => `a${i}: number`).join(', ');
    // Measured names have the plain signature first, then the measured overload.
    const measured = MEASURED[name];
    const overloads = (plain, mresult, ptype) => measured
      ? `{ (${plain}): ${ptype}; (${args.map((_, i) => `a${i}: number${i >= measured.pre ? ' | Measurement' : ''}`).join(', ')}): ${mresult} }`
      : `(${plain}) => ${ptype}`;
    const measuredResult = (r, camelCase = false) => (measured?.outputs
      ? `MeasuredFields<{ ${measured.outputs.map(o => `${camelCase ? camel(o) : o}: number`).join('; ')} }>`
      : keys ? `MeasuredFields<${r}>` : 'MeasuredSingle');
    lines.push(`type Sig_${name} = Check<Equal<Sky['f64']['${name}'], ${overloads(params, measuredResult(result), result)}>>;`);
    lines.push(`const out_${name}: ${result} = sky.f64.${name}(${args.join(', ')});`);
    lines.push('// @ts-expect-error missing arguments', `sky.f64.${name}();`);
    lines.push('// @ts-expect-error extra arguments', `sky.f64.${name}(${[...args, 0].join(', ')});`);
    for (let i = 0; i < args.length; i++) {
      const bad = args.map((arg, j) => i === j ? '"bad"' : String(arg));
      lines.push('// @ts-expect-error incompatible argument', `sky.f64.${name}(${bad.join(', ')});`);
    }
    if (legacy) {
      const events = keys?.[0] === 'rise';
      const old = keys ? `{ ${keys.slice(0, events ? 3 : keys.length)
        .map(key => `${camel(key)}: number${events ? ' | null' : ''}`).join('; ')} }` : 'number';
      lines.push(`type Old_${name} = Check<Equal<Sky['${legacy}'], ${overloads(params, measuredResult(old, true), old)}>>;`);
      lines.push(`const old_${name}: ${old} = sky.${legacy}(${args.join(', ')});`);
    }
  }
  lines.push(`type Callback = Check<Equal<Sky['riseTransitSet'], (a: number, b: number, c: number, d: number, body: (jd: number) => { rightAscension: number; declination: number; standardAltitude: number }) => { rise: number | null; transit: number | null; set: number | null }>>;`);
  lines.push('sky.riseTransitSet(2451545, 63.8, 0.5, 0.7, jd => ({ rightAscension: jd, declination: 0, standardAltitude: 0 }));');
  lines.push('// @ts-expect-error callback must return the original state shape', 'sky.riseTransitSet(2451545, 63.8, 0.5, 0.7, () => 1);');
  const dir = new URL('../../target/wasm/', import.meta.url);
  await mkdir(dir, { recursive: true });
  const consumer = new URL('f64-consumer.ts', dir);
  await writeFile(consumer, lines.join('\n') + '\n');
  execFileSync('tsc', ['--strict', '--noEmit', '--target', 'ES2022', '--module', 'NodeNext', '--moduleResolution', 'NodeNext', fileURLToPath(consumer)], { stdio: 'inherit', timeout: 30000 });
  const elapsed = performance.now() - start;
  assert.ok(elapsed < 60000, 'numeric contract acceptance test must finish under one minute');
  console.log(`f64 wrapper: 49 runtime/declaration contracts, 27 legacy members, error and polar checks pass (${Math.round(elapsed)} ms)`);
}
