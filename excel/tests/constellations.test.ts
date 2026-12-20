import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/sky.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const wasmPath = process.env.RICEMATH_SKY_WASM;
assert.ok(wasmPath);
setEngine(await load(await readFile(wasmPath)));

await test("Excel manifest registers both constellation functions with matrix inputs", (): void => {
  const manifest = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as {
    functions: { id: string; parameters: { name: string; dimensionality: string }[] }[];
  };
  for (const id of ["CONSTELLATION_AT", "CONSTELLATION_AT_B1875"]) {
    const entries = manifest.functions.filter((fn) => fn.id === id);
    assert.equal(entries.length, 1, id);
    assert.equal(entries[0]?.parameters.at(-1)?.dimensionality, "matrix");
  }
});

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
