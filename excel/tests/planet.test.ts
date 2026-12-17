import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sky.js";
import { setEngine } from "../src/engine.ts";
import { next_apsis_kepler } from "../src/functions.ts";
import { numberToBits } from "./lib/fixtures.ts";

const wasmPath = process.env.RICEMATH_SKY_WASM;
assert.ok(wasmPath, "RICEMATH_SKY_WASM must name the wasm module");
const sky = await load(await readFile(wasmPath));
setEngine(sky);

// The wasm member agrees with the Rust crate bit for bit (wasm/src/lib.rs tests).
await test("NEXT_APSIS_KEPLER returns the bits of the wasm member", (): void => {
  for (const apsis of [0, 1]) {
    const args = [2460000, apsis, 2451545, 0.5, 0.07, 0.387, 0.2] as const;
    const want = sky.nextApsisKepler(...args);
    const got = next_apsis_kepler(...args)[0] ?? [];
    assert.deepEqual(got.map(numberToBits), [want.jdTt, want.distance].map(numberToBits));
  }
});

await test("NEXT_APSIS_KEPLER gives #NUM! for an unknown apsis", (): void => {
  assert.throws(() => next_apsis_kepler(2460000, 2, 2451545, 0.5, 0.07, 0.387, 0.2), {
    message: /^#NUM!/,
  });
});
