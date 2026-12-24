import type {
  Measured,
  MeasuredComponent,
  MeasuredNotes,
  UncertainValue,
} from "../../wasm/js/cubic-eos.js";
import { call, engine, errorCell } from "./engine.ts";
import { component, familyCode, form as formCode, invalid } from "./functions.ts";
import type { Range } from "./functions.ts";

/** One cell of an uncertain result: a number, a note text or an error value. */
export type Cell = number | string | Error;
/** A result block: one row per output with the cells value, std_dev and note. */
export type Cells = Cell[][];

/** A standard deviation cell: an empty cell counts as 0; text is bad input. */
function dev(value: unknown, name: string): number {
  if (value === undefined || value === null || value === "") return 0;
  if (typeof value !== "number") invalid(name);
  return value;
}
function devs(range: Range, name: string, count: number): number[] {
  const cells: unknown[] = range.flat();
  if (cells.length !== count) invalid(name);
  return cells.map((cell): number => dev(cell, name));
}
function measure(value: number, sd: number, name: string): Measured {
  return { value, stdDev: dev(sd, name) };
}
function measuredComponent(comp: Range, sd: Range): MeasuredComponent {
  const c = component(comp);
  const s = devs(sd, "comp_sd", 3);
  return {
    tc: { value: c.tc, stdDev: s[0] ?? 0 },
    pc: { value: c.pc, stdDev: s[1] ?? 0 },
    omega: { value: c.omega, stdDev: s[2] ?? 0 },
  };
}
function phaseCode(phase: number): number {
  return Number.isInteger(phase) && phase >= 0 && phase <= 2 ? phase : invalid("phase");
}

function noteText(notes: MeasuredNotes): string {
  return notes.warnings.map((w): string => w.message).join("; ");
}
function outputRow(v: UncertainValue | null, label: string, notes: MeasuredNotes): Cell[] {
  if (v === null) {
    const reason = notes.unavailable[label] ?? "output unavailable";
    return [errorCell("#N/A", reason), errorCell("#N/A", reason), reason];
  }
  return [v.value, v.stdDev, noteText(notes)];
}
function single(r: UncertainValue & MeasuredNotes): Cells {
  return [outputRow(r, "0", r)];
}
function labelled(
  r: MeasuredNotes,
  outputs: [string, UncertainValue | null][],
): Cells {
  return outputs.map(([label, v]): Cell[] => outputRow(v, label, r));
}
function listed(r: MeasuredNotes & { z: readonly (UncertainValue | null)[] }): Cells {
  return r.z.map((v, i): Cell[] => outputRow(v, String(i), r));
}

/** Return the alpha m factor with a standard deviation on omega.
 * @customfunction M_FACTOR_U
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78; exact, no std dev.
 * @param omega Dimensionless acentric factor, finite in [-1, 3].
 * @param omega_sd Standard deviation of omega, dimensionless; empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function m_factor_u(family: number, omega: number, omega_sd: number): Cells {
  return call(() =>
    single(engine().f64.mFactor(familyCode(family), measure(omega, omega_sd, "omega_sd"))),
  );
}
/** Return the alpha multiplier with standard deviations on omega and tr.
 * @customfunction ALPHA_U
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78; exact, no std dev.
 * @param omega Dimensionless acentric factor, finite in [-1, 3].
 * @param tr Dimensionless T/Tc, finite > 0.
 * @param omega_sd Standard deviation of omega; empty counts as 0.
 * @param tr_sd Standard deviation of tr; empty counts as 0.
 * @returns One row: value, std_dev, note.
 */
export function alpha_u(
  family: number,
  omega: number,
  tr: number,
  omega_sd: number,
  tr_sd: number,
): Cells {
  return call(() =>
    single(
      engine().f64.alpha(
        familyCode(family),
        measure(omega, omega_sd, "omega_sd"),
        measure(tr, tr_sd, "tr_sd"),
      ),
    ),
  );
}
/** Return the pure attraction parameter with standard deviations.
 * @customfunction PURE_A_U
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78; exact, no std dev.
 * @param comp Row-major tc (K), pc (Pa), omega.
 * @param t Temperature in K, finite >0.
 * @param comp_sd Three standard deviations of tc (K), pc (Pa), omega; empty counts as 0.
 * @param t_sd Standard deviation of t in K; empty counts as 0.
 * @returns One row: value (Pa m^6/mol^2), std_dev, note.
 */
