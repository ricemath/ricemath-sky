import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sky.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const wasmPath = process.env.RICEMATH_SKY_WASM;
assert.ok(wasmPath, "RICEMATH_SKY_WASM must name the wasm module");
const sky = await load(await readFile(wasmPath));
setEngine(sky);

type Fn = (...a: number[]) => unknown;
const bound = functions as unknown as Record<string, Fn>;
const wrapper = sky.f64 as unknown as Record<string, Fn>;

const day = [2451545, 2460000.5];
const place = (jd: number): number[] => [jd, 69, 0.7, -0.5];
const inputs: Record<string, number[][]> = {
  gregorian_easter: [[2000], [2024]],
  jd_from_unix: [[0], [1e9]],
  unix_from_jd: [[2440587.5], [2451545]],
  moon_position: day.map((d) => [d]),
  moon_topocentric: day.map((d) => [...place(d), 120]),
  moon_horizontal: day.map((d) => [...place(d), 0]),
  moon_rise_set: day.map(place),
  sun_position: day.map((d) => [d]),
  equation_of_time: day.map((d) => [d]),
  sun_hour_angle: day.map((d) => [d, 69, 0.3]),
  sun_horizontal: day.map(place),
  moon_illumination: day.map((d) => [d]),
  next_moon_quarter: day.map((d) => [d]),
  next_moon_apsis: day.map((d) => [d]),
  next_moon_node: day.map((d) => [d]),
  lunar_shadow_radii: day.map((d) => [d]),
  next_lunar_eclipse: day.map((d) => [d]),
  next_solar_eclipse: day.map((d) => [d]),
  sun_rise_set: day.map(place),
  twilight: [
    [...place(2451545), 0],
    [...place(2460000.5), 2],
  ],
  next_solar_longitude: [
    [2451545, 1],
    [2460000.5, 4],
  ],
  equinox_solstice: [
    [2000, 0],
    [2024, 3],
  ],
};

await test("each part 3 function equals the wrapper member bit for bit", (): void => {
  for (const [name, cases] of Object.entries(inputs)) {
    assert.equal(cases.length, 2, name);
    for (const args of cases) {
      const member = wrapper[name];
      const custom = bound[name];
      assert.ok(member && custom, name);
      const expected = member.call(sky.f64, ...args);
      const want = typeof expected === "number" ? expected : [Object.values(expected as object)];
      assert.deepEqual(custom(...args), want, `${name}(${args.join(",")})`);
    }
  }
});

await test("one invalid input per module gives an Excel error", (): void => {
  for (const name of [
    "gregorian_easter", // time
    "moon_position", // moon
    "moon_rise_set", // moon_events
    "sun_position", // sun
    "next_moon_quarter", // phases
    "sun_rise_set", // sun_events
  ]) {
    const args = [...(inputs[name]?.[0] ?? [])];
    args[0] = name === "gregorian_easter" ? 1e7 : NaN;
    assert.throws((): unknown => bound[name]?.(...args), /^Error: #NUM!/, name);
  }
});
