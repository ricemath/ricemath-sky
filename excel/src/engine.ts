import { KIND, SkyError } from "../../wasm/js/sky.js";
import type { Sky } from "../../wasm/js/sky.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let currentEngine: Sky | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: Sky): void {
  currentEngine = value;
}

export function engine(): Sky {
  if (!currentEngine) throw new Error("Sky engine has not been initialized");
  return currentEngine;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof SkyError)) throw error;
    const code =
      error.kind === KIND.INVALID_INPUT || error.kind === KIND.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}
