// Table calls: each row has the scalar bits; a bad row is NaN and the first one is reported. Usage: node batch.mjs <module.wasm>
import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import { load, SkyError } from '../js/sky.js';

const sky = await load(await readFile(process.argv[2]));
const bits = v => new BigUint64Array(Float64Array.of(v).buffer)[0];
const cases = [
  ['mean_obliquity_batch', 'mean_obliquity', [x => 2451545 + 10 * x]],
  ['greenwich_mean_sidereal_time_batch', 'greenwich_mean_sidereal_time', [x => 2451545 + 10 * x]],
  ['illuminated_fraction_batch', 'illuminated_fraction', [x => 0.01 * x]],
  ['tt_from_ut1_batch', 'tt_from_ut1', [x => 2451545 + 10 * x, x => 64 + x]],
  ['ut1_from_tt_batch', 'ut1_from_tt', [x => 2451545 + 10 * x, x => 64 + x]],
];
for (const [batchName, scalarName, makers] of cases) {
  for (const rows of [0, 1, 64, 65]) {
    const columns = makers.map(make => Float64Array.from({ length: rows }, (_, i) => make(i)));
    const { values, error } = sky.batch[batchName](...columns);
    assert.equal(error, null);
    assert.equal(values.length, rows);
    for (let i = 0; i < rows; i++) {
      assert.equal(bits(values[i]), bits(sky.f64[scalarName](...columns.map(c => c[i]))), `${batchName} row ${i}`);
    }
  }
  const columns = makers.map((make, k) => Float64Array.from({ length: 3 }, (_, i) => (k === 0 && i === 1 ? NaN : make(i))));
  const { values, error } = sky.batch[batchName](...columns);
  assert.ok(Number.isNaN(values[1]) && !Number.isNaN(values[0]) && !Number.isNaN(values[2]));
  assert.equal(error.index, 1);
  assert.ok(error.error instanceof SkyError);
  assert.equal(bits(values[2]), bits(sky.f64[scalarName](...columns.map(c => c[2]))));
}
assert.throws(() => sky.batch.tt_from_ut1_batch([1], [1, 2]), RangeError);
console.log('wasm batch: 5 calls, lengths 0/1/64/65 equal scalar bits, first bad row reported');
