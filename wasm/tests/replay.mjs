// Replays the native fixture results under Node. Usage: node replay.mjs <module.wasm> < fixture_results.tsv
import { readFile } from 'node:fs/promises';
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';
import { load, SkyError, TWILIGHT } from '../js/sky.js';

const bytes = await readFile(process.argv[2]);
const module = await WebAssembly.compile(bytes);
const imports = WebAssembly.Module.imports(module);
if (imports.length !== 1 || imports[0].module !== 'env' || imports[0].name !== 'rm_sky_host') {
  console.error(`wasm replay FAILED: unexpected imports ${JSON.stringify(imports)}`);
  process.exit(1);
}
const m = await load(module);

const toBits = hex => BigInt('0x' + hex);
const fromHex = text => {
  if (text === '') return [];
  const u = new BigUint64Array(1), f = new Float64Array(u.buffer);
  return text.split(',').map(h => { u[0] = toBits(h); return f[0]; });
};
const bitsOf = values => {
  const f = Float64Array.from(values), u = new BigUint64Array(f.buffer);
  return Array.from(u, v => v.toString(16).padStart(16, '0')).join(',');
};

const ex = m.exports;
const text = address => {
  const b = new Uint8Array(ex.memory.buffer, address);
  return new TextDecoder().decode(b.subarray(0, b.indexOf(0)));
};
const diffs = [];
const seen = new Set();
// Keep the shared 27-function fixture stream compatible with other bindings.
// The gate builds this native example before replay; only this test requests additions.
const target = process.env.CARGO_TARGET_DIR ?? fileURLToPath(new URL('../../target', import.meta.url));
const native = resolve(target, 'debug/examples', process.platform === 'win32' ? 'fixture_results.exe' : 'fixture_results');
const supplemental = execFileSync(native, ['--appended'], { encoding: 'utf8', timeout: 10000 });
const constellationStream = execFileSync(native, ['--constellations'], { encoding: 'utf8', timeout: 10000 });
const lines = [readFileSync(0, 'utf8'), supplemental, constellationStream].flatMap(stream => {
  const entries = stream.split('\n').filter(Boolean);
  const end = entries.pop();
  assert.equal(end, `END ${entries.length}`, 'native replay stream count');
  return entries;
});
let rows = 0;
const endCount = lines.length;
for (const line of lines) {
  if (line.startsWith('END ')) { endCount = Number(line.slice(4)); continue; }
  const [tag, name, id, argText, codeText, resText, field] = line.split('\t');
  if (tag !== 'R') { diffs.push([name, id, 'bad line']); continue; }
  rows++; seen.add(name);
  const number = m.functionNames.indexOf(name);
  if (number < 0) { diffs.push([name, id, 'unknown function']); continue; }
  const args = fromHex(argText);
  let callArgs = args, state = null;
  if (name === 'rise_transit_set') {
    state = { rightAscension: args[4], declination: args[5], standardAltitude: args[6] };
    callArgs = args.slice(0, 4);
  }
  let code, results = [], gotField = '-';
  if (state) {
    // the wrapper registers a handle whose body function returns the 3 extra values
    try {
      m.riseTransitSet(...callArgs, () => state);
      code = 0;
      const n = ex.rm_sky_wasm_result_len(), p = ex.rm_sky_wasm_result_ptr();
      results = Array.from(new Float64Array(ex.memory.buffer, p, n));
    } catch (e) {
      if (!(e instanceof SkyError)) throw e;
      code = e.code; gotField = e.field || '-';
    }
  } else {
    const address = ex.rm_sky_wasm_args(args.length);
    new Float64Array(ex.memory.buffer, address, args.length).set(args);
    code = ex.rm_sky_wasm_call(number);
    if (code === 0) {
      const n = ex.rm_sky_wasm_result_len(), p = ex.rm_sky_wasm_result_ptr();
      results = Array.from(new Float64Array(ex.memory.buffer, p, n));
    } else {
      const d = ex.rm_sky_wasm_detail_ptr();
      gotField = text(d + 48) || '-';
    }
  }
  if (name.startsWith('constellation_at')) {
    const fixed = name === 'constellation_at' ? 3 : 2;
    const boundaries = [];
    for (let i = fixed; i < args.length; i += 4) {
      const label = args[i + 3];
      boundaries.push({ raLow: args[i], raHigh: args[i + 1], decLow: args[i + 2],
        abbreviation: String.fromCharCode(label >> 16, (label >> 8) & 255, label & 255) });
    }
    const fn = name === 'constellation_at' ? m.constellationAt : m.constellationAtB1875;
    if (Number(codeText) === 0) {
      const value = fn(...args.slice(0, fixed), boundaries);
      const packed = value === null ? 0 : [...value].reduce((n, c) => n * 256 + c.charCodeAt(0), 0);
      assert.equal(bitsOf([value === null ? 0 : 1, packed]), resText, `${name} ${id}: Sky bits`);
    } else {
      assert.throws(() => fn(...args.slice(0, fixed), boundaries),
        e => e instanceof SkyError && e.code === Number(codeText), `${name} ${id}: Sky status`);
    }
  }
  if (!state && !name.startsWith('constellation_at')) {
    // Given native Rust results, the packaged f64 namespace must preserve every bit
    // and positioned error, including the snake_case object field order.
    let namedCode = 0, namedResults = [], namedField = '-';
    try {
      const value = m.f64[name](...args);
      namedResults = typeof value === 'number' ? [value] : Object.values(value);
    } catch (error) {
      if (!(error instanceof SkyError)) throw error;
      namedCode = error.code;
      namedField = error.field || '-';
      assert.equal(ex.rm_sky_wasm_result_len(), 0, `${name}: failure clears results`);
    }
    assert.equal(namedCode, code, `${name} ${id}: f64 status`);
    assert.equal(namedField, gotField, `${name} ${id}: f64 detail`);
    assert.equal(bitsOf(namedResults), bitsOf(results), `${name} ${id}: f64 result bits`);
  }
  const want = Number(codeText);
  if (code !== want) { diffs.push([name, id, `code ${code} != ${want}`]); continue; }
  if (code === 0) {
    const wantRes = resText === '-' ? '' : resText;
    if (bitsOf(results) !== wantRes) diffs.push([name, id, 'result bits differ']);
  } else if (gotField !== field) diffs.push([name, id, `field ${gotField} != ${field}`]);
}