export function pure_a_u(
  family: number,
  comp: Range,
  t: number,
  comp_sd: Range,
  t_sd: number,
): Cells {
  return call(() =>
    single(
      engine().f64.pureA(
        familyCode(family),
        measuredComponent(comp, comp_sd),
        measure(t, t_sd, "t_sd"),
      ),
    ),
  );
}
/** Return the pure attraction temperature derivative with standard deviations.
 * @customfunction PURE_DA_DT_U
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78; exact, no std dev.
 * @param comp Row-major tc (K), pc (Pa), omega.
 * @param t Temperature in K, finite >0.
 * @param comp_sd Three standard deviations of tc (K), pc (Pa), omega; empty counts as 0.
 * @param t_sd Standard deviation of t in K; empty counts as 0.
 * @returns One row: value (Pa m^6/(mol^2 K)), std_dev, note.
 */
export function pure_da_dt_u(
  family: number,
  comp: Range,
  t: number,
  comp_sd: Range,
  t_sd: number,
): Cells {
  return call(() =>
    single(
      engine().f64.pureDaDt(
        familyCode(family),
        measuredComponent(comp, comp_sd),
        measure(t, t_sd, "t_sd"),
      ),
    ),
  );
}
/** Return the pure co-volume with standard deviations.
 * @customfunction PURE_B_U
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78; exact, no std dev.
 * @param comp Row-major tc (K), pc (Pa), omega.
 * @param comp_sd Three standard deviations of tc (K), pc (Pa), omega; empty counts as 0.
 * @returns One row: value (m^3/mol), std_dev, note.
 */
export function pure_b_u(family: number, comp: Range, comp_sd: Range): Cells {
  return call(() =>
    single(engine().f64.pureB(familyCode(family), measuredComponent(comp, comp_sd))),
  );
}
/** Return the Wilson K estimate with standard deviations.
 * @customfunction WILSON_K_U
 * @param comp Row-major tc (K), pc (Pa), omega.
 * @param t Temperature in K, finite >0.
 * @param p Pressure in Pa, finite >0.
 * @param comp_sd Three standard deviations of tc (K), pc (Pa), omega; empty counts as 0.
 * @param t_sd Standard deviation of t in K; empty counts as 0.
 * @param p_sd Standard deviation of p in Pa; empty counts as 0.
 * @returns One row: value (dimensionless), std_dev, note.
 */
export function wilson_k_u(
  comp: Range,
  t: number,
  p: number,
  comp_sd: Range,
  t_sd: number,
  p_sd: number,
): Cells {
  return call(() =>
    single(
      engine().f64.wilsonK(
        measuredComponent(comp, comp_sd),
        measure(t, t_sd, "t_sd"),
        measure(p, p_sd, "p_sd"),
      ),
    ),
  );
}
/** Return the Wilson log K estimate with standard deviations.
 * @customfunction WILSON_LN_K_U
 * @param comp Row-major tc (K), pc (Pa), omega.
 * @param t Temperature in K, finite >0.
 * @param p Pressure in Pa, finite >0.
 * @param comp_sd Three standard deviations of tc (K), pc (Pa), omega; empty counts as 0.
 * @param t_sd Standard deviation of t in K; empty counts as 0.
 * @param p_sd Standard deviation of p in Pa; empty counts as 0.
 * @returns One row: value (dimensionless), std_dev, note.
 */
export function wilson_ln_k_u(
  comp: Range,
  t: number,
  p: number,
  comp_sd: Range,
  t_sd: number,
  p_sd: number,
): Cells {
  return call(() =>
    single(
      engine().f64.wilsonLnK(
        measuredComponent(comp, comp_sd),
        measure(t, t_sd, "t_sd"),
        measure(p, p_sd, "p_sd"),
      ),
    ),
  );
}
/** Return the Wilson vapor-pressure estimate with standard deviations.
 * @customfunction WILSON_PRESSURE_U
 * @param comp Row-major tc (K), pc (Pa), omega.
 * @param t Temperature in K, finite >0.
 * @param comp_sd Three standard deviations of tc (K), pc (Pa), omega; empty counts as 0.
 * @param t_sd Standard deviation of t in K; empty counts as 0.
 * @returns One row: value (Pa), std_dev, note.
 */
