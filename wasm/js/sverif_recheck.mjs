// Copyright (c) 2026 Kevin J. Rice
// SVERIF F2 (D5.2, D5.3, D5.7, D5.11): every declared wasm operation against the Rust declarations.
// Units are part of the names (Km, M, Hpa, C, jdTt, jdUt1): equal names are equal units.
// Usage: node wasm/js/sverif_recheck.mjs <module.wasm>
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { performance } from 'node:perf_hooks';
import { KIND, load } from './sky.js';

const started = performance.now();
const root = new URL('../../', import.meta.url);
const read = path => readFileSync(new URL(path, root), 'utf8');
const fold = name => name.replaceAll('_', '').toLowerCase();
const names = (pattern, text) => [...text.matchAll(pattern)].map(match => fold(match[1]));

const rust = new Map(), structs = new Map();
for (const file of readdirSync(new URL('src/', root)).filter(name => name.endsWith('.rs'))) {
  const text = read(`src/${file}`);
  for (const [, name, params, result] of text.matchAll(/^pub (?:const )?fn (\w+)(?:<[^(]*>)?\(([\s\S]*?)\)\s*->\s*Result<([\s\S]*?), Error>/gm)) {
    rust.set(name, { params: names(/(?:^|,)\s*(\w+)\s*:/g, params), result });
  }
  for (const [, name, body] of text.matchAll(/^pub struct (\w+) \{([\s\S]*?)^\}/gm)) {
    structs.set(name, names(/^\s*pub (\w+):/gm, body));
  }
}
const cHeader = read('capi/include/ricemath_sky.h');
// Bound in C and wasm with callbacks or flat structs, so the generic shape checks below cannot read
// them. The C and wasm binding tests compare their results with Rust;
// wasm/tests/sun_times.mjs checks every field of the sun_times record.
const sunTimes = rust.get('sun_times');
assert.ok(sunTimes, 'sun_times is a public Rust function');
const byHand = ['constellation_at', 'constellation_at_b1875', 'local_solar_eclipse', 'next_apsis_kepler', 'next_apsis_search', 'planet_transit_search', 'sun_times'];
for (const name of byHand) {
  assert.ok(cHeader.includes(`int32_t rm_sky_${name}(`), `rm_sky_${name}`);
  assert.ok(rust.delete(name), `${name} is not a public Rust function`);
}
// Measured record functions use a separate uncertainty contract.
rust.delete('sun_times_u');
assert.equal(rust.size, 50);

// The C header takes the Rust argument names, in order, ahead of its output pointers.
const header = read('capi/include/ricemath_sky.h');
for (const [name, { params }] of rust) {
  const found = new RegExp(`^int32_t rm_sky_${name}\\((.*)\\);$`, 'm').exec(header);
  assert.ok(found, `rm_sky_${name}`);
  const inputs = found[1].split(', ').filter(p => !p.includes('*') && !p.startsWith('rm_sky_body_fn'));
  const wanted = params.filter(p => p !== 'body');
  assert.deepEqual(inputs.map(p => fold(p.split(' ').at(-1))), wanted, `rm_sky_${name} arguments`);
}

// The forms of this language come with its own task; orphan forms still fail.
const headerNames = [...header.matchAll(/^(?:int32_t |const char \*)rm_sky_(\w+)\(.*\);$/gm)].map(m => m[1]);
const plainSet = new Set(headerNames);
const plainHeaderNames = headerNames.filter(name => !['_f32', '_ratio', '_i64'].some(s => name.endsWith(s) && plainSet.has(name.slice(0, -s.length))));
assert.equal(plainHeaderNames.length, 53 + byHand.length);

const dts = read('wasm/js/sky.d.ts');
const f64 = dts.split('export interface F64 {')[1].split('\n}')[0];
const object = dts.split('export interface Sky {')[1].split('\n}')[0];
/** Fields of one declared TypeScript interface, inherited fields included. */
function fields(name) {
  const [, base, body] = new RegExp(`interface ${name}(?: extends (\\w+))? \\{([\\s\\S]*?)\\}`).exec(dts);
  return [...(base ? fields(base) : []), ...names(/(\w+):/g, body)];
}
// The plain signature is the first overload of a name; the measured overload after it is not a plain contract.
const declarations = text => [...text.matchAll(/^ {2}(\w+)\((.*)\): (.+);$/gm)]
  .filter(([, name], at, all) => all.findIndex(row => row[1] === name) === at)
  .map(([, name, params, result]) => ({ name, params: names(/(?:^|, )(\w+):/g, params), result }));
const sorted = list => [...list].sort();
// sunTimes accepts named inputs and a record, so check its shape outside the positional contracts.
assert.deepEqual(fields('SunTimesInput'), sunTimes.params);
assert.deepEqual(fields('SunTimes'), structs.get('SunTimes'));
assert.ok(declarations(object).some(d => d.name === 'sunTimes' && d.params.join() === 'input' && d.result === 'SunTimes'));
assert.match(object, /sunTimes\(input: SunTimesInput\): SunTimes;/);
assert.match(header, /rm_sky_sun_times\(int32_t year, int32_t month, int32_t day, double utc_offset_hours, double latitude_deg, double longitude_deg, rm_sky_sun_times_values \*out, rm_sky_error_detail \*detail\);/);

const eventFields = ['rise', 'transit', 'set'];
const tupleFields = { gregorian_easter: ['month', 'day'], lunar_shadow_radii: ['umbra', 'penumbra'] };

// F64: numeric ABI. rise_transit_set takes a function and is declared on Sky only.
const numeric = declarations(f64);
assert.deepEqual(sorted(numeric.map(d => d.name)), sorted([...rust.keys()].filter(n => n !== 'rise_transit_set')));
for (const { name, params, result } of numeric) {
  const want = rust.get(name);
  assert.deepEqual(params, want.params, `f64.${name} arguments`);
  if (want.result === 'f64' || want.result === 'u32') {
    assert.equal(result, 'number', `f64.${name} result`);
    continue;
  }
  const shape = names(/(\w+):/g, result);
  let expected = tupleFields[name]?.map(fold) ?? structs.get(want.result);
  if (want.result === 'DayEvents') expected = [...eventFields, ...eventFields.map(n => `has${n}`)];
  assert.deepEqual(shape, expected, `f64.${name} fields`);
}

// Sky: camelCase members with object results.
const snake = name => name.replace(/[A-Z]/g, letter => `_${letter.toLowerCase()}`);
const declared = declarations(object).filter(d => d.name !== 'call');
const members = declared.filter(d => !byHand.includes(snake(d.name)));
assert.equal(members.length, 27);
assert.deepEqual(sorted(declared.filter(d => !members.includes(d)).map(d => snake(d.name))), byHand);
for (const { name, params, result } of members) {
  const want = rust.get(snake(name));
  assert.ok(want, `Sky.${name} has no Rust function`);
  assert.deepEqual(params, want.params, `Sky.${name} arguments`);
  if (result === 'number') assert.equal(want.result, 'f64', `Sky.${name} result`);
  else assert.deepEqual(sorted(fields(result)), sorted(structs.get(want.result)), `Sky.${name} fields`);
}

// The crosswalk columns state what these declarations hold.
const report = read('docs/sverif/report.md').split('## D5.7 crosswalk')[1].split('\n');
const columns = report.find(line => line.startsWith('| function')).split('|').map(cell => cell.trim());
for (const line of report.filter(row => row.startsWith('| `'))) {
  const cells = line.split('|').map(cell => cell.trim());
  const name = cells[1].replaceAll('`', '');
  const status = present => (present ? 'exposed' : 'missing');
  assert.equal(cells[columns.indexOf('wasm F64')], status(numeric.some(d => d.name === name)), name);
  assert.equal(cells[columns.indexOf('wasm Sky')], status(declared.some(d => snake(d.name) === name)), name);
}

// The module itself: declared operations exist, argument count and error kind 3 agree.
const sky = await load(readFileSync(process.argv[2]));
assert.deepEqual(sorted(sky.functionNames), sorted([...rust.keys(), ...byHand]));
for (const name of rust.keys()) assert.ok(name === 'rise_transit_set' || typeof sky.f64[name] === 'function', name);
for (const { name } of declared) assert.equal(typeof sky[name], 'function', name);
assert.equal(KIND.NO_CONVERGENCE, 3);
const kind = new Uint8Array(sky.exports.memory.buffer, sky.exports.rm_sky_wasm_kind_name(3));
assert.equal(new TextDecoder().decode(kind.subarray(0, kind.indexOf(0))), 'no_convergence');

// Independent triangle references also cross both public wasm call surfaces.
let conjunctionRows = 0;
for (const line of read('tests/sverif/generated/conjunction.tsv').split('\n')) {
  if (!line || line.startsWith('#') || line.startsWith('elongation')) continue;
  const [elongation, sun, moon, expected, tolerance] = line.split('\t').map(Number);
  assert.ok(Math.abs(sky.phaseAngle(elongation, sun, moon) - expected) <= tolerance, line);
  assert.ok(Math.abs(sky.f64.phase_angle(elongation, sun, moon) - expected) <= tolerance, line);
  conjunctionRows++;
}
assert.equal(conjunctionRows, 77);

const elapsed = performance.now() - started;
assert.ok(elapsed < 5000, `took ${elapsed} ms`);
console.log(`sverif_recheck.mjs: ${numeric.length} numeric and ${members.length} object operations, ${elapsed.toFixed(1)} ms`);
