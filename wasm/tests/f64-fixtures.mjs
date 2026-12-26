// Replay the generated oracle tables through the packaged numeric namespace.
import assert from 'node:assert/strict';
import { readFile, readdir } from 'node:fs/promises';
import { SkyError } from '../js/sky.js';

const number = text => {
  if (text === 'nan') return NaN;
  if (text === 'inf') return Infinity;
  if (text === '-inf') return -Infinity;
  const value = Number(text);
  assert.ok(!Number.isNaN(value), `invalid fixture number ${text}`);
  return value;
};
const distance = (a, b, period) => {
  const d = a - b;
  if (period !== 'tau') return Math.abs(d);
  const tau = 2 * Math.PI;
  let r = d % tau;
  if (r < 0) r += tau;
  return Math.abs(r > Math.PI ? r - tau : r);
};

// uncertain_reference.tsv has its own replay in tests/uncertain_reference.rs.
// whole_task.tsv holds record results (sun_times); tests/whole_task.rs replays it, and wasm/tests/sun_times.mjs checks the WebAssembly function.
const own = new Set(['uncertain_reference.tsv', 'whole_task.tsv']);
export async function checkF64Fixtures(sky, contract) {
  const start = performance.now();
  const data = new URL('../../tests/data/', import.meta.url);
  const tables = [new URL('../../tests/fixtures/values.tsv', import.meta.url),
    ...(await readdir(data)).filter(name => name.endsWith('.tsv') && !own.has(name)).sort().map(name => new URL(name, data))];
  const shapes = new Map(contract.map(([name, , keys]) => [name, keys]));
  const seen = new Set(), errors = new Set();
  let rows = 0, errorRows = 0, absentRows = 0;
  for (const table of tables) {
    let columns;
    // Repeated field rows share inputs; keep event searches within the test budget.
    const cache = new Map();
    const lines = (await readFile(table, 'utf8')).split('\n');
    for (const [index, line] of lines.entries()) {
      if (line.startsWith('# function\t')) columns = line.slice(2).split('\t');
      if (line.startsWith('function\t')) { columns = line.split('\t'); continue; }
      if (!line || line.startsWith('#')) continue;
      assert.ok(columns, `${table.pathname}: missing column header`);
      const cells = line.split('\t');
      assert.equal(cells.length, columns.length, `${table.pathname}:${index + 1}: columns`);
      const row = Object.fromEntries(columns.map((key, i) => [key, cells[i]]));
      // The callback has its own replay; it is outside the numeric f64 surface.
      if (row.function === 'rise_transit_set') continue;
      const at = `${table.pathname}:${index + 1} ${row.function}/${row.variant ?? '-'}`;
      assert.ok(shapes.has(row.function), `${at}: untested function contract`);
      seen.add(row.function);
      let args;
      if ('a' in row) args = [row.a, row.b, row.c];
      else if ('jd_ut1' in row) args = [row.jd_ut1, row.delta_t, row.latitude, row.longitude, row.height_m];
      else args = Array.from({ length: 7 }, (_, i) => row[`a${i + 1}`]);
      args = args.filter(value => value !== undefined && value !== '-').map(number);
      if (row.function === 'twilight') {
        const kind = ['civil', 'nautical', 'astronomical'].indexOf(row.variant.split('/')[0]);
        assert.ok(kind >= 0, at);
        args.push(kind);
      }
      // Preserve nan/inf and signed zero in cache keys using the original text.
      const key = `${row.function}:${args.map(value => Object.is(value, -0) ? '-0' : String(value)).join(',')}`;
      if (!cache.has(key)) {
        try { cache.set(key, { value: sky.f64[row.function](...args) }); }
        catch (error) { cache.set(key, { error }); }
      }
      const got = cache.get(key);
      rows++;
      if (row.error !== '-' && row.error !== 'Absent') {
        errorRows++; errors.add(row.function);
        assert.ok(got.error instanceof SkyError, `${at}: expected SkyError`);
        const field = row.error.replace(/^InvalidInput:/, '');
        const noValue = row.error === 'NoValue';
        const noConvergence = row.error === 'NoConvergence';
        assert.equal(got.error.kind, noValue ? 2 : noConvergence ? 3 : 1, at);
        if (!noValue && !noConvergence) assert.equal(got.error.field, field, at);
        assert.ok(got.error.reason.length > 0, at);
        continue;
      }
      assert.ok(!got.error, `${at}: unexpected ${got.error}`);
      const keys = shapes.get(row.function);
      if (keys === null) assert.equal(typeof got.value, 'number', at);
      else {
        assert.deepEqual(Object.keys(got.value), keys, at);
        for (const key of keys) assert.equal(typeof got.value[key], 'number', `${at}: ${key}`);
      }
      const field = row.variant?.split('/').at(-1);
      if (row.error === 'Absent') {
        absentRows++;
        assert.equal(got.value[`has_${field}`], 0, at);
        assert.ok(Number.isNaN(got.value[field]), at);
        continue;
      }
      if (keys?.includes('has_rise')) assert.equal(got.value[`has_${field}`], 1, at);
      const compare = (value, oracle, reference) => {
        const tolerance = number(row.tol);
        assert.ok(distance(value, number(oracle), row.period) <= tolerance, `${at}: oracle tolerance`);
        if (reference !== undefined && reference !== '-') {
          const x = number(reference), o = number(oracle);
          // moon_local specifies the same bound for both independent routes.
          const bound = 'jd_ut1' in row ? tolerance : tolerance + distance(x, o, row.period);
          assert.ok(distance(value, x, row.period) <= bound, `${at}: independent reference tolerance`);
        }
      };
      if (row.function === 'gregorian_easter') {
        compare(got.value.month, row.o, row.x);
        compare(got.value.day, row.o_day, row.x_day);
      } else compare(keys === null ? got.value : got.value[field], row.o, row.x);
    }
  }
  assert.deepEqual([...seen].sort(), [...shapes.keys()].sort(), 'every numeric function has oracle rows');
  assert.ok(errorRows > 0 && absentRows > 0);
  assert.ok(performance.now() - start < 60000, 'numeric fixture acceptance test must finish under one minute');
  console.log(`f64 fixtures: ${rows} rows, ${seen.size} functions, ${errorRows} errors across ${errors.size} functions, ${absentRows} absent events`);
}
