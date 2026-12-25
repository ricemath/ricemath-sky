import { call, engine, errorCell } from "./engine.ts";

interface Item {
  value: number;
  stdDev: number;
}
interface Warning {
  output: string | null;
  message: string;
}
type Result = Record<string, unknown> & { warnings: Warning[] };
type Cell = number | string | Error;
type Run = (...args: (number | Item)[]) => Result;

const noteOf = (warnings: Warning[], key: string | null): string =>
  warnings
    .filter((w) => w.output === key)
    .map((w) => w.message)
    .join("; ");

const unavailable = (reason: string): Cell[] => [
  errorCell("#N/A", reason),
  errorCell("#N/A", reason),
  reason,
];

/** Run a measured function of the engine: leading plain inputs, then value and std_dev pairs.
 * An empty standard deviation cell counts as 0. Returns one row for each output:
 * value, std_dev, note. */
export function measured(
  name: string,
  pre: number,
  inputs: number[],
  deviations: (number | null)[],
): Cell[][] {
  const run = (engine().f64 as unknown as Record<string, Run>)[name];
  if (!run) throw new Error(`no measured function ${name}`);
  const args = inputs.map((value, i): number | Item =>
    i < pre ? value : { value, stdDev: deviations[i - pre] ?? 0 },
  );
  const result = call(() => run(...args));
  const { warnings } = result;
  if ("value" in result) {
    const item = result as unknown as Item;
    return [[item.value, item.stdDev, noteOf(warnings, null)]];
  }
  const unavailableText = result["unavailable"] as Record<string, string>;
  return Object.keys(result)
    .filter((key) => key !== "warnings" && key !== "unavailable")
    .map((key): Cell[] => {
      const item = result[key] as Item | null;
      if (item === null) return unavailable(unavailableText[key] ?? "the output is unavailable");
      return [item.value, item.stdDev, noteOf(warnings, key)];
    });
}