export function wilson_pressure_u(comp: Range, t: number, comp_sd: Range, t_sd: number): Cells {
  return call(() =>
    single(
      engine().f64.wilsonPressure(
        measuredComponent(comp, comp_sd),
        measure(t, t_sd, "t_sd"),
      ),
    ),
  );
}
/** Return the component log fugacity correction with standard deviations.
 * @customfunction LN_PHI_SHIFT_U
 * @param c Component shift in m^3/mol, finite; either sign.
 * @param t Temperature in K, finite >0.
 * @param p Pressure in Pa, finite >0.
 * @param c_sd Standard deviation of c in m^3/mol; empty counts as 0.
 * @param t_sd Standard deviation of t in K; empty counts as 0.
 * @param p_sd Standard deviation of p in Pa; empty counts as 0.
 * @returns One row: value (dimensionless), std_dev, note.
 */
export function ln_phi_shift_u(
  c: number,
  t: number,
  p: number,
  c_sd: number,
  t_sd: number,
  p_sd: number,
): Cells {
  return call(() =>
    single(
      engine().f64.lnPhiShift(
        measure(c, c_sd, "c_sd"),
        measure(t, t_sd, "t_sd"),
        measure(p, p_sd, "p_sd"),
      ),
    ),
  );
}
/** Find physical compressibility roots with standard deviations.
 * @customfunction Z_ROOTS_U
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78; exact, no std dev.
 * @param a Reduced attraction A, dimensionless finite >=0.
 * @param b Reduced co-volume B, dimensionless finite >0.
 * @param a_sd Standard deviation of a; empty counts as 0.
 * @param b_sd Standard deviation of b; empty counts as 0.
 * @returns One row for each root, ascending: value, std_dev, note.
 */
export function z_roots_u(family: number, a: number, b: number, a_sd: number, b_sd: number): Cells {
  return call(() =>
    listed(
      engine().f64.zRoots(
        familyCode(family),
        measure(a, a_sd, "a_sd"),
        measure(b, b_sd, "b_sd"),
      ),
    ),
  );
}
/** Return one compressibility root with standard deviations.
 * @customfunction Z_PHASE_U
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78; exact, no std dev.
 * @param a Reduced attraction A, dimensionless finite >=0.
 * @param b Reduced co-volume B, dimensionless finite >0.
 * @param phase Dimensionless enum: 0 liquid, 1 vapor, 2 stable; exact, no std dev.
 * @param a_sd Standard deviation of a; empty counts as 0.
 * @param b_sd Standard deviation of b; empty counts as 0.
 * @returns One row: value (dimensionless), std_dev, note.
 */
export function z_phase_u(
  family: number,
  a: number,
  b: number,
  phase: number,
  a_sd: number,
  b_sd: number,
): Cells {
  return call(() =>
    single(
      engine().f64.zPhase(
        familyCode(family),
        measure(a, a_sd, "a_sd"),
        measure(b, b_sd, "b_sd"),
        phaseCode(phase),
      ),
    ),
  );
}
/** Return the alpha function and its first two derivatives with standard deviations.
 * @customfunction ALPHA_DERIVS_U
 * @param form_ Row: code (0 RK1949, 1 Twu, 2 Mathias-Copeman), then three parameters; exact, no std dev.
 * @param tc Critical temperature in K, finite >0.
 * @param t Temperature in K, finite >0.
 * @param tc_sd Standard deviation of tc in K; empty counts as 0.
 * @param t_sd Standard deviation of t in K; empty counts as 0.
 * @returns Three rows: value, d1, d2; each with value, std_dev, note.
 */
