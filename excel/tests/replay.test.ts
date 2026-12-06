import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sky.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { numberToBits, readFixtureRows, readResults } from "./lib/fixtures.ts";

const resultsPath = process.env.RICEMATH_SKY_RESULTS;
const wasmPath = process.env.RICEMATH_SKY_WASM;

await test("replay needs the results file and the wasm module", (): void => {
  assert.ok(resultsPath, "RICEMATH_SKY_RESULTS must name the results file");
  assert.ok(wasmPath, "RICEMATH_SKY_WASM must name the wasm module");
});

assert.ok(resultsPath && wasmPath);
setEngine(await load(await readFile(wasmPath)));
const lines = readResults(resultsPath);
const bound = functions as Record<string, unknown>;

function flatten(result: unknown): number[] {
  if (typeof result === "number") return [result];
  assert.ok(Array.isArray(result));
  return (result as number[][]).flat();
}

function bitsOf(values: number[]): string[] {
  return values.map((v) => (Number.isNaN(v) ? "nan" : numberToBits(v)));
}

await test("every result line of a bound function replays with equal bits", (): void => {
  let replayed = 0;
  const unbound = new Map<string, number>();
  for (const line of lines) {
    const fn = bound[line.name];
    if (typeof fn !== "function") {
      unbound.set(line.name, (unbound.get(line.name) ?? 0) + 1);
      continue;
    }
    const call = (): unknown => (fn as (...a: number[]) => unknown)(...line.args);
    if (line.code === 0) {
      assert.ok(line.values, line.id);
      assert.deepEqual(bitsOf(flatten(call())), bitsOf(line.values), line.id);
    } else {
      const expected = (line.code & 255) === 1 || (line.code & 255) === 2 ? "#NUM!" : "#VALUE!";
      assert.throws(call, { message: new RegExp(`^${expected.replace("!", "\\!")}`) }, line.id);
    }
    replayed += 1;
  }
  assert.ok(replayed > 0, "no line was replayed");
  const skipped = [...unbound.values()].reduce((a, b) => a + b, 0);
  console.log(
    `replayed ${String(replayed)} lines; ${String(skipped)} lines of ${String(unbound.size)} unbound functions`,
  );
});

await test("the results file holds one line for every row of a fixture file it covers", (): void => {
  const files: [string, string][] = [
    ["values.tsv", "../../tests/fixtures/values.tsv"],
    ["calendar.tsv", "../../tests/data/calendar.tsv"],
    ["frame_inverses.tsv", "../../tests/data/frame_inverses.tsv"],
    ["lunar_eclipse.tsv", "../../tests/data/lunar_eclipse.tsv"],
  ];
  for (const [name, path] of files) {
    const rows = readFixtureRows(new URL(path, import.meta.url).pathname);
    const count = lines.filter((l) => l.id.startsWith(`${name}:`)).length;
    if (count > 0) assert.equal(count, rows.length, name);
  }
});
