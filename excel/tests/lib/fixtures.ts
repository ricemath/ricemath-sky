import { readFileSync } from "node:fs";

/** One `R` line of the results file: f64 values only; `null` stands for a `-` field. */
export interface ResultLine {
  name: string;
  id: string;
  args: number[];
  code: number;
  values: number[] | null;
  field: string | null;
}

const view = new DataView(new ArrayBuffer(8));

/** Turn 16 hex digits into the double with those bits. */
export function bitsToNumber(hex: string): number {
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}

/** Turn a double into its 16 hex digit bit pattern. */
export function numberToBits(value: number): string {
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

function hexList(text: string): number[] | null {
  if (text === "-") return null;
  return text.split(",").map(bitsToNumber);
}

/** Read the `R` lines of the results file; other lines (such as `END`) are skipped. */
export function readResults(path: string): ResultLine[] {
  const lines: ResultLine[] = [];
  for (const row of readFileSync(path, "utf8").split("\n")) {
    const f = row.split("\t");
    if (f[0] !== "R" || f.length < 7) continue;
    const [, name = "", id = "", args = "-", code = "0", values = "-", field = "-"] = f;
    lines.push({
      name,
      id,
      args: hexList(args) ?? [],
      code: Number(code),
      values: hexList(values),
      field: field === "-" ? null : field,
    });
  }
  return lines;
}

/** Read a fixture file: `#` lines and empty lines are skipped, fields split on tabs. */
export function readFixtureRows(path: string): string[][] {
  return readFileSync(path, "utf8")
    .split("\n")
    .filter((row) => row !== "" && !row.startsWith("#") && !row.startsWith("function\t"))
    .map((row) => row.split("\t"));
}