export function alpha_derivs_u(
  form_: Range,
  tc: number,
  t: number,
  tc_sd: number,
  t_sd: number,
): Cells {
  return call(() => {
    const r = engine().f64.alphaDerivs(
      formCode(form_),
      measure(tc, tc_sd, "tc_sd"),
      measure(t, t_sd, "t_sd"),
    );
    return labelled(r, [
      ["value", r.value],
      ["d1", r.d1],
      ["d2", r.d2],
    ]);
  });
}
/** Return the pure attraction a(T) and its first two derivatives with standard deviations.
 * @customfunction PURE_A_DERIVS_U
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78; exact, no std dev.
 * @param form_ Row: alpha form code, then three parameters; exact, no std dev.
 * @param comp Row-major tc (K), pc (Pa), omega.
 * @param t Temperature in K, finite >0.
 * @param comp_sd Three standard deviations of tc (K), pc (Pa), omega; empty counts as 0.
 * @param t_sd Standard deviation of t in K; empty counts as 0.
 * @returns Three rows: a, da/dT, d2a/dT2; each with value, std_dev, note.
 */
export function pure_a_derivs_u(
  family: number,
  form_: Range,
  comp: Range,
  t: number,
  comp_sd: Range,
  t_sd: number,
): Cells {
  return call(() => {
    const r = engine().f64.pureADerivs(
      familyCode(family),
      formCode(form_),
      measuredComponent(comp, comp_sd),
      measure(t, t_sd, "t_sd"),
    );
    return labelled(r, [
      ["value", r.value],
      ["d1", r.d1],
      ["d2", r.d2],
    ]);
  });
}
/** Return the pure pressure with a chosen alpha form and standard deviations.
 * @customfunction PRESSURE_ALPHA_U
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78; exact, no std dev.
 * @param form_ Row: alpha form code, then three parameters; exact, no std dev.
 * @param comp Row-major tc (K), pc (Pa), omega.
 * @param t Temperature in K, finite >0.
 * @param v Molar volume in m^3/mol, finite >0.
 * @param comp_sd Three standard deviations of tc (K), pc (Pa), omega; empty counts as 0.
 * @param t_sd Standard deviation of t in K; empty counts as 0.
 * @param v_sd Standard deviation of v in m^3/mol; empty counts as 0.
 * @returns One row: value (Pa), std_dev, note.
 */
export function pressure_alpha_u(
  family: number,
  form_: Range,
  comp: Range,
  t: number,
  v: number,
  comp_sd: Range,
  t_sd: number,
  v_sd: number,
): Cells {
  return call(() =>
    single(
      engine().f64.pressureAlpha(
        familyCode(family),
        formCode(form_),
        measuredComponent(comp, comp_sd),
        measure(t, t_sd, "t_sd"),
        measure(v, v_sd, "v_sd"),
      ),
    ),
  );
}
/** Return the pure Z with a chosen alpha form and standard deviations.
 * @customfunction Z_ALPHA_U
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78; exact, no std dev.
 * @param form_ Row: alpha form code, then three parameters; exact, no std dev.
 * @param comp Row-major tc (K), pc (Pa), omega.
 * @param t Temperature in K, finite >0.
 * @param p Pressure in Pa, finite >0.
 * @param phase Dimensionless enum: 0 liquid, 1 vapor, 2 stable; exact, no std dev.
 * @param comp_sd Three standard deviations of tc (K), pc (Pa), omega; empty counts as 0.
 * @param t_sd Standard deviation of t in K; empty counts as 0.
 * @param p_sd Standard deviation of p in Pa; empty counts as 0.
 * @returns One row: value (dimensionless), std_dev, note.
 */
