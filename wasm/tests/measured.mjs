// Acceptance test of the same-name measured calls. Usage: node measured.mjs <module.wasm>
// Given / When / Then scenarios: plain compatibility, reference results, variance and correlations,
// invalid inputs, limits and corners, jumps. Each runs in well under one second.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, SkyError } from '../js/sky.js';
import { MEASURED } from '../js/measured-table.js';

const start = performance.now();
const sky = await load(await readFile(process.argv[2]));
const bits = v => { const b = new DataView(new ArrayBuffer(8)); b.setFloat64(0, v); return b.getBigUint64(0); };
const close = (a, b, tol, what) => assert.ok(Math.abs(a - b) <= tol * Math.max(1, Math.abs(b)), `${what}: ${a} vs ${b}`);
const warned = [];
const realWarn = console.warn;
console.warn = message => { warned.push(String(message)); };

// Scenario: Plain JavaScript compatibility. Given numbers only, the result is the plain result, bit for bit.
{
  assert.equal(Object.keys(MEASURED).length, 42);
  assert.equal(bits(sky.deltaT(2024.5)), bits(sky.call('delta_t', [2024.5])[0]));
  assert.equal(bits(sky.f64.delta_t(2024.5)), bits(sky.call('delta_t', [2024.5])[0]));
  assert.deepEqual(Object.keys(sky.sunPosition(2460000.5)), ['trueLongitude', 'apparentLongitude', 'distance', 'rightAscension', 'declination']);
  assert.throws(() => sky.deltaT('x'), TypeError);
  assert.throws(() => sky.f64.delta_t(NaN), e => e instanceof SkyError && e.code === 257);
  assert.throws(() => sky.f64.delta_t(), e => e instanceof SkyError && e.code === 100);
}

// Scenario: JavaScript reference results. Given the reference table, gradients agree and values keep the plain bits.
{
  const text = await readFile(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8');
  const rows = text.split('\n').filter(l => l && !l.startsWith('#')).slice(1).map(l => l.split('\t'));
  assert.ok(rows.length >= 20);
  for (const [name, outIndex, ...rest] of rows) {
    const n = MEASURED[name].inputs.length;
    const xs = rest.slice(0, 4).filter(v => v !== '').map(Number);
    const gs = rest.slice(4, 8).filter(v => v !== '').map(Number);
    assert.equal(xs.length, n);
    const u = xs.map((_, i) => 0.001 * (i + 1));
    const plain = sky.f64[name](...xs);
    // Mixed: the first input as a record, the second exact, the others records.
    const mixed = xs.map((x, i) => (i === 1 ? x : { value: x, stdDev: u[i] }));
    const result = sky.f64[name](...mixed);
    const key = typeof plain === 'number' ? null : Object.keys(plain)[Number(outIndex)];
    const field = key === null ? result : result[key];
    assert.equal(bits(field.value), bits(key === null ? plain : plain[key]), `${name} value bits`);
    gs.forEach((g, i) => close(field.gradient[i], g, 1e-9, `${name} g${i}`));
    const variance = field.gradient.reduce((sum, g, i) => sum + (g * (i === 1 ? 0 : u[i])) ** 2, 0);
    close(field.stdDev, Math.sqrt(variance), 1e-12, `${name} stdDev`);
    // All-exact inputs: zero deviation, same gradient.
    const exact = sky.f64[name](...xs.map(x => ({ value: x, stdDev: 0 })));
    const exactField = key === null ? exact : exact[key];
    assert.equal(exactField.stdDev, 0);
    gs.forEach((g, i) => close(exactField.gradient[i], g, 1e-9, `${name} exact g${i}`));
  }
  // Temperature difference: the refraction gradient with respect to temperature is the reference slope.
  const r = sky.f64.refraction_from_apparent(0.2, 1010, { value: 10, stdDev: 2 });
  const h = 1e-3;
  const slope = (sky.f64.refraction_from_apparent(0.2, 1010, 10 + h) - sky.f64.refraction_from_apparent(0.2, 1010, 10 - h)) / (2 * h);
  close(r.gradient[2], slope, 1e-6, 'temperature slope');
  close(r.stdDev, Math.abs(slope) * 2, 1e-6, 'temperature stdDev');
}

// Scenario: JavaScript variance and correlations.
{
  // Given independent measurements, the identity correlation is the default.
  const r = sky.f64.tt_from_ut1({ value: 2460000.5, stdDev: 0.5 }, { value: 69, stdDev: 0.25 });
  const [g0, g1] = r.gradient;
  close(r.stdDev ** 2, (g0 * 0.5) ** 2 + (g1 * 0.25) ** 2, 1e-12, 'independent variance');
  // Given a correlated example, the user combines the gradient with the supplied correlation.
  const u = [0.5, 0.25];
  const rho = [[1, -1], [-1, 1]];
  let variance = 0;
  [g0, g1].forEach((gi, i) => [g0, g1].forEach((gj, j) => { variance += gi * gj * u[i] * u[j] * rho[i][j]; }));
  close(variance, (g0 * 0.5 - g1 * 0.25) ** 2, 1e-12, 'correlated variance');
  assert.ok(variance < r.stdDev ** 2);
}

// Scenario: JavaScript invalid inputs.
{
  class Uncertain { constructor() { this.nominal = 1; this.std_dev = 0.1; } }
  assert.throws(() => sky.f64.delta_t(new Uncertain()), e => e instanceof TypeError && /correlation/.test(e.message));
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(() => sky.f64.delta_t({ value: 2000, stdDev: bad }),
      e => e instanceof SkyError && e.field === 'std_dev' && e.code === 257 && e.position === 0);
  }
  assert.throws(() => sky.f64.delta_t({ value: 1e9, stdDev: 1 }), e => e instanceof SkyError && e.field === 'year');
  assert.throws(() => sky.f64.delta_t({ value: 2000 }), TypeError);
  assert.throws(() => sky.julianDay({ value: 2024, stdDev: 0 }, 6, 21), TypeError);
}

