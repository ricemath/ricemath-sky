import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const tool = new URL("../tools/addin.mjs", import.meta.url).pathname;
const excel = new URL("..", import.meta.url).pathname;

/** Copy the excel folder to a scratch root and return the root. */
function scratch(): string {
  const root = mkdtempSync(join(tmpdir(), "addin-"));
  cpSync(excel, join(root, "excel"), { recursive: true });
  return root;
}
function run(root: string, ...args: string[]): { status: number | null; stderr: string } {
  const r = spawnSync("node", [tool, ...args, "--root", root], { encoding: "utf8" });
  return { status: r.status, stderr: r.stderr };
}
function edit(file: string, from: string, to: string): void {
  const text = readFileSync(file, "utf8");
  assert.ok(text.includes(from), `${from} not found`);
  writeFileSync(file, text.replace(from, to));
}

await test("functions-json --check passes on the repository", (): void => {
  const root = scratch();
  assert.equal(run(root, "functions-json", "--check").status, 0);
  const json = JSON.parse(readFileSync(join(root, "excel/generated/functions.json"), "utf8")) as {
    functions: { id: string; parameters: { dimensionality: string }[] }[];
  };
  assert.equal(json.functions.length, 53 + 36); // 53 plain functions and 36 _U functions
  const ids = new Set(json.functions.map((fn) => fn.id));
  for (const id of ids) if (id.endsWith("_U")) assert.ok(ids.has(id.slice(0, -2)), id);
  for (const id of ["CONSTELLATION_AT", "CONSTELLATION_AT_B1875"]) {
    const entries = json.functions.filter((fn) => fn.id === id);
    assert.equal(entries.length, 1, id);
    assert.equal(entries[0]?.parameters.at(-1)?.dimensionality, "matrix");
  }
});

await test("one changed @param fails --check and names the function", (): void => {
  const root = scratch();
  edit(
    join(root, "excel/src/functions.ts"),
    "@param jd_tt TT Julian day",
    "@param jd_tt Changed Julian day",
  );
  const r = run(root, "functions-json", "--check");
  assert.notEqual(r.status, 0);
  assert.match(r.stderr, /MEAN_OBLIQUITY/);
});

await test("a @param without text fails and names the function", (): void => {
  const root = scratch();
  edit(
    join(root, "excel/src/functions.ts"),
    "@param jd_tt TT Julian day, finite and within 365250 days of J2000.0 (2451545).\n * @returns Mean",
    "@param jd_tt\n * @returns Mean",
  );
  const r = run(root, "functions-json");
  assert.notEqual(r.status, 0);
  assert.match(r.stderr, /MEAN_OBLIQUITY/);
});

await test("check-manifest passes, and fails on a wrong namespace or a missing resource", (): void => {
  assert.equal(run(scratch(), "check-manifest").status, 0);
  const ns = scratch();
  edit(join(ns, "excel/manifest.xml"), 'DefaultValue="SKY"', 'DefaultValue="OTHER"');
  assert.match(run(ns, "check-manifest").stderr, /namespace/);
  const res = scratch();
  edit(join(res, "excel/manifest.xml"), "excel/functions.json", "excel/missing.json");
  assert.match(run(res, "check-manifest").stderr, /missing\.json/);
});

await test("the map of register.ts holds every id of functions.json and no other", (): void => {
  const json = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  const source = readFileSync(new URL("../src/register.ts", import.meta.url), "utf8");
  const mapped = [...source.matchAll(/^ {2}([A-Z0-9_]+): functions\./gm)].map((m) => m[1]);
  assert.deepEqual([...mapped].sort(), json.functions.map((f) => f.id).sort());
});
