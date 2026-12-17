import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sky.js";
import { setEngine } from "../src/engine.ts";
import { local_solar_eclipse } from "../src/functions.ts";
import { numberToBits } from "./lib/fixtures.ts";

const wasmPath = process.env.RICEMATH_SKY_WASM;
assert.ok(wasmPath, "RICEMATH_SKY_WASM must name the wasm module");
const sky = await load(await readFile(wasmPath));
setEngine(sky);

// The wasm member agrees with the Rust crate bit for bit (wasm/src/lib.rs tests).
await test("LOCAL_SOLAR_ECLIPSE returns the bits of the wasm member", (): void => {
  const args = [2460409.26, 69, 0.57, -1.69, 150] as const;
  const want = sky.localSolarEclipse(...args);
  assert.ok(want !== null && want.secondContact !== null && want.thirdContact !== null);
  const at = (c: { jdTt: number; sunAltitude: number }): number[] => [c.jdTt, c.sunAltitude];
  const expected = [
    1,
    1,
    1,
    { partial: 0, annular: 1, total: 2 }[want.kind],
    ...at(want.maximum),
    want.magnitude,
    want.moonSunRatio,
    ...at(want.firstContact),
    ...at(want.secondContact),
    ...at(want.thirdContact),
    ...at(want.fourthContact),
  ];
  const got = local_solar_eclipse(...args)[0] ?? [];
  assert.deepEqual(got.map(numberToBits), expected.map(numberToBits));
});

await test("LOCAL_SOLAR_ECLIPSE flags a date without an eclipse", (): void => {
  const got = local_solar_eclipse(2460419.26, 69, 0.57, -1.69, 150)[0] ?? [];
  assert.deepEqual(got.slice(0, 4), [0, 0, 0, 0]);
  assert.ok(got.length === 16 && got.slice(4).every((value) => Number.isNaN(value)));
});

await test("LOCAL_SOLAR_ECLIPSE gives #NUM! for a NaN day", (): void => {
  assert.throws(() => local_solar_eclipse(Number.NaN, 69, 0.57, -1.69, 150), {
    message: /^#NUM!/,
  });
});
