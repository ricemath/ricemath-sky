import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sky.js";
import { setEngine } from "../src/engine.ts";
import * as fns from "../src/functions.ts";

const wasmPath = process.env.RICEMATH_SKY_WASM;
assert.ok(wasmPath, "RICEMATH_SKY_WASM must name the wasm module");
setEngine(await load(await readFile(wasmPath)));
const table = fns as unknown as Record<string, (...a: (number | null)[]) => unknown[][]>;
const text = await readFile(
  new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
  "utf8",
);
const rows = text
  .split("\n")
  .filter((l) => l !== "" && !l.startsWith("#"))
  .slice(1)
  .map((l) => l.split("\t"));

await test("reference table: value is the plain value and std_dev follows the gradient", (): void => {
  assert.ok(rows.length >= 20);
  for (const [name = "", out = "0", ...rest] of rows) {
    const x = rest
      .slice(0, 4)
      .filter((v) => v !== "")
      .map(Number);
    const g = rest
      .slice(4, 8)
      .filter((v) => v !== "")
      .map(Number);
    const u = x.map((_, i) => 0.001 * (i + 1));
    const plain = table[name]?.(...x);
    const result = table[`${name}_u`]?.(...x, ...u);
    assert.ok(result, name);
    const row = result[Number(out)] as [number, number, string];
    const plainRow = plain === undefined ? undefined : (plain as unknown as number[][])[0];
    if (plainRow !== undefined) assert.equal(row[0], plainRow[Number(out)], `${name} value`);
    const variance = g.reduce((sum, gi, i) => sum + (gi * (u[i] ?? 0)) ** 2, 0);
    assert.ok(
      Math.abs(row[1] - Math.sqrt(variance)) <= 1e-9 * Math.max(1, Math.sqrt(variance)),
      `${name} std_dev`,
    );
    assert.equal(row[2], "", `${name} note`);
  }
});

await test("an empty std_dev cell counts as 0 and a bad std_dev is refused", (): void => {
  const exact = table["delta_t_u"]?.(2024.5, null) as [number, number, string][] | undefined;
  assert.equal(exact?.[0]?.[1], 0);
  assert.throws(() => table["delta_t_u"]?.(2024.5, -1), /#NUM!.*std_dev/);
  assert.throws(() => table["delta_t_u"]?.(2024.5, NaN), /#NUM!.*std_dev/);
});

await test("an input near its limit gives the full result and a near_limit note", (): void => {
  const warn = console.warn;
  console.warn = (): void => undefined;
  try {
    const result = table["geocentric_observer_u"]?.(Math.PI / 2 - 0.0005, 0, 0.001, 0) as [
      number,
      number,
      string,
    ][];
    assert.equal(result.length, 2);
    assert.match(result[0]?.[2] ?? "", /near_limit.*latitude/);
  } finally {
    console.warn = warn;
  }
});
