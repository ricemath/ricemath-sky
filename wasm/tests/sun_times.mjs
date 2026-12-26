// Checks sky.sunTimes against the worked examples and the error of the package. Usage: node sun_times.mjs <module.wasm>
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, SkyError } from '../js/sky.js';

const sky = await load(await readFile(process.argv[2]));
const near = (got, want, tol) => assert.ok(Math.abs(got - want) <= tol, `${got} is not within ${tol} of ${want}`);

const london = sky.sunTimes({ year: 2026, month: 6, day: 21, utcOffsetHours: 1, latitudeDeg: 51.5, longitudeDeg: -0.1 });
const want = { sunrise: 4.717027, noon: 13.037207, sunset: 21.357295, dayLength: 16.640268, civilDawn: 3.921063, civilDusk: 22.153225, nauticalDawn: 2.67748, nauticalDusk: 23.396688 };
for (const [key, value] of Object.entries(want)) near(london[key], value, 1e-4);
assert.equal(london.astronomicalDawn, null);
assert.equal(london.astronomicalDusk, null);
assert.equal(london.kind, 'normal');

const tromso = sky.sunTimes({ year: 2026, month: 12, day: 21, utcOffsetHours: 1, latitudeDeg: 69.65, longitudeDeg: 18.96 });
assert.equal(tromso.sunrise, null);
assert.equal(tromso.sunset, null);
near(tromso.noon, 11.7034, 1e-4);
near(tromso.civilDawn, 9.520183, 1e-4);
near(tromso.astronomicalDusk, 16.934894, 1e-4);
assert.equal(tromso.dayLength, 0);
assert.equal(tromso.kind, 'polarNight');

// The wrapper gives the same bits as the numeric call.
const flat = sky.call('sun_times', [2026, 6, 21, 1, 51.5, -0.1]);
assert.equal(london.sunrise, flat[0]);
assert.equal(london.deltaT, flat[20]);

const bad = { year: 2026, month: 6, day: 21, utcOffsetHours: 1, latitudeDeg: 51.5, longitudeDeg: -0.1 };
for (const [key, field] of [['month', 'month'], ['latitudeDeg', 'latitude_deg'], ['utcOffsetHours', 'utc_offset_hours']]) {
  // A whole-number input (month) that is not a whole number is a bad call, as for julianDay.
  for (const value of key === 'month' ? [13, 0, -1] : [1e9, NaN, Infinity]) {
    assert.throws(() => sky.sunTimes({ ...bad, [key]: value }), error => error instanceof SkyError && error.field === field);
  }
}
assert.throws(() => sky.sunTimes(1), TypeError);
assert.throws(() => sky.sunTimes({ ...bad, day: '21' }), TypeError);
console.log('sun_times wasm checks passed');
