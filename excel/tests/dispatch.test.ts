import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { KIND, load, SkyError } from "../../wasm/js/sky.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import {
  mean_obliquity,
  nutation,
  ecliptic_to_equatorial,
  equatorial_to_ecliptic,
  mean_obliquity_batch,
  greenwich_mean_sidereal_time_batch,
  illuminated_fraction_batch,
  tt_from_ut1_batch,
  ut1_from_tt_batch,
} from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): unknown => engine(), /initialized/);
});

const wasmPath = process.env.RICEMATH_SKY_WASM;
assert.ok(wasmPath, "RICEMATH_SKY_WASM must name the wasm module");
const sky = await load(await readFile(wasmPath));
setEngine(sky);

await test("four custom functions preserve wrapper bits and field order", (): void => {
  for (const jd of [2451545, 2451545 - 365250, 2451545 + 365250]) {
    assert.equal(mean_obliquity(jd), sky.f64.mean_obliquity(jd));
    const n = sky.f64.nutation(jd);
    assert.deepEqual(nutation(jd), [[n.longitude, n.obliquity]]);
  }
  for (const latitude of [-Math.PI / 2, -0, 0.3, Math.PI / 2]) {
    const q = sky.f64.ecliptic_to_equatorial(1.2, latitude, 0.4);
    assert.deepEqual(ecliptic_to_equatorial(1.2, latitude, 0.4), [
      [q.right_ascension, q.declination],
    ]);
    const e = sky.f64.equatorial_to_ecliptic(1.2, latitude, 0.4);
    assert.deepEqual(equatorial_to_ecliptic(1.2, latitude, 0.4), [[e.longitude, e.latitude]]);
  }
});

await test("invalid inputs become NUM errors naming the core input", (): void => {
  assert.throws((): number => mean_obliquity(NaN), /#NUM!.*jd_tt/);
  assert.throws((): number[][] => nutation(Infinity), /#NUM!.*jd_tt/);
  assert.throws((): number[][] => ecliptic_to_equatorial(0, 2, 0), /#NUM!.*latitude/);
  assert.throws((): number[][] => equatorial_to_ecliptic(0, 0, 2), /#NUM!.*obliquity/);
});

await test("error mapping uses kinds and preserves unrelated exceptions", (): void => {
  for (const kind of [KIND.INVALID_INPUT, KIND.NO_VALUE, KIND.NO_CONVERGENCE, KIND.PANIC]) {
    const error = new SkyError(kind, "test", "jd_tt", "outside range");
    const code = kind === KIND.INVALID_INPUT || kind === KIND.NO_VALUE ? "#NUM!" : "#VALUE!";
    assert.throws(
      (): never =>
        call((): never => {
          throw error;
        }),
      {
        message: `${code}: ${error.message}`,
      },
    );
  }
  const unrelated = new TypeError("unrelated");
  assert.throws(
    (): never =>
      call((): never => {
        throw unrelated;
      }),
    (error: unknown): boolean => error === unrelated,
  );
  setErrorFactory((code, message): Error => new Error(`custom ${code}: ${message}`));
  assert.throws((): number => mean_obliquity(NaN), /custom #NUM!.*jd_tt/);
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
});

const batchFunctions = {
  mean_obliquity_batch,
  greenwich_mean_sidereal_time_batch,
  illuminated_fraction_batch,
  tt_from_ut1_batch,
  ut1_from_tt_batch,
};
const BATCH_CASES: [string, string, number[][]][] = [
  ["mean_obliquity_batch", "mean_obliquity", [[0, 1]]],
  ["greenwich_mean_sidereal_time_batch", "greenwich_mean_sidereal_time", [[0, 1]]],
  ["illuminated_fraction_batch", "illuminated_fraction", [[0, 1]]],
  [
    "tt_from_ut1_batch",
    "tt_from_ut1",
    [
      [0, 1],
      [64, 65],
    ],
  ],
  [
    "ut1_from_tt_batch",
    "ut1_from_tt",
    [
      [0, 1],
      [64, 65],
    ],
  ],
];

await test("batch functions match the scalar function bit for bit and report the first bad row", (): void => {
  const bits = (x: number): bigint => new BigUint64Array(Float64Array.of(x).buffer)[0] ?? 0n;
  for (const [name, scalar, shape] of BATCH_CASES) {
    const fn = batchFunctions[name as keyof typeof batchFunctions];
    const scalarFn = (sky.f64 as unknown as Record<string, (...args: number[]) => number>)[
      scalar
    ] as (...args: number[]) => number;
    for (const rows of [0, 1, 64, 65]) {
      const ranges = shape.map((column, k) =>
        Array.from({ length: rows }, (_, i) => [
          k === 0 ? (name.startsWith("illum") ? 0.01 * i : 2451545 + 10 * i) : (column[0] ?? 0) + i,
        ]),
      );
      const out = fn(...(ranges as [number[][], number[][]]));
      assert.equal(out.length, rows);
      out.forEach((cells, i) => {
        const args = ranges.map((r) => r.at(i)?.at(0) ?? 0);
        assert.equal(bits(cells[0] ?? 0), bits(scalarFn(...args)));
        assert.equal(cells[1], -1);
      });
    }
    const bad = shape.map((_, k) => [
      [k === 0 ? (name.startsWith("illum") ? 0.5 : 2451545) : 64],
      [k === 0 ? NaN : 64],
    ]);
    const out = fn(...(bad as [number[][], number[][]]));
    const cell = (r: number, c: number): number => out.at(r)?.at(c) ?? -99;
    assert.ok(Number.isNaN(cell(1, 0)));
    assert.equal(cell(0, 1), 1);
    assert.equal(cell(1, 1), 1);
    assert.equal(cell(1, 2), 257);
  }
});
