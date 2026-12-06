// Add-in tool: functions-json [--check], check-manifest, build <out>. Standard library only.
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const args = process.argv.slice(2);
const opt = (name) => (args.includes(name) ? args[args.indexOf(name) + 1] : undefined);
const root = resolve(opt("--root") ?? join(dirname(fileURLToPath(import.meta.url)), "../.."));
const at = (...p) => join(root, ...p);
const BASE = "https://localhost:3000/";
const OUT_FILES = [
  "excel/functions.html",
  "excel/functions.json",
  "excel/manifest.xml",
  "excel/src/register.js",
];
const fail = (msg) => {
  console.error(`addin: ${msg}`);
  process.exit(1);
};

function parseFunctions() {
  const dir = at("excel", "src");
  const list = [];
  for (const file of readdirSync(dir)
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const text = readFileSync(join(dir, file), "utf8");
    const re =
      /\/\*\*((?:(?!\*\/)[\s\S])*?@customfunction[\s\S]*?)\*\/\s*export function (\w+)\s*\(([\s\S]*?)\)\s*:\s*([^{]+)\{/g;
    for (const m of text.matchAll(re)) {
      const lines = m[1].split("\n").map((l) => l.replace(/^\s*\*?\s?/, "").trim());
      const tags = [];
      const head = [];
      for (const l of lines) {
        if (l.startsWith("@")) tags.push(l);
        else if (tags.length) tags[tags.length - 1] += ` ${l}`;
        else head.push(l);
      }
      const id = tags.find((t) => t.startsWith("@customfunction"))?.split(/\s+/)[1] ?? m[2];
      const description = head.join(" ").trim();
      if (!description) fail(`${id}: missing description`);
      const sig = m[3]
        .split(",")
        .map((s) => s.trim())
        .filter(Boolean);
      const parameters = sig.map((s) => {
        const name = s.split(":")[0].trim();
        const doc = tags.find((t) => new RegExp(`^@param ${name}\\s+\\S`).test(t));
        if (!doc) fail(`${id}: @param ${name} has no text`);
        return {
          name,
          description: doc.replace(/^@param \S+\s+/, "").trim(),
          type: "number",
          dimensionality: s.includes("[][]") ? "matrix" : "scalar",
        };
      });
      const dimensionality = m[4].includes("[][]") ? "matrix" : "scalar";
      list.push({
        id,
        name: id,
        description,
        parameters,
        result: { type: "number", dimensionality },
      });
    }
  }
  return list;
}

function functionsJson() {
  const text = `${JSON.stringify({ functions: parseFunctions() }, null, 2)}\n`;
  const target = at("excel", "generated", "functions.json");
  if (args.includes("--check")) {
    const old = existsSync(target) ? readFileSync(target, "utf8").split("\n") : [];
    const now = text.split("\n");
    for (let i = 0; i < Math.max(old.length, now.length); i++) {
      if (old[i] !== now[i]) {
        const near =
          now
            .slice(0, i + 1)
            .reverse()
            .find((l) => l.includes('"id"')) ?? "";
        fail(
          `functions.json differs at line ${i + 1} (function ${near.split('"')[3] ?? "?"}): ${now[i] ?? old[i]}`,
        );
      }
    }
    return;
  }
  mkdirSync(dirname(target), { recursive: true });
  writeFileSync(target, text);
}

function checkManifest() {
  const file = at("excel", "manifest.xml");
  if (!existsSync(file)) fail("excel/manifest.xml is missing");
  const xml = readFileSync(file, "utf8");
  const stack = [];
  for (const m of xml
    .replace(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>/g, "")
    .matchAll(/<(\/?)([\w:.-]+)[^>]*?(\/?)>/g)) {
    if (m[3]) continue;
    if (!m[1]) stack.push(m[2]);
    else if (stack.pop() !== m[2]) fail(`manifest is not well formed near </${m[2]}>`);
  }
  if (stack.length) fail(`manifest is not well formed: <${stack.pop()}> not closed`);
  const id = /<Id>([^<]*)<\/Id>/.exec(xml)?.[1] ?? "";
  if (!/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(id))
    fail(`Id is not a GUID: ${id}`);
  const ns = /id="Functions\.Namespace"\s+DefaultValue="([^"]*)"/.exec(xml)?.[1];
  if (ns !== "SKY") fail(`namespace must be SKY, found ${ns}`);
  const version = /<Version>([^<]*)<\/Version>/.exec(xml)?.[1];
  const pkg = JSON.parse(readFileSync(at("excel", "package.json"), "utf8")).version;
  if (version !== `${pkg}.0`) fail(`Version ${version} must equal ${pkg}.0`);
  for (const m of xml.matchAll(/<bt:Url [^>]*DefaultValue="([^"]*)"/g)) {
    const rel = m[1].startsWith(BASE) ? m[1].slice(BASE.length) : "";
    if (!OUT_FILES.includes(rel)) fail(`resource URL ${m[1]} is not a file the build writes`);
  }
}

function build() {
  const out =
    args[1] && !args[1].startsWith("--")
      ? resolve(args[1])
      : fail("build needs an output directory");
  const run = spawnSync(
    "tsc",
    ["-p", at("excel", "tsconfig.json"), "--outDir", out, "--rootDir", root],
    { stdio: "inherit" },
  );
  if (run.status !== 0) fail("tsc failed");
  const copy = [
    ["wasm/js/sky.js", "wasm/js/sky.js"],
    ["excel/src/functions.html", "excel/functions.html"],
    ["excel/generated/functions.json", "excel/functions.json"],
    ["excel/manifest.xml", "excel/manifest.xml"],
  ];
  if (existsSync(at("target", "wasm", "ricemath_sky_wasm.wasm"))) {
    copy.push(["target/wasm/ricemath_sky_wasm.wasm", "excel/ricemath_sky_wasm.wasm"]);
  } else console.log("SKIPPED: ricemath_sky_wasm.wasm is not built");
  for (const [from, to] of copy) {
    if (!existsSync(at(from))) fail(`missing file ${from}`);
    mkdirSync(dirname(join(out, to)), { recursive: true });
    copyFileSync(at(from), join(out, to));
  }
  for (const f of OUT_FILES) if (!existsSync(join(out, f))) fail(`build did not write ${f}`);
}

const commands = { "functions-json": functionsJson, "check-manifest": checkManifest, build };
(
  commands[args[0]] ??
  (() => fail("usage: functions-json [--check] | check-manifest | build <out>"))
)();
