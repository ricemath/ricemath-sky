import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const wasmPath = process.env.RICEMATH_SKY_WASM;
assert.ok(wasmPath, "RICEMATH_SKY_WASM must name the wasm module");

const at = (path: string): string => fileURLToPath(new URL(path, import.meta.url));
const doc = await readFile(at("../../docs/excel.md"), "utf8");
const marker = "<!-- expected output of excel/examples/example.ts -->";

/** Return the lines of the first fenced block with the given language after `from`. */
const block = (language: string, from: number): string[] => {
  const open = doc.indexOf("```" + language + "\n", from);
  assert.ok(open >= 0, `no ${language} block after offset ${String(from)}`);
  const start = open + language.length + 4;
  const end = doc.indexOf("\n```", start);
  assert.ok(end >= 0, `${language} block is not closed`);
  return doc.slice(start, end).split("\n");
};

await test("the output block after the marker equals the output of the example", (): void => {
  const at0 = doc.indexOf(marker);
  assert.ok(at0 >= 0, "marker line is missing from docs/excel.md");
  const expected = block("text", at0);
  const output = execFileSync(
    process.execPath,
    ["--experimental-strip-types", at("../examples/example.ts"), wasmPath],
    { encoding: "utf8" },
  );
  const actual = output.replace(/\n$/, "").split("\n");
  const count = Math.max(expected.length, actual.length);
  for (let i = 0; i < count; i++) {
    assert.equal(
      actual[i],
      expected[i],
      `docs/excel.md output line ${String(i + 1)} differs from the example; the example printed:\n${output}`,
    );
  }
});

await test("the ts block of the document equals the source of the example", async (): Promise<void> => {
  const source = await readFile(at("../examples/example.ts"), "utf8");
  const shown = block("ts", doc.indexOf(marker)).join("\n");
  assert.equal(shown, source.replace(/\n$/, ""));
});

await test("the document names every function id of functions.json", async (): Promise<void> => {
  const manifest = JSON.parse(
    await readFile(at("../generated/functions.json"), "utf8"),
  ) as { functions: { id: string }[] };
  assert.ok(manifest.functions.length > 0);
  for (const { id } of manifest.functions) {
    assert.ok(doc.includes(`SKY.${id}`), `docs/excel.md does not name SKY.${id}`);
  }
});

await test("the document has its sections, owner steps and no open items", (): void => {
  for (const title of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(doc.includes(`\n## ${title}\n`), `section ${title} is missing`);
  }
  assert.ok(/owner step/i.test(doc), "sideload steps are not marked as owner steps");
  assert.ok(!doc.includes("TO" + "DO"), "the document has an open item");
});