// Scenario: JavaScript limits and corners.
{
  warned.length = 0;
  const near = sky.f64.geocentric_observer({ value: 1.5707, stdDev: 0.01 }, 100);
  assert.ok(near.warnings.length >= 1 && near.warnings.every(w => w.kind === 'near_limit' && w.input === 'latitude'));
  assert.equal(warned.length, 1);
  assert.match(warned[0], /near_limit.*latitude/);
  // An interior input has no warning.
  assert.deepEqual(sky.f64.geocentric_observer({ value: 0.5, stdDev: 0.001 }, 100).warnings, []);
  // The all-exact case keeps the gradient and a zero deviation.
  const exact = sky.f64.refraction_from_apparent({ value: 0.2, stdDev: 0 }, { value: 1010, stdDev: 0 }, { value: 10, stdDev: 0 });
  assert.equal(exact.stdDev, 0);
  assert.equal(exact.gradient.length, 3);
}

// Scenario: JavaScript jumps.
{
  // Given a seam of delta_t within two deviations, the only output is lost: an error.
  assert.throws(() => sky.f64.delta_t({ value: 1900, stdDev: 1e-9 }), e => e instanceof SkyError && e.code === 8);
  // Given the zenith, every output of the horizontal conversion is lost: an error.
  assert.throws(() => sky.f64.equatorial_to_horizontal({ value: 0, stdDev: 0.01 }, 0.5, 0.5), e => e instanceof SkyError && e.code === 8);
}

// Scenario: event functions. Given a start day with an uncertainty, the event time keeps the plain bits and has a deviation.
{
  const jd = 2460000.5;
  for (const name of ['next_moon_quarter', 'next_moon_apsis', 'next_moon_node', 'next_lunar_eclipse', 'next_solar_eclipse']) {
    const plain = sky.f64[name](jd);
    const got = sky.f64[name]({ value: jd, stdDev: 0.01 });
    assert.deepEqual(Object.keys(got), ['jd_tt', 'warnings', 'unavailable'], name);
    assert.equal(bits(got.jd_tt.value), bits(plain.jd_tt), `${name} value bits`);
    assert.ok(got.jd_tt.stdDev >= 0 && Number.isFinite(got.jd_tt.gradient[0]), `${name} deviation`);
    assert.equal(sky.f64[name]({ value: jd, stdDev: 0 }).jd_tt.stdDev, 0, `${name} exact input`);
    // Given a negative deviation, the call fails with an invalid input error.
    assert.throws(() => sky.f64[name]({ value: jd, stdDev: -1 }), e => e instanceof SkyError, `${name} invalid`);
  }
  assert.deepEqual(Object.keys(sky.nextMoonQuarter({ value: jd, stdDev: 0.01 })), ['jdTt', 'warnings', 'unavailable']);
  const orbit = [2451545, 0.5, 0.07, 0.387, 0.2];
  const plain = sky.nextApsisKepler(jd, 1, ...orbit);
  const got = sky.nextApsisKepler({ value: jd, stdDev: 0.01 }, 1, ...orbit);
  assert.equal(bits(got.jdTt.value), bits(plain.jdTt));
  assert.equal(bits(got.distance.value), bits(plain.distance));
  assert.throws(() => sky.nextApsisKepler({ value: jd, stdDev: -1 }, 1, ...orbit), e => e instanceof SkyError);
}

console.warn = realWarn;
const elapsed = performance.now() - start;
assert.ok(elapsed < 60000, 'measured acceptance test must finish under one minute');
console.log(`measured: plain, reference, variance, invalid, limits and jump scenarios pass (${Math.round(elapsed)} ms)`);
