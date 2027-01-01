import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, SkyError } from "../../wasm/js/sky.js";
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
const sky = await load(await readFile(wasmPath));
setEngine(sky);
const lines = readResults(resultsPath);
const bound = functions as Record<string, unknown>;

function flatten(result: unknown): number[] {
  if (typeof result === "number") return [result];
  assert.ok(Array.isArray(result));
  return (result as number[][]).flat();
}

const bitsOf = (values: number[]): string[] =>
  values.map((v) => (Number.isNaN(v) ? "nan" : numberToBits(v)));

await test("every result line of a bound function replays with equal bits", (): void => {
  let replayed = 0;
  const unbound = new Map<string, number>();
  for (const line of lines) {
    const fn = bound[line.name];
    if (typeof fn !== "function") {
      unbound.set(line.name, (unbound.get(line.name) ?? 0) + 1);
      continue;
    }
    let args: unknown[] = line.args;
    if (line.name.startsWith("constellation_at")) {
      const fixed = line.name === "constellation_at" ? 3 : 2;
      const boundaries = Array.from({ length: (line.args.length - fixed) / 4 }, (_, i) =>
        line.args.slice(fixed + i * 4, fixed + (i + 1) * 4),
      );
      args = [...line.args.slice(0, fixed), boundaries];
    }
    const call = (): unknown => (fn as (...a: unknown[]) => unknown)(...args);
    if (line.code === 0) {
      assert.ok(line.values, line.id);
      assert.deepEqual(bitsOf(flatten(call())), bitsOf(line.values), line.id);
    } else {
      if (line.name.startsWith("constellation_at")) {
        assert.throws(
          () => sky.call(line.name, line.args),
          (error: unknown) => error instanceof SkyError && error.code === line.code,
          line.id,
        );
      }
      const expected = (line.code & 255) === 1 || (line.code & 255) === 2 ? "#NUM!" : "#VALUE!";
      assert.throws(call, { message: new RegExp(`^${expected.replace("!", "\\!")}`) }, line.id);
    }
    replayed += 1;
  }
  assert.ok(replayed > 0, "no line was replayed");
  console.log(
    `replayed ${String(replayed)} lines; ${String(lines.length - replayed)} lines of ${String(unbound.size)} unbound functions`,
  );
});

await test("every wrapper f64 member has one custom function that is replayed", (): void => {
  // The f32 and ratio forms take single precision numbers or bigint ratios; a spreadsheet cell holds one
  // double, so these forms have no custom function. The plain member of each form has one.
  const formEnding = /_(f32|ratio)$/;
  const members = Object.keys(sky.f64).filter(
    (m) => typeof (sky.f64 as never)[m] === "function" && !formEnding.test(m),
  );
  assert.ok(members.length > 0, "the wrapper has no f64 members");
  const missing = members.filter((m) => typeof bound[m] !== "function");
  assert.deepEqual(missing, [], `no custom function for member: ${missing.join(", ")}`);
  const unbound = [...new Set(lines.map((l) => l.name))].filter(
    (n) => members.includes(n) && typeof bound[n] !== "function",
  );
  assert.deepEqual(unbound, [], `result lines of unbound member: ${unbound.join(", ")}`);
});

await test("the results file holds one line for every row of a fixture file it covers", (): void => {
  for (const name of [
    "tests/fixtures/values",
    "tests/data/calendar",
    "tests/data/frame_inverses",
    "tests/fixtures/constellations",
  ]) {
    const rows = readFixtureRows(new URL(`../../${name}.tsv`, import.meta.url).pathname).filter(
      (row) => !row.some((cell) => cell.startsWith("NULL:")),
    );
    const count = lines.filter((l) =>
      l.id.startsWith(`${name.split("/").pop() ?? ""}.tsv:`),
    ).length;
    if (count > 0 || name.endsWith("/constellations")) assert.equal(count, rows.length, name);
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
