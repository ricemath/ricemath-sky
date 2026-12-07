import { readFileSync } from "node:fs";

/** One `R` line of the results file: f64 values only; `null` stands for a `-` field. */
export interface ResultLine {
  name: string;
  id: string;
  args: number[];
  code: number;
  values: number[] | null;
}

const view = new DataView(new ArrayBuffer(8));

export function bitsToNumber(hex: string): number {
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}

export function numberToBits(value: number): string {
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

const hexList = (text: string): number[] | null =>
  text === "-" ? null : text.split(",").map(bitsToNumber);

export function readResults(path: string): ResultLine[] {
  return readFileSync(path, "utf8")
    .split("\n")
    .map((row) => row.split("\t"))
    .filter((f) => f[0] === "R" && f.length >= 7)
    .map(([, name = "", id = "", args = "-", code = "0", values = "-"]) => ({
      name,
      id,
      args: hexList(args) ?? [],
      code: Number(code),
      values: hexList(values),
    }));
}

export function readFixtureRows(path: string): string[][] {
  return readFileSync(path, "utf8")
    .split("\n")
    .filter((row) => row !== "" && !row.startsWith("#") && !row.startsWith("function\t"))
    .map((row) => row.split("\t"));
}