const functions = m.functionNames;
// The planet functions, local eclipse and sun_times (a record result) have no scalar fixtures. wasm/src/lib.rs and wasm/tests/sun_times.mjs compare them with Rust.
const noFixtures = new Set(['next_apsis_kepler', 'next_apsis_search', 'planet_transit_search', 'local_solar_eclipse', 'sun_times']);
for (const f of functions) if (!noFixtures.has(f) && !seen.has(f)) diffs.push([f, '-', 'no R line']);
if (endCount !== rows) diffs.push(['-', '-', `R lines ${rows} != END ${endCount}`]);
if (diffs.length) {
  console.error(`wasm replay FAILED: ${diffs.length} differences`);
  for (const d of diffs.slice(0, 20)) console.error(d.join('\t'));
  process.exit(1);
}

// wrapper checks
const call = (name, a) => Array.from(m.call(name, a));
let checks = 0;
const check = fn => { fn(); checks++; };
const jd = m.julianDay(2024, 6, 21);
const latitude = 51.48 * (3.141592653589793 / 180.0);
check(() => assert.equal(jd, call('julian_day', [2024, 6, 21])[0]));
const delta = m.deltaT(2024.5);
const tt = m.ttFromUt1(jd, delta);
check(() => assert.deepEqual(Object.values(m.sunPosition(tt)), call('sun_position', [tt])));
const ev = (v, r) => [r[3] ? r[0] : null, r[4] ? r[1] : null, r[5] ? r[2] : null].every((x, i) => x === Object.values(v)[i]);
check(() => assert.ok(ev(m.sunRiseSet(jd, delta, latitude, 0), call('sun_rise_set', [jd, delta, latitude, 0]))));
check(() => assert.ok(ev(m.twilight(jd, delta, latitude, 0, TWILIGHT.ASTRONOMICAL), call('twilight', [jd, delta, latitude, 0, 2]))));
check(() => assert.equal(m.twilight(jd, delta, latitude, 0, TWILIGHT.ASTRONOMICAL).rise, null));
const q = call('next_moon_quarter', [tt]);
check(() => assert.deepEqual(Object.values(m.nextMoonQuarter(tt)), q));
const sun = m.sunPosition(tt);
const body = () => ({ rightAscension: sun.rightAscension, declination: sun.declination, standardAltitude: -0.014835 });
const rts = m.riseTransitSet(jd, delta, latitude, 0, body);
check(() => assert.ok(ev(rts, (() => { m.riseTransitSet(jd, delta, latitude, 0, body); const p = ex.rm_sky_wasm_result_ptr(); return Array.from(new Float64Array(ex.memory.buffer, p, ex.rm_sky_wasm_result_len())); })())));
check(() => assert.throws(() => m.julianDay(2024, 13, 1), e => e instanceof SkyError && e.code === 513 && e.field === 'month'));
const rowsJs = [
  { raLow: 0, raHigh: 3, decLow: 1, abbreviation: 'Aaa' },
  { raLow: 0, raHigh: 6, decLow: 0, abbreviation: 'Bbb' },
];
check(() => assert.equal(m.constellationAtB1875(1, 1.2, rowsJs), 'Aaa'));
check(() => assert.equal(m.constellationAtB1875(4, 0.5, rowsJs), 'Bbb'));
check(() => assert.equal(m.constellationAtB1875(4, -0.5, rowsJs), null));
check(() => assert.equal(m.constellationAt(1, 1.2, 2451545, rowsJs), m.constellationAtB1875(...(r => [r[0], r[1]])(call('precess_equatorial', [1, 1.2, 2451545, 2415020.31352 - 25 * 365.242198781])), rowsJs)));
check(() => assert.throws(() => m.constellationAtB1875(1, 2, rowsJs), e => e instanceof SkyError && e.field === 'declination'));
check(() => assert.throws(() => m.constellationAtB1875(1, 0.5, [{ ...rowsJs[0], abbreviation: 'Ab' }]), TypeError));
// The Sky object form of the local eclipse against the reference file.
const eclipse = readFileSync(new URL('../../tests/reference/local_solar_eclipse.tsv', import.meta.url), 'utf8')
  .split('\n').map(line => line.split('\t')).filter(c => c[0] === 'local_solar_eclipse').slice(0, 20);
const place = eclipse[0].slice(2, 7);
const seenEclipse = m.localSolarEclipse(...place.map(Number));
const wantMax = eclipse.find(c => c[1] === 'max' && c.slice(2, 7).join() === place.join());
check(() => assert.ok(Math.abs(seenEclipse.maximum.jdTt - Number(wantMax[7])) <= Number(wantMax[9])));
check(() => assert.equal(seenEclipse.secondContact === null, seenEclipse.kind === 'partial'));
check(() => assert.equal(m.localSolarEclipse(Number(place[0]) + 10, ...place.slice(1).map(Number)), null));
const cargo = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8');
check(() => assert.equal(m.version, /^version\s*=\s*"([^"]+)"/m.exec(cargo)[1]));
console.log(`wasm replay: ${rows} fixture rows with equal bits, ${checks} wrapper checks`);
