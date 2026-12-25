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
    throw errorFactory(errorCode(error), error.message);
  }
}

/** Statuses 7 (bad std_dev) and 8 (bad correlation) are bad input; 9 means no output is available. */
const BAD_STD_DEV = 7;
const BAD_CORRELATION = 8;
const UNAVAILABLE = 9;

function errorCode(error: CubicEosError): ExcelErrorCode {
  const kind = error.status % 256;
  if (kind === UNAVAILABLE) return "#N/A";
  const bad =
    kind === STATUS.INVALID_INPUT ||
    kind === STATUS.NO_VALUE ||
    kind === BAD_STD_DEV ||
    kind === BAD_CORRELATION;
  return bad ? "#NUM!" : "#VALUE!";
}

/** An error value for one cell of a result row (an output that is unavailable). */
export function errorCell(code: ExcelErrorCode, message: string): Error {
  return errorFactory(code, message);
}
