import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sky.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const wasmPath = process.env.RICEMATH_SKY_WASM;
assert.ok(wasmPath);
setEngine(await load(await readFile(wasmPath)));

await test("constellation matrices reject ragged rows and allow an empty table", (): void => {
  assert.deepEqual(functions.constellation_at_b1875(1, 0, []), [[0, 0]]);
  assert.deepEqual(functions.constellation_at(1, 0, 2451545, []), [[0, 0]]);
  for (const boundaries of [[[0, 1, 0]], [[0, 1, 0, 1, 2]]]) {
    assert.throws(() => functions.constellation_at_b1875(1, 0, boundaries), {
      message: /^#NUM!.*code 769/,
    });
    assert.throws(() => functions.constellation_at(1, 0, 2451545, boundaries), {
      message: /^#NUM!.*code 1025/,
    });
  }
});
