import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load, SkyError } from "../../wasm/js/sky.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { numberToBits, readResults } from "./lib/fixtures.ts";

const wasmPath = process.env.RICEMATH_SKY_WASM;
const resultsPath = process.env.RICEMATH_SKY_RESULTS;
assert.ok(wasmPath && resultsPath);
const sky = await load(await readFile(wasmPath));
setEngine(sky);
const lines = readResults(resultsPath).filter((line) => line.name.startsWith("constellation_at"));

await test("Office.js replays every representable constellation oracle row with Rust bits and C status", (): void => {
  const fixture = readFileSync(
    new URL("../../tests/fixtures/constellations.tsv", import.meta.url),
    "utf8",
  )
    .split("\n")
    .filter((line) => line.startsWith("constellation_at") && !line.includes("\tNULL:"));
  assert.equal(lines.length, fixture.length);
  for (const line of lines) {
    const fixed = line.name === "constellation_at" ? 3 : 2;
    const boundaries = Array.from({ length: (line.args.length - fixed) / 4 }, (_, i) =>
      line.args.slice(fixed + i * 4, fixed + (i + 1) * 4),
    );
    const fn = functions[line.name as "constellation_at" | "constellation_at_b1875"];
    assert.equal(typeof fn, "function");
    const invoke = (): number[][] =>
      line.name === "constellation_at"
        ? functions.constellation_at(
            line.args[0] ?? Number.NaN,
            line.args[1] ?? Number.NaN,
            line.args[2] ?? Number.NaN,
            boundaries,
          )
        : functions.constellation_at_b1875(
            line.args[0] ?? Number.NaN,
            line.args[1] ?? Number.NaN,
            boundaries,
          );
    if (line.code === 0) {
      assert.ok(line.values);
      assert.deepEqual(invoke().flat().map(numberToBits), line.values.map(numberToBits), line.id);
    } else {
      assert.throws(
        () => sky.call(line.name, line.args),
        (error: unknown) => error instanceof SkyError && error.code === line.code,
        line.id,
      );
      assert.throws(invoke, { message: /^#NUM!/ }, line.id);
    }
  }
});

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
