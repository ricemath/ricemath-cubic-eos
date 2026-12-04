import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { load } from "../../wasm/js/cubic-eos.js";
import { call, engine, setEngine } from "../src/engine.ts";
import { ln_phi_shift, omega_a, rachford_rice, wilson_k, z_phase } from "../src/functions.ts";

function errorCell(fn: () => unknown): string {
  try {
    fn();
  } catch (error: unknown) {
    if (error instanceof Error && /^#(?:NUM|VALUE)!:/.test(error.message)) return error.message;
    throw error;
  }
  throw new Error("Expected an Excel error cell");
}

export async function example(modulePath: string): Promise<string> {
  setEngine(await load(await readFile(modulePath)));
  const rows: [string, number][] = [
    ["=CUBICEOS.OMEGA_A(2)", omega_a(2)],
    ["=CUBICEOS.Z_PHASE(2,0.1,0.02,1)", z_phase(2, 0.1, 0.02, 1)],
    ["=CUBICEOS.RACHFORD_RICE({0.5,0.5},{2,0.5})", rachford_rice([[0.5, 0.5]], [[2, 0.5]])],
    ["=CUBICEOS.LN_PHI_SHIFT(0.00001,300,100000)", ln_phi_shift(0.00001, 300, 100000)],
    [
      "=CUBICEOS.WILSON_K({190.564,4599200,0.01142},300,100000)",
      wilson_k([[190.564, 4599200, 0.01142]], 300, 100000),
    ],
  ];
  const lines = ["Formula / demonstration | Cell value (12 significant digits)"];
  for (const [formula, value] of rows) lines.push(`${formula} | ${value.toPrecision(12)}`);
  lines.push(`=CUBICEOS.OMEGA_A(-1) | ${errorCell((): number => omega_a(-1))}`);
  // Exercise the adapter's bad-call mapping without inventing a worksheet function.
  lines.push(
    `Adapter bad_call demonstration | ${errorCell((): number[] =>
      call((): number[] => engine().f64.call("unknown", [])),
    )}`,
  );
  return lines.join("\n") + "\n";
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const modulePath = process.argv[2];
  if (!modulePath) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
  process.stdout.write(await example(modulePath));
}
