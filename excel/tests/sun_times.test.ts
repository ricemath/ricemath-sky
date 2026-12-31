import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sky.js";
import { setEngine } from "../src/engine.ts";
import { sun_times } from "../src/functions.ts";

const wasmPath = process.env.RICEMATH_SKY_WASM;
assert.ok(wasmPath);
setEngine(await load(await readFile(wasmPath)));
const fields = [
  "sunrise",
  "noon",
  "sunset",
  "civil_dawn",
  "civil_dusk",
  "nautical_dawn",
  "nautical_dusk",
  "astronomical_dawn",
  "astronomical_dusk",
];

await test("Given generated sun times, when called, then every hour and absence replays", async () => {
  const text = await readFile(new URL("../../tests/data/whole_task.tsv", import.meta.url), "utf8");
  let count = 0;
  for (const line of text.split("\n")) {
    const [fn, field = "", ...cells] = line.split("\t");
    if (fn !== "sun_times") continue;
    const [year = 0, month = 0, day = 0, offset = 0, latitude = 0, longitude = 0] =
      cells.map(Number);
    const result = sun_times(year, month, day, offset, latitude, longitude)[0] ?? [];
    const index = fields.indexOf(field);
    assert.ok(index >= 0);
    const got = result[index];
    assert.equal(result[index + 9], cells[6] === "-" ? 0 : 1);
    assert.ok(typeof got === "number");
    if (cells[6] !== "-") assert.ok(Math.abs(got - Number(cells[6])) <= Number(cells[7]), line);
    count++;
  }
  assert.equal(count, 45);
});

await test("Given invalid dates or coordinates, when called, then SUN_TIMES gives NUM", () => {
  for (const args of [
    [2026, 2, 30, 0, 0, 0],
    [2026, 6, 21, 15, 0, 0],
    [2026, 6, 21, 0, 91, 0],
    [2026, 6, 21, 0, 0, 181],
  ]) {
    assert.throws(
      () =>
        sun_times(
          args[0] ?? 0,
          args[1] ?? 0,
          args[2] ?? 0,
          args[3] ?? 0,
          args[4] ?? 0,
          args[5] ?? 0,
        ),
      { message: /^#NUM!/ },
    );
  }
  const night = sun_times(2026, 12, 21, 1, 69.65, 18.96)[0];
  assert.ok(night);
  assert.equal(night[18], 0);
  assert.equal(night[19], 2);
});
