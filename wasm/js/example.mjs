import { readFile } from "node:fs/promises";
import { load, CubicEosError } from "./cubic-eos.js";

const module = await load(await readFile(process.argv[2]));
const comp = { tc: 190.564, pc: 4.5992e6, omega: 0.01142 };
const mix = { family: 2, comps: [comp] };
const params = module.f64.mixtureParams(mix, [1], 300);
console.log("pureA", module.f64.pureA(2, comp, 300));
console.log("mixtureParams", params.a, params.b, params.da_dt);
console.log("zPhase", module.f64.zPhase(2, 0.1, 0.02, 1));
console.log("wilsonK", module.f32.wilsonK(comp, 300, 5e6));
console.log("translatedVolume", module.f64.translatedVolume([1], [1e-6], 1e-3));
try {
  module.f64.pureA(2, comp, -1);
} catch (error) {
  if (!(error instanceof CubicEosError)) throw error;
  console.log("pureA(t=-1)", error.status, error.code, error.input, error.reason);
}
