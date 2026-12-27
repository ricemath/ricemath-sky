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

await test("the output block equals the output of the example", (): void => {
  const from = doc.indexOf(marker);
  assert.ok(from >= 0, "marker line is missing from docs/excel.md");
  const expected = block("text", from);
  const output = execFileSync(
    process.execPath,
    ["--experimental-strip-types", at("../examples/example.ts"), wasmPath],
    { encoding: "utf8" },
  );
  const actual = output.replace(/\n$/, "").split("\n");
  const count = Math.max(expected.length, actual.length);
  for (let i = 0; i < count; i++) {
    const message = `excel.md output line ${String(i + 1)} differs; printed:\n${output}`;
    assert.equal(actual[i], expected[i], message);
  }
});

await test("the ts block equals the source of the example", async (): Promise<void> => {
  const source = await readFile(at("../examples/example.ts"), "utf8");
  const shown = block("ts", doc.indexOf(marker)).join("\n");
  assert.equal(shown, source.replace(/\n$/, ""));
});

await test("the document names every function id", async (): Promise<void> => {
  const text = await readFile(at("../generated/functions.json"), "utf8");
  const manifest = JSON.parse(text) as { functions: { id: string }[] };
  assert.ok(manifest.functions.length > 0);
  for (const { id } of manifest.functions) {
    assert.ok(doc.includes(`SKY.${id}`), `docs/excel.md does not name SKY.${id}`);
  }
});

await test("every example block equals the replayed cell value", async (): Promise<void> => {
  const { load } = await import("../../wasm/js/sky.js");
  const { setEngine } = await import("../src/engine.ts");
  const sky = (await import("../src/functions.ts")) as unknown as Record<
    string,
    (...args: number[]) => number | number[][]
  >;
  setEngine(await load(await readFile(wasmPath)));
  const digits = (value: number): string => String(Number(value.toPrecision(12)));
  const found = [
    ...doc.matchAll(
      /^(?:- )?\*\*(?:Error e|E)xample:\*\* `=SKY\.([A-Z_0-9]+)\(([^)]*)\)`\n\n```text\n(.*)\n```$/gm,
    ),
  ];
  const { functions } = JSON.parse(await readFile(at("../generated/functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  assert.ok(found.length >= functions.length, "an id has no example");
  const withExample = new Set(found.map((match) => match[1]));
  for (const { id } of functions) {
    assert.ok(withExample.has(id), `SKY.${id} has no example`);
    assert.ok(doc.includes(`\n### \`${id}\`\n`), `SKY.${id} has no section`);
  }
  for (const [, id = "", list = "", expected = ""] of found) {
    const run = sky[id.toLowerCase()];
    assert.ok(run, `no function ${id}`);
    let text: string;
    try {
      const value = run(...list.split(",").map(Number));
      const cell = (c: unknown): string =>
        typeof c === "number" ? digits(c) : c instanceof Error ? "#N/A" : String(c);
      text =
        typeof value === "number"
          ? digits(value)
          : id.endsWith("_U")
            ? value.map((r) => r.map(cell).join(" | ").trimEnd()).join(" ; ")
            : (value[0] ?? []).map(digits).join(" | ");
    } catch (error: unknown) {
      text = error instanceof Error ? error.message : String(error);
    }
    assert.equal(text, expected, `example of SKY.${id}`);
  }
});

await test("the document has its sections, steps by hand and no open items", (): void => {
  const titles = [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ];
  for (const title of titles) {
    assert.ok(doc.includes(`\n## ${title}\n`), `section ${title} is missing`);
  }
  for (const title of ["How it works", "Build and sideload", "Lint and tests", "Example"]) {
    assert.ok(doc.includes(`\n### ${title}\n`), `section ${title} is missing`);
  }
  assert.ok(/by hand/i.test(doc), "sideload steps are not marked as steps by hand");
  assert.ok(!doc.includes("TO" + "DO"), "the document has an open item");
});
