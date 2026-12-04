import { CubicEosError, STATUS } from "../../wasm/js/cubic-eos.js";
import type { CubicEos } from "../../wasm/js/cubic-eos.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: CubicEos | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: CubicEos): void {
  current = value;
}

export function engine(): CubicEos {
  if (!current) throw new Error("Excel engine is not initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof CubicEosError)) throw error;
    const kind = error.status % 256;
    const code = kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}
