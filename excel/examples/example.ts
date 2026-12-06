// Prints a small sheet as an Excel user sees it: formulas, values and two error cells.
// Run: node --experimental-strip-types excel/examples/example.ts <module.wasm>
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/sky.js";
import { call, engine, setEngine } from "../src/engine.ts";
import * as sky from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("usage: example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

const digits = (value: number): string => String(Number(value.toPrecision(12)));
const shown = (value: number | number[][]): string =>
  typeof value === "number" ? digits(value) : (value[0] ?? []).map(digits).join(" | ");

const jd = 2460482.5;
const badCall = (): number => call(() => engine().call("unknown_name", []))[0] ?? 0;
const cells: [string, () => number | number[][]][] = [
  ["=SKY.JULIAN_DAY(2024, 6, 21)", () => sky.julian_day(2024, 6, 21)],
  ["=SKY.DELTA_T(2024.5)", () => sky.delta_t(2024.5)],
  ["=SKY.MEAN_OBLIQUITY(2460482.5)", () => sky.mean_obliquity(jd)],
  ["=SKY.GREGORIAN_EASTER(2024)", () => sky.gregorian_easter(2024)],
  ["=SKY.MOON_ILLUMINATION(2460482.5)", () => sky.moon_illumination(jd)],
  ["=SKY.JULIAN_DAY(2024, 13, 1)", () => sky.julian_day(2024, 13, 1)],
  // An engine call with an unknown function name is a bad call: Excel shows #VALUE!.
  ["engine call of an unknown name", badCall],
];

console.log("cell | formula | shown");
cells.forEach(([formula, run], index) => {
  let text: string;
  try {
    text = shown(run());
  } catch (error: unknown) {
    text = error instanceof Error ? error.message : String(error);
  }
  console.log(`A${String(index + 1)} | ${formula} | ${text}`);
});
