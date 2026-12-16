// Copyright (c) 2026 Kevin J. Rice
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = fileURLToPath(new URL('../../', import.meta.url));
function generate(option) {
  const result = spawnSync('python3', ['-I', 'tools/matlab/gen_mex.py', option], {
    cwd: root,
    encoding: 'utf8',
    timeout: 10000,
  });
  assert.equal(result.status, 0, result.stderr || result.error?.message || result.stdout);
  return result.stdout.trim().split('\n');
}

test('Given pointer and callback forms, when listing bindings, then only planet events are skipped', () => {
  // MATLAB has no planet event binding (docs/expansion/x03-planetary-transits-planet-ap.md).
  assert.deepEqual(generate('--list-skipped'), ['next_apsis_kepler', 'next_apsis_search', 'planet_transit_search']);
  const supported = generate('--list');
  assert.ok(supported.includes('gregorian_easter'));
  assert.ok(supported.includes('rise_transit_set'));
  assert.ok(supported.includes('lunar_shadow_radii'));
  assert.ok(supported.includes('day_of_year'));
  assert.ok(supported.includes('julian_day'));
  assert.ok(supported.includes('calendar_date'));
});

test('Given the current C header, when checking generated files, then all outputs match', () => {
  generate('--check');
});
