// Number forms of the JavaScript package: one example call per form, the limits and the coverage.
// Run: node wasm/tests/number-forms.mjs target/wasm/ricemath_sky_wasm.wasm
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { load, SkyError, KIND } from '../js/sky.js';
import { EXAMPLES, NO_FORM } from './number-forms-table.mjs';

const root = new URL('../../', import.meta.url);
const sky = await load(readFileSync(process.argv[2] ?? fileURLToPath(new URL('target/wasm/ricemath_sky_wasm.wasm', root))));

/** The same tree with each number rounded to single precision. */
function rounded(value) {
  if (typeof value === 'number') return Math.fround(value);
  if (Array.isArray(value)) return value.map(rounded);
  if (value !== null && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, rounded(v)]));
  return value;
}

/** A decimal text as an exact ratio. */
function ratioOf(text) {
  const [mantissa, exponent = '0'] = text.split('e');
  const scale = BigInt(exponent);
  const base = ratioOf1(mantissa);
  return scale >= 0n ? { num: base.num * 10n ** scale, den: base.den } : { num: base.num, den: base.den * 10n ** -scale };
}
function ratioOf1(text) {
  const [whole, fraction = ''] = text.replace(/^-/, '').split('.');
  const den = 10n ** BigInt(fraction.length);
  const num = BigInt(whole + fraction);
  return { num: text.startsWith('-') ? -num : num, den };
}

const forms = (snake, camel) => [[sky.f64, snake, `${snake}_f32`, `${snake}_ratio`], [sky, camel, `${camel}F32`, `${camel}Ratio`]];

for (const [snake, camel, args, real, flags, exact] of EXAMPLES) {
  assert.ok(args !== null, `${snake}: the table has no numeric example`);
  for (const [target, plainName, f32Name, ratioName] of forms(snake, camel)) {
    const plain = target[plainName];
    if (typeof plain !== 'function') continue;
    const wrap = values => (flags.includes('object')
      ? [Object.fromEntries(['year', 'month', 'day', 'utcOffsetHours', 'latitudeDeg', 'longitudeDeg'].map((k, i) => [k, values[i]]))]
      : values);
    const numbers = args.map(Number);
    if (flags.includes('f32')) {
      const single = numbers.map((v, i) => (real[i] ? Math.fround(v) : v));
      assert.deepEqual(target[f32Name](...wrap(numbers)), rounded(plain(...wrap(single))), `${f32Name}`);
    }
    if (flags.includes('ratio')) {
      const given = args.map((text, i) => (real[i] ? ratioOf(text) : Number(text)));
      const result = target[ratioName](...wrap(given.map(v => (typeof v === 'number' ? v : v.den === 1n ? v.num : v))));
      if (exact) {
        assert.equal(typeof result.num, 'bigint');
        assert.ok(result.den > 0n);
      } else {
        assert.deepEqual(result, plain(...wrap(numbers)), `${ratioName}`);
      }
    }
  }
}

// Exact forms, against an independent calculation with whole numbers.
assert.deepEqual(sky.ttFromUt1Ratio(2451545n, 64n), { num: 2451545n * 1350n + 1n, den: 1350n });
assert.deepEqual(sky.ut1FromTtRatio(2451545n, { num: 64n, den: 1n }), { num: 2451545n * 1350n - 1n, den: 1350n });
assert.deepEqual(sky.ttFromUt1Ratio({ num: 1n, den: 2n }, 0n), { num: 1n, den: 2n });
assert.deepEqual(sky.f64.tt_from_ut1_ratio({ num: -2n, den: -4n }, 0n), { num: 1n, den: 2n });

function kindOf(fn) {
  try { fn(); } catch (error) { assert.ok(error instanceof SkyError, String(error)); return error.kind; }
  return null;
}
// 2^53 + 1 is not a double: an error. 2^53 is exact.
assert.equal(kindOf(() => sky.angularSeparationRatio(2n ** 53n + 1n, 0n, 0n, 0n)), KIND.INVALID_INPUT);
assert.equal(kindOf(() => sky.f64.angular_separation_ratio(2n ** 53n, 0n, 0n, 0n)), null);
assert.equal(kindOf(() => sky.angularSeparationRatio({ num: 2n ** 53n + 1n, den: 2n }, 0n, 0n, 0n)), null);
assert.equal(kindOf(() => sky.meanObliquityRatio(2n ** 63n)), KIND.INVALID_INPUT);
assert.equal(kindOf(() => sky.meanObliquityRatio(-(2n ** 63n) - 1n)), KIND.INVALID_INPUT);
// A zero denominator is an error, also in an exact form.
assert.equal(kindOf(() => sky.meanObliquityRatio({ num: 1n, den: 0n })), KIND.INVALID_INPUT);
assert.equal(kindOf(() => sky.ttFromUt1Ratio(1n, { num: 1n, den: 0n })), KIND.INVALID_INPUT);
assert.equal(new SkyError(0, '').position, -1);
// The position of the argument is in the error.
try { sky.ttFromUt1Ratio(1n, { num: 1n, den: 0n }); } catch (error) { assert.equal(error.position, 1); }
// An exact result outside int64 is an error.
assert.equal(kindOf(() => sky.ttFromUt1Ratio({ num: 2n ** 63n - 1n, den: 1n }, 1n)), KIND.NO_VALUE);
// A number is not a ratio.
assert.throws(() => sky.meanObliquityRatio(1), TypeError);
assert.throws(() => sky.meanObliquityF32('1'), TypeError);
// A value above the range of f32 is an error, as input and as result.
assert.equal(kindOf(() => sky.meanObliquityF32(1e39)), KIND.NO_VALUE);
assert.equal(kindOf(() => sky.f64.delta_t_f32(-1e39)), KIND.NO_VALUE);
assert.equal(sky.meanObliquityF32(2451545.1), rounded(sky.meanObliquity(Math.fround(2451545.1))));

// Coverage: each form of the list is here, or its page says why not.
const readme = readFileSync(new URL('wasm/js/README.md', root), 'utf8');
const section = readme.slice(readme.indexOf('## Number types'));
assert.ok(section.startsWith('## Number types'), 'README.md has no section Number types');
const table = readFileSync(new URL('docs/number-forms.tsv', root), 'utf8').trim().split('\n').slice(1).map(line => line.split('\t'));
const have = new Map(EXAMPLES.map(row => [row[0], row]));
for (const [, name, , f32, , ratio] of table) {
  if (f32 === '-' && ratio === '-') continue;
  const row = have.get(name);
  if (row === undefined) {
    assert.ok(name in NO_FORM || /^(equinox_solstice|day_of_year)$/.test(name) || !(name in sky.f64) && !hasSky(name), `${name}: no form`);
    if (name in NO_FORM) assert.ok(section.includes(name), `${name}: the page does not say why it has no form`);
    continue;
  }
  const [, camel] = row;
  for (const [target, plainName, f32Name, ratioName] of forms(name, camel)) {
    if (typeof target[plainName] !== 'function') continue;
    if (f32 !== '-') assert.equal(typeof target[f32Name], 'function', `${f32Name} is missing`);
    if (ratio !== '-') assert.equal(typeof target[ratioName], 'function', `${ratioName} is missing`);
  }
}
function hasSky(name) {
  return typeof sky[name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase())] === 'function';
}
console.log(`number forms: ${EXAMPLES.length} functions`);
