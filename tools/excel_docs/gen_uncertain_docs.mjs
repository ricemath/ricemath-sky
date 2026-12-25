// Prints the _U section of docs/excel.md. Usage: node --experimental-strip-types gen_uncertain_docs.mjs <wasm>
// Example arguments come from the plain examples of docs/excel.md; each std_dev is 0.001.
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/sky.js";
import { setEngine } from "../../excel/src/engine.ts";
import * as fns from "../../excel/src/functions.ts";

setEngine(await load(await readFile(process.argv[2])));
const doc = await readFile(new URL("../../docs/excel.md", import.meta.url), "utf8");
const list = JSON.parse(await readFile(new URL("../../excel/generated/functions.json", import.meta.url), "utf8")).functions;
const fmt = (c) => (typeof c === "number" ? String(Number(c.toPrecision(12))) : c instanceof Error ? "#N/A" : String(c));
const out = [];
for (const f of list.filter((x) => x.id.endsWith("_U"))) {
  const base = f.id.slice(0, -2);
  const m = new RegExp("\\*\\*Example:\\*\\* `=SKY\\." + base + "\\(([^)]*)\\)`").exec(doc);
  const given = m[1].split(",").map(Number);
  const plainCount = f.parameters.length / 2 + (base === "JULIAN_DAY" ? 1 : 0);
  const sds = f.parameters.length - given.length;
  const args = [...given, ...Array(sds).fill(0.001)];
  const rows = fns[f.id.toLowerCase()](...args);
  const text = rows.map((r) => r.map(fmt).join(" | ").trimEnd()).join(" ; ");
  const names = f.parameters.map((p) => `\`${p.name}\``).join(", ");
  out.push(`### \`${f.id}\`\n\n- **Call:** \`=SKY.${f.id}(${f.parameters.map((p) => p.name).join(", ")})\`: the inputs of \`SKY.${base}\` in the same order, then one standard deviation for each real input.\n- **Result:** one row for each output: value, std_dev, note. ${f.description.replace(/ With a standard deviation for each input\.$/, "")}\n\n**Example:** \`=SKY.${f.id}(${args.join(",")})\`\n\n\`\`\`text\n${text}\n\`\`\`\n`);
}
console.log(out.join("\n"));