export function z_alpha_u(
  family: number,
  form_: Range,
  comp: Range,
  t: number,
  p: number,
  phase: number,
  comp_sd: Range,
  t_sd: number,
  p_sd: number,
): Cells {
  return call(() =>
    single(
      engine().f64.zAlpha(
        familyCode(family),
        formCode(form_),
        measuredComponent(comp, comp_sd),
        measure(t, t_sd, "t_sd"),
        measure(p, p_sd, "p_sd"),
        phaseCode(phase),
      ),
    ),
  );
}
/** Return the pure ln phi and Z with a chosen alpha form and standard deviations.
 * @customfunction LN_PHI_ALPHA_U
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78; exact, no std dev.
 * @param form_ Row: alpha form code, then three parameters; exact, no std dev.
 * @param comp Row-major tc (K), pc (Pa), omega.
 * @param t Temperature in K, finite >0.
 * @param p Pressure in Pa, finite >0.
 * @param phase Dimensionless enum: 0 liquid, 1 vapor, 2 stable; exact, no std dev.
 * @param comp_sd Three standard deviations of tc (K), pc (Pa), omega; empty counts as 0.
 * @param t_sd Standard deviation of t in K; empty counts as 0.
 * @param p_sd Standard deviation of p in Pa; empty counts as 0.
 * @returns Two rows: ln phi, then Z; each with value, std_dev, note.
 */
export function ln_phi_alpha_u(
  family: number,
  form_: Range,
  comp: Range,
  t: number,
  p: number,
  phase: number,
  comp_sd: Range,
  t_sd: number,
  p_sd: number,
): Cells {
  return call(() => {
    const r = engine().f64.lnPhiAlpha(
      familyCode(family),
      formCode(form_),
      measuredComponent(comp, comp_sd),
      measure(t, t_sd, "t_sd"),
      measure(p, p_sd, "p_sd"),
      phaseCode(phase),
    );
    return labelled(r, [
      ["ln_phi", r.ln_phi],
      ["z", r.z],
    ]);
  });
}
/** Solve the pure saturation pressure with standard deviations.
 * @customfunction SATURATION_PRESSURE_U
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78; exact, no std dev.
 * @param comp Row-major tc (K), pc (Pa), omega.
 * @param t Temperature in K, finite >0 and <tc.
 * @param comp_sd Three standard deviations of tc (K), pc (Pa), omega; empty counts as 0.
 * @param t_sd Standard deviation of t in K; empty counts as 0.
 * @returns One row: value (Pa), std_dev, note.
 */
export function saturation_pressure_u(
  family: number,
  comp: Range,
  t: number,
  comp_sd: Range,
  t_sd: number,
): Cells {
  return call(() =>
    single(
      engine().f64.saturationPressure(
        familyCode(family),
        measuredComponent(comp, comp_sd),
        measure(t, t_sd, "t_sd"),
      ),
    ),
  );
}
/** Return the liquid and vapor saturation compressibilities with standard deviations.
 * @customfunction SATURATION_Z_U
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78; exact, no std dev.
 * @param comp Row-major tc (K), pc (Pa), omega.
 * @param t Temperature in K, finite >0 and <tc.
 * @param comp_sd Three standard deviations of tc (K), pc (Pa), omega; empty counts as 0.
 * @param t_sd Standard deviation of t in K; empty counts as 0.
 * @returns Two rows: liquid, then vapor; each with value, std_dev, note.
 */
export function saturation_z_u(
  family: number,
  comp: Range,
  t: number,
  comp_sd: Range,
  t_sd: number,
): Cells {
  return call(() =>
    listed(
      engine().f64.saturationZ(
        familyCode(family),
        measuredComponent(comp, comp_sd),
        measure(t, t_sd, "t_sd"),
      ),
    ),
  );
}
/** Solve the pure saturation temperature with standard deviations.
 * @customfunction SATURATION_TEMPERATURE_U
 * @param family Dimensionless enum: 0 van der Waals, 1 SRK, 2 PR, 3 PR78; exact, no std dev.
 * @param comp Row-major tc (K), pc (Pa), omega.
 * @param p Pressure in Pa, finite >0 and <pc.
 * @param comp_sd Three standard deviations of tc (K), pc (Pa), omega; empty counts as 0.
 * @param p_sd Standard deviation of p in Pa; empty counts as 0.
 * @returns One row: value (K), std_dev (a temperature difference in K), note.
 */
export function saturation_temperature_u(
  family: number,
  comp: Range,
  p: number,
  comp_sd: Range,
  p_sd: number,
): Cells {
  return call(() =>
    single(
      engine().f64.saturationTemperature(
        familyCode(family),
        measuredComponent(comp, comp_sd),
        measure(p, p_sd, "p_sd"),
      ),
    ),
  );
}
