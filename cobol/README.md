# COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cubic-eos/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cubic-eos/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cubic-eos/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cubic-eos/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)

COBOL calls the C library directly with `CALL`. There is no wrapper layer: the copybooks in `copy/` give the status
codes and the record layouts, and the C header `capi/include/ricemath_cubiceos.h` gives the arguments.
Use `BY VALUE` for numbers, `BY REFERENCE` for records and tables. All numbers are `COMP-2` (f64).
Every call returns a status in `RETURNING`. A status other than 0 is an error: the result is not written, and
`RM-ERROR-DETAIL` names the field. A COBOL program goes on after an error; no error crosses the call.

## Alpha, mixing-rule, kij and stable-flash functions

| C name | Inputs | Result | Errors |
|---|---|---|---|
| `rm_cubiceos_alpha_derivs` | form (0 RK, 1 Twu, 2 Mathias-Copeman), f1, f2, f3, Tc (K), T (K), `OUT(3)` | alpha, d alpha/dT, d2 alpha/dT2 | form not 0 to 2, T or Tc not above 0 |
| `rm_cubiceos_pure_a_derivs` | family, form, f1, f2, f3, `RM-COMPONENT`, T (K), `OUT(3)` | a(T), da/dT, d2a/dT2 in Pa m6/mol2 | T not above 0, bad family or form |
| `rm_cubiceos_pressure_alpha` | family, form, f1, f2, f3, component, T (K), V (m3/mol) | P (Pa) | V not above the covolume |
| `rm_cubiceos_z_alpha` | family, form, f1, f2, f3, component, T (K), P (Pa), phase | Z | P not above 0, bad phase |
| `rm_cubiceos_ln_phi_alpha` | as `z_alpha` | ln phi | as `z_alpha` |
| `rm_cubiceos_mixture_pressure_alpha` | `RM-MIXTURE`, forms (4 numbers per component: form, f1, f2, f3), x, T, V | P (Pa) | forms table too short, x not summing to 1 |
| `rm_cubiceos_mixture_z_alpha` | mixture, forms, x, T, P, phase | Z | as above |
| `rm_cubiceos_mixture_ln_phi_alpha` | mixture, forms, x, T, P, phase, `OUT(n + 1)` | ln phi of each component, then Z | as above, output table too short |
| `rm_cubiceos_ge_params` | method (0 vdW, 1 Huron-Vidal, 2 Wong-Sandler), family, components, kA, kB, kC (n x n tables), x, T, gE, ln gamma | mixture a and b | bad method, length mismatch |
| `rm_cubiceos_ge_ln_phi` | as `ge_params`, with P and phase | ln phi of each component | as `ge_params` |
| `rm_cubiceos_kij_value` | n, kA, kB, kC, table length, i, j (0-based), T | kA + kB T + kC / T | index outside the table |
| `rm_cubiceos_pt_flash_stable` | mixture, z, T, P, x, y | `RM-FLASH` record, x and y | T or P not above 0, bad z |
| `rm_cubiceos_ph_flash` | see the section of `ph_flash` | see the section | invalid input, short table |
| `rm_cubiceos_ps_flash` | see the section of `ps_flash` | see the section | invalid input, short table |
| `rm_cubiceos_critical_point` | see the section of `critical_point` | see the section | invalid input, short table |
| `rm_cubiceos_critical_point_from` | see the section of `critical_point_from` | see the section | invalid input, short table |
| `rm_cubiceos_phase_envelope` | see the section of `phase_envelope` | see the section | invalid input, short table |
| `rm_cubiceos_phase_envelope_with_options` | see the section of `phase_envelope_with_options` | see the section | invalid input, short table |
| `rm_cubiceos_full_phase_envelope` | see the section of `full_phase_envelope` | see the section | invalid input, short table |

The test row `ln_phi_ge` gives the value of `ge_ln_phi`, and `vdw_asym_params` and its kin give `ge_params`.

## Mixture, saturation, stability and Wilson functions

These 16 functions have no wrapper: call the C export by name, as for the functions above. Pass `RM-MIXTURE` (built
as in `examples/example.cob`) or a table of `RM-COMPONENT` entries `BY REFERENCE`, lengths `BY VALUE` as
`BINARY-C-LONG UNSIGNED`, and the other numbers `BY VALUE` as `COMP-2`. Units: T in K, P in Pa, V in m3/mol,
Z and compositions without a unit, enthalpy in J/mol, entropy in J/(mol K), Gibbs energy in J/mol. Every call returns
a status; a status other than 0 is an error and no result is written (kind 1 is invalid input and its status is
`kind + 256 * (position + 1)`, kind 2 is no value).

| C name (after `rm_cubiceos_`) | Inputs | Result | Errors |
|---|---|---|---|
| `mixture_params` | mixture, x, n, T, work (6n), work length, `RM-MIX-PARAMS` | a (Pa m6/mol2), b (m3/mol), da/dT | T not above 0, bad x, short work |
| `mixture_d2a_dt2` | mixture, x, n, T, work (6n), work length, result | d2a/dT2 | as `mixture_params` |
| `residual_enthalpy`, `residual_entropy`, `residual_gibbs` | mixture, x, n, T, P, Z, result | the residual property | T, P or Z not above 0, bad x |
| `phase_compositions` | z, n, K, n, vapor fraction, x, y, n | liquid x and vapor y | K or z of another length, bad fraction |
| `tangent_plane_distance` | mixture, z, n, trial w, n, T, P, result | the distance (no unit) | bad z or w, T or P not above 0 |
| `stability_test` | mixture, z, n, T, P, trial table, n, tm | tm and the trial composition | as above, short table |
| `bubble_pressure`, `dew_pressure` | mixture, feed, n, T, other phase, n, result | P (Pa) and the other phase | bad feed or T, no value |
| `wilson_bubble_pressure`, `wilson_dew_pressure` | components, n, feed, n, T, result | P (Pa) | bad feed or T |
| `wilson_bubble_temperature`, `wilson_dew_temperature` | components, n, feed, n, P, result | T (K) | bad feed or P, no value |
| `wilson_flash` | components, n, z, n, T, P, K, x, y, n, result | vapor fraction, K, x and y | no two-phase root, bad T or P |
| `wilson_vapor_fraction` | components, n, z, n, T, P, K, n, result | vapor fraction and K | as `wilson_flash` |

`examples/saturation.cob` calls `wilson_bubble_pressure` and `wilson_vapor_fraction` for methane and n-butane and
sends T = 0; its output is:

```text
status +0000000000 bubble pressure (Pa) 06721246.6365
status +0000000000 vapor fraction 00000000.2745
status +0000001281 for T = 0 (invalid input)
```

## Functions

Each section gives the call, the inputs with their units and limits, the result and the errors.

### omega_a

**C name:** `rm_cubiceos_omega_a(int32_t family, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.

**Inputs:** `family` (no unit): any Family choice.

**Result:** The dimensionless attraction constant.

**It fails when:** It has no error return. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### omega_b

**C name:** `rm_cubiceos_omega_b(int32_t family, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.

**Inputs:** `family` (no unit): any Family choice.

**Result:** The dimensionless co-volume constant.

**It fails when:** It has no error return. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### m_factor

**C name:** `rm_cubiceos_m_factor(int32_t family, double omega, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.

**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3].

**Result:** The dimensionless factor m.

**It fails when:** Omega is nonfinite or outside [-1, 3]. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### alpha

**C name:** `rm_cubiceos_alpha(int32_t family, double omega, double tr, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.

**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3]. `tr` (1): finite temperature ratio T/Tc > 0; its root factor must be positive.

**Result:** The dimensionless attraction multiplier.

**It fails when:** Omega or tr breaks a stated rule, or the root factor is not positive; overflow can give infinity without an Error. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### pure_a

**C name:** `rm_cubiceos_pure_a(int32_t family, const rm_cubiceos_component *comp, double t, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.

**Result:** Attraction a in Pa m⁶/mol².

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### pure_da_dt

**C name:** `rm_cubiceos_pure_da_dt(int32_t family, const rm_cubiceos_component *comp, double t, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.

**Result:** The derivative da/dT in Pa m⁶/(mol² K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### pure_b

**C name:** `rm_cubiceos_pure_b(int32_t family, const rm_cubiceos_component *comp, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.

**Result:** Co-volume b in m³/mol.

**It fails when:** A component field breaks a stated rule or the result is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### mixture_params

**C name:** `rm_cubiceos_mixture_params(const rm_cubiceos_mixture *mixture, const double *x, size_t x_len, double t, double *work, size_t work_len, rm_cubiceos_mix_params *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.

**Inputs:** `mixture` (no unit): a checked Mixture. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### mixture_d2a_dt2

**C name:** `rm_cubiceos_mixture_d2a_dt2(const rm_cubiceos_mixture *mixture, const double *x, size_t x_len, double t, double *work, size_t work_len, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.

**Inputs:** `mixture` (no unit): a checked Mixture. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** The second derivative of a in Pa m⁶/(mol² K²).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### reduced

**C name:** `rm_cubiceos_reduced(const rm_cubiceos_mix_params *params, double t, double p, rm_cubiceos_reduced_values *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Converts mixture values into the scale used by the root solvers. Use it with the same temperature that made the mixture values.

**Inputs:** `self`: MixParams with a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K); da_dt is unused. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** Reduced with dimensionless A and B.

**It fails when:** It has no checks or error return; bad inputs or overflow can give nonfinite values. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### z_roots

**C name:** `rm_cubiceos_z_roots(int32_t family, double a, double b, rm_cubiceos_roots *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.

**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0.

**Result:** Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots.

**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### z_phase

**C name:** `rm_cubiceos_z_phase(int32_t family, double a, double b, int32_t phase, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.

**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0. `phase` (no unit): Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie.

**Result:** One dimensionless compressibility factor Z > B.

**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### pressure

**C name:** `rm_cubiceos_pressure(const rm_cubiceos_mixture *mixture, const double *x, size_t x_len, double t, double v, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.

**Inputs:** `mixture` (no unit): a checked Mixture. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `v` (m³/mol): finite volume > 0 and > the computed co-volume b.

**Result:** Pressure in Pa; the returned finite value can be negative.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### translated_volume

**C name:** `rm_cubiceos_translated_volume(const double *x, size_t x_len, const double *c, size_t c_len, double v, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.

**Inputs:** `x` (1 or mol): finite amounts >= 0, with a finite sum > 0. `c` (m³/mol): one finite shift per entry of x; either sign. `v` (m³/mol): finite unshifted volume; either sign.

**Result:** The shifted molar volume in m³/mol; it can be zero or negative.

**It fails when:** The composition is invalid, c has the wrong length or a nonfinite value, v is nonfinite, or the result is nonfinite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### ln_phi_shift

**C name:** `rm_cubiceos_ln_phi_shift(double c, double t, double p, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.

**Inputs:** `c` (m³/mol): finite component shift; either sign. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** An additive dimensionless correction to ln phi.

**It fails when:** An input breaks a stated rule or the result is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### ln_phi

**C name:** `rm_cubiceos_ln_phi(const rm_cubiceos_mixture *mixture, const double *x, size_t x_len, double t, double p, double z, double *out, size_t out_len, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds how each substance departs from ideal-gas behavior in one phase. Use it to compare the tendency of substances to move between liquid and vapor.

**Inputs:** `mixture` (no unit): a checked Mixture. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `z` (1): finite compressibility factor > 0 and > B at this state.

**Result:** Writes n dimensionless natural logarithms of fugacity coefficients.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### residual_enthalpy

**C name:** `rm_cubiceos_residual_enthalpy(const rm_cubiceos_mixture *mixture, const double *x, size_t x_len, double t, double p, double z, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds the energy correction to an ideal-gas heat calculation. Add it to the ideal-gas enthalpy at the same temperature and pressure.

**Inputs:** `mixture` (no unit): a checked Mixture. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `z` (1): finite compressibility factor > 0 and > B at this state.

**Result:** Residual enthalpy in J/mol.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### residual_entropy

**C name:** `rm_cubiceos_residual_entropy(const rm_cubiceos_mixture *mixture, const double *x, size_t x_len, double t, double p, double z, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds the entropy correction to an ideal-gas calculation. Add it to ideal-gas entropy at the same temperature and pressure.

**Inputs:** `mixture` (no unit): a checked Mixture. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `z` (1): finite compressibility factor > 0 and > B at this state.

**Result:** Residual entropy in J/(mol K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### residual_gibbs

**C name:** `rm_cubiceos_residual_gibbs(const rm_cubiceos_mixture *mixture, const double *x, size_t x_len, double t, double p, double z, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds the energy correction used to compare phase states. Use it with the ideal-gas Gibbs energy at the same temperature and pressure.

**Inputs:** `mixture` (no unit): a checked Mixture. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `z` (1): finite compressibility factor > 0 and > B at this state.

**Result:** Residual Gibbs energy in J/mol.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### rachford_rice

**C name:** `rm_cubiceos_rachford_rice(const double *z, size_t z_len, const double *k, size_t k_len, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.

**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry.

**Result:** A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash.

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### phase_compositions

**C name:** `rm_cubiceos_phase_compositions(const double *z, size_t z_len, const double *k, size_t k_len, double v, double *x, double *y, size_t xy_len, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.

**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry. `v` (1): finite vapor fraction; for each positive feed entry, 1 + v * (k; 1) must be > 0.

**Result:** Writes liquid x and vapor y; with a balance root, each phase sums to one.

**It fails when:** An input breaks a stated rule or an output value is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### wilson_k

**C name:** `rm_cubiceos_wilson_k(const rm_cubiceos_component *comp, double t, double p, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** A dimensionless K estimate.

**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### wilson_ln_k

**C name:** `rm_cubiceos_wilson_ln_k(const rm_cubiceos_component *comp, double t, double p, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** The dimensionless natural logarithm of the K estimate.

**It fails when:** A component or state input breaks a stated rule or the result is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### wilson_pressure

**C name:** `rm_cubiceos_wilson_pressure(const rm_cubiceos_component *comp, double t, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0.

**Result:** An estimated vapor pressure in Pa.

**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### wilson_bubble_pressure

**C name:** `rm_cubiceos_wilson_bubble_pressure(const rm_cubiceos_component *comps, size_t comps_len, const double *x, size_t x_len, double t, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty list; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** The estimated bubble pressure in Pa.

**It fails when:** An input breaks a stated rule, no finite result exists. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### wilson_bubble_temperature

**C name:** `rm_cubiceos_wilson_bubble_temperature(const rm_cubiceos_component *comps, size_t comps_len, const double *x, size_t x_len, double p, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty list; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.

**Result:** The estimated bubble temperature in K.

**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### wilson_dew_pressure

**C name:** `rm_cubiceos_wilson_dew_pressure(const rm_cubiceos_component *comps, size_t comps_len, const double *y, size_t y_len, double t, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty list; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** The estimated dew pressure in Pa.

**It fails when:** An input breaks a stated rule, no finite result exists. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### wilson_dew_temperature

**C name:** `rm_cubiceos_wilson_dew_temperature(const rm_cubiceos_component *comps, size_t comps_len, const double *y, size_t y_len, double p, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty list; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.

**Result:** The estimated dew temperature in K.

**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### wilson_vapor_fraction

**C name:** `rm_cubiceos_wilson_vapor_fraction(const rm_cubiceos_component *comps, size_t comps_len, const double *z, size_t z_len, double t, double p, double *k, size_t k_len, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.

**Inputs:** `comps` (components): a nonempty list; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1].

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### wilson_flash

**C name:** `rm_cubiceos_wilson_flash(const rm_cubiceos_component *comps, size_t comps_len, const double *z, size_t z_len, double t, double p, double *k, double *x, double *y, size_t xyk_len, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Estimates the vapor share and the contents of both phases. Use it for a quick separation estimate without an EOS equilibrium solve.

**Inputs:** `comps` (components): a nonempty list; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** A dimensionless vapor fraction; writes K and liquid x and vapor y. The fraction can be outside [0, 1].

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### pt_flash

**C name:** `rm_cubiceos_pt_flash(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, double t, double p, double *x, double *y, size_t xy_len, rm_cubiceos_flash *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds how a feed divides into liquid and vapor at a set pressure and temperature. Use it to estimate a separator outlet.

**Inputs:** `mixture` (no unit): a checked Mixture. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** Flash with phase, vapor fraction v, liquid and vapor Z, and iteration count; writes x and y. Liquid and Vapor give both compositions as the normalized feed; Single marks a trivial solution and has a NaN vapor fraction.

**It fails when:** An input breaks a stated rule, a property is unavailable or nonfinite, or an iteration fails; flash limit is 500 steps. It does not run stability_test and can converge slowly near a critical point. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### tangent_plane_distance

**C name:** `rm_cubiceos_tangent_plane_distance(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, const double *w, size_t w_len, double t, double p, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Tests whether a proposed composition has an energy advantage over the feed. Use a negative result as evidence that the feed can separate.

**Inputs:** `mixture` (no unit): a checked Mixture. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `w` (1 or mol): trial composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** A dimensionless tangent-plane distance. Zero trial fractions contribute zero.

**It fails when:** An input breaks a stated rule, a positive trial entry has zero feed amount, a model calculation fails, or the result is nonfinite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### stability_test

**C name:** `rm_cubiceos_stability_test(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, double t, double p, double *out, size_t out_len, double *tm, rm_cubiceos_error_detail *detail)`

**In plain words:** Checks two trial splits for evidence that the feed can separate. Use it before accepting a single-phase state.

**Inputs:** `mixture` (no unit): a checked Mixture. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** The smaller dimensionless trial energy and its normalized composition in out; a negative value indicates instability. Zero can indicate a trivial trial, so this is a two-trial test, not a global proof.

**It fails when:** An input breaks a stated rule, a model calculation fails, a trial amount underflows, a result is nonfinite, or a trial exceeds 500 steps. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### saturation_pressure

**C name:** `rm_cubiceos_saturation_pressure(int32_t family, const rm_cubiceos_component *comp, double t, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.

**Result:** Saturation pressure in Pa.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### saturation_z

**C name:** `rm_cubiceos_saturation_z(int32_t family, const rm_cubiceos_component *comp, double t, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.

**Result:** Two dimensionless Z values in liquid, vapor order.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### saturation_temperature

**C name:** `rm_cubiceos_saturation_temperature(int32_t family, const rm_cubiceos_component *comp, double p, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `p` (Pa): finite pressure > 0 and < pc.

**Result:** Saturation temperature in K.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### bubble_pressure

**C name:** `rm_cubiceos_bubble_pressure(const rm_cubiceos_mixture *mixture, const double *x, size_t x_len, double t, double *y, size_t y_len, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.

**Inputs:** `mixture` (no unit): a checked Mixture. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** Pressure in Pa and the normalized new-phase composition in y.

**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### dew_pressure

**C name:** `rm_cubiceos_dew_pressure(const rm_cubiceos_mixture *mixture, const double *y, size_t y_len, double t, double *x, size_t x_len, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.

**Inputs:** `mixture` (no unit): a checked Mixture. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** Pressure in Pa and the normalized new-phase composition in x.

**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### pt_flash_stable

**C name:** `rm_cubiceos_pt_flash_stable(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, double t, double p, double *x, double *y, size_t xy_len, rm_cubiceos_flash *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds liquid and vapor compositions at a set temperature and pressure after checking the feed for instability.

**Inputs:** A valid mixture; the feed amounts `z` (finite, not negative, with a sum above 0); `t` (K) and `p` (Pa), both finite and above 0.

**Result:** The vapor fraction, the roots and the iteration count, the phase code, and the liquid and vapor compositions. A feed that the stability check finds stable gives a single phase, a vapor fraction that is not a number, and the feed as both compositions.

**It fails when:** An input is not valid, a property is not available, or the stability check or the split does not converge within 500 steps. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### alpha_derivs

**C name:** `rm_cubiceos_alpha_derivs(int32_t form, double f1, double f2, double f3, double tc, double t, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Calculates how the attraction multiplier changes with temperature for a chosen alpha form.

**Inputs:** `form` (no unit): 0 for Redlich-Kwong 1949, 1 for Twu or 2 for Mathias-Copeman; `f1`, `f2` and `f3` are the finite dimensionless parameters of that form; `tc` (K) and `t` (K) are finite and above 0.

**Result:** Three values: alpha without unit, its first derivative in 1/K and its second derivative in 1/K².

**It fails when:** The temperature or a parameter is not valid, the Mathias-Copeman root factor is not positive, or a result is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### pure_a_derivs

**C name:** `rm_cubiceos_pure_a_derivs(int32_t family, int32_t form, double f1, double f2, double f3, const rm_cubiceos_component *comp, double t, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Calculates attraction and its temperature changes for one substance using a chosen alpha form.

**Inputs:** `family` (no unit), `form`, `f1`, `f2` and `f3` as for `alpha_derivs`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), and `t` (K), finite and above 0.

**Result:** Three values: the attraction a in Pa m⁶/mol², its first derivative in Pa m⁶/(mol² K) and its second derivative in Pa m⁶/(mol² K²).

**It fails when:** The component, the temperature or a form parameter is not valid, the root factor is not positive, or a result is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### pressure_alpha

**C name:** `rm_cubiceos_pressure_alpha(int32_t family, int32_t form, double f1, double f2, double f3, const rm_cubiceos_component *comp, double t, double v, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Calculates the pressure of one substance using a chosen alpha form.

**Inputs:** `family`, `form`, `f1`, `f2`, `f3`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K, finite and above 0) and the molar volume `v` (m³/mol, finite and larger than the co-volume b).

**Result:** The pressure in Pa. A finite negative model pressure can be returned.

**It fails when:** The component, the temperature, a form parameter or the volume is not valid, or a result is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### z_alpha

**C name:** `rm_cubiceos_z_alpha(int32_t family, int32_t form, double f1, double f2, double f3, const rm_cubiceos_component *comp, double t, double p, int32_t phase, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds the volume ratio of one substance to an ideal gas using a chosen alpha form.

**Inputs:** `family`, `form`, `f1`, `f2`, `f3`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K) and `p` (Pa), both finite and above 0, and `phase` (liquid, vapor or stable).

**Result:** The compressibility factor Z of the chosen phase, without unit.

**It fails when:** An input or the root factor is not valid, a result is not finite, or no physical root exists. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### ln_phi_alpha

**C name:** `rm_cubiceos_ln_phi_alpha(int32_t family, int32_t form, double f1, double f2, double f3, const rm_cubiceos_component *comp, double t, double p, int32_t phase, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Calculates a correction for the tendency of one substance to leave a phase using a chosen alpha form.

**Inputs:** The same `family`, `form`, `f1`, `f2`, `f3`, component, `t` (K), `p` (Pa) and `phase` as `z_alpha`.

**Result:** The natural logarithm of the fugacity coefficient and the compressibility factor Z, both without unit.

**It fails when:** An input is not valid, a result is not finite, or no physical root exists. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### mixture_pressure_alpha

**C name:** `rm_cubiceos_mixture_pressure_alpha(const rm_cubiceos_mixture *mixture, const double *forms, size_t forms_len, const double *x, size_t x_len, double t, double v, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Calculates mixture pressure with a chosen alpha form for each substance.

**Inputs:** A valid mixture; `forms`, which holds 4 numbers for each component (form, f1, f2, f3); the amounts `x` (one for each component, finite, not negative, with a sum above 0); `t` (K, finite and above 0); and the molar volume `v` (m³/mol, finite and larger than the b of the mixture).

**Result:** The pressure of the mixture in Pa. A finite negative model pressure can be returned.

**It fails when:** An amount, the temperature, a form parameter or the volume is not valid, a table is too short, or a result is not finite. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### mixture_z_alpha

**C name:** `rm_cubiceos_mixture_z_alpha(const rm_cubiceos_mixture *mixture, const double *forms, size_t forms_len, const double *x, size_t x_len, double t, double p, int32_t phase, double *out, rm_cubiceos_error_detail *detail)`

**In plain words:** Finds the volume ratio of a mixture to an ideal gas with a chosen alpha form for each substance.

**Inputs:** A valid mixture; `forms` and `x` as for `mixture_pressure_alpha`; `t` (K) and `p` (Pa), both finite and above 0; and `phase` (liquid, vapor or stable).

**Result:** The compressibility factor Z of the mixture for the chosen phase, without unit.

**It fails when:** An input or a table length is not valid, a result is not finite, or no physical root exists. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### mixture_ln_phi_alpha

**C name:** `rm_cubiceos_mixture_ln_phi_alpha(const rm_cubiceos_mixture *mixture, const double *forms, size_t forms_len, const double *x, size_t x_len, double t, double p, int32_t phase, double *out, size_t out_len, rm_cubiceos_error_detail *detail)`

**In plain words:** Calculates phase corrections for every substance in a mixture using chosen alpha forms.

**Inputs:** The mixture, `forms`, `x`, `t`, `p` and `phase` of `mixture_z_alpha`.

**Result:** The natural logarithm of the fugacity coefficient of each component, without unit, and the compressibility factor Z of the mixture.

**It fails when:** An input or a table length is not valid, a result is not finite, or no physical root exists. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

### ph_flash

**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar enthalpy.

**C name:** `rm_cubiceos_ph_flash(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, const double *coefficients, size_t coefficients_len, const double *reference, size_t reference_len, double p, double target, double t_min, double t_max, double *x, double *y, size_t xy_len, double *t_out, rm_cubiceos_flash *out, rm_cubiceos_error_detail *detail)`

**Inputs:** The `RM-MIXTURE` record of `RMSTRUCT.cpy`; the feed amounts `z`; `coefficients`, the heat-capacity polynomial of each component (3 values for each component, row after row); `reference`, 4 values for each component (`t_ref` K, `p_ref` Pa, `h_ref` J/mol, `s_ref` J/(mol K)); `p` (Pa); `target`, the molar enthalpy (J/mol); `t_min` and `t_max` (K), the search limits.

**Result:** `t_out` (K, a `COMP-2` item) and `out` (`v`, `z_liquid`, `z_vapor`, `phase`, `iterations`); `x` and `y` get the liquid and vapor amounts, at least n entries each. Pass each `double` BY VALUE and each pointer BY REFERENCE.

**It fails when:** Inputs are invalid, the caloric target has no endpoint bracket, the EOS fails, or iteration cannot meet the caloric residual tolerance. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

**Method:** Integrates caller ideal-gas heat capacities, adds residual enthalpy, and bisects temperature around PT flash. Pure coexistence uses a saturation lever rule.

### ps_flash

**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar entropy.

**C name:** `rm_cubiceos_ps_flash(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, const double *coefficients, size_t coefficients_len, const double *reference, size_t reference_len, double p, double target, double t_min, double t_max, double *x, double *y, size_t xy_len, double *t_out, rm_cubiceos_flash *out, rm_cubiceos_error_detail *detail)`

**Inputs:** The `RM-MIXTURE` record of `RMSTRUCT.cpy`; the feed amounts `z`; `coefficients`, the heat-capacity polynomial of each component (3 values for each component, row after row); `reference`, 4 values for each component (`t_ref` K, `p_ref` Pa, `h_ref` J/mol, `s_ref` J/(mol K)); `p` (Pa); `target`, the molar entropy (J/(mol K)); `t_min` and `t_max` (K), the search limits.

**Result:** `t_out` (K, a `COMP-2` item) and `out` (`v`, `z_liquid`, `z_vapor`, `phase`, `iterations`); `x` and `y` get the liquid and vapor amounts, at least n entries each. Pass each `double` BY VALUE and each pointer BY REFERENCE.

**It fails when:** Inputs are invalid, the caloric target has no endpoint bracket, the EOS fails, or iteration cannot meet the caloric residual tolerance. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

**Method:** Integrates Cp/T with ideal mixing entropy, adds residual entropy, and bisects temperature around PT flash. Pure coexistence uses a saturation lever rule.

### critical_point

**In plain words:** Finds the temperature, pressure and molar volume where the two phases of a mixture become identical.

**C name:** `rm_cubiceos_critical_point(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, double *out, rm_cubiceos_error_detail *detail)`

**Inputs:** The `RM-MIXTURE` record of `RMSTRUCT.cpy` and the feed amounts `z` (finite, not negative, with a sum above 0).

**Result:** `out` (3 `COMP-2` items) gets the critical temperature (K), pressure (Pa) and volume (m^3/mol of feed).

**It fails when:** Feed amounts or scratch are invalid, arithmetic has no finite value, or the critical-point iteration does not converge. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

**Method:** Starts at the feed-weighted component critical temperature and a volume of 3.9 times the mixture covolume, then calls `critical_point_from`.

### critical_point_from

**In plain words:** Finds the critical point of a mixture from your temperature and volume estimate.

**C name:** `rm_cubiceos_critical_point_from(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, double t_guess, double v_guess, double *out, rm_cubiceos_error_detail *detail)`

**Inputs:** The `RM-MIXTURE` record of `RMSTRUCT.cpy`; the feed amounts `z`; `t_guess` (K) and `v_guess` (m^3/mol), both finite and above 0.

**Result:** `out` (3 `COMP-2` items) gets the critical temperature (K), pressure (Pa) and volume (m^3/mol of feed).

**It fails when:** Feed amounts, the estimate or scratch are invalid, arithmetic has no finite value, or the damped Newton iteration does not converge. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

**Method:** Solves for a zero smallest eigenvalue of the scaled chemical-potential derivative matrix and a zero cubic derivative along its null direction, using Newton steps in log temperature and log volume.

### phase_envelope

**In plain words:** Follows a chosen number of points where a fixed liquid mixture begins to form vapor.

**C name:** `rm_cubiceos_phase_envelope(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, double t, double *points, size_t points_len, double *incipient, size_t incipient_len, size_t *sizes, rm_cubiceos_error_detail *detail)`

**Inputs:** The `RM-MIXTURE` record of `RMSTRUCT.cpy`; the feed amounts `z`; the start temperature `t` (K); `npoints`, a whole number from 1 through 100000.

**Result:** `points` gets 4 values for each point (t in K, p in Pa, z_liquid, z_vapor); `incipient` gets n amounts for each point; `sizes` (3 `BINARY-C-LONG UNSIGNED` items) gets the number of points, the index of the highest temperature and the index of the highest pressure (indices start at 0).

**It fails when:** Inputs or scratch are invalid, output space runs out, the seed cannot converge, or regular continuation fails. The error gives the number of complete points written. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

**Method:** Newton correction of equal fugacities, with a step in the fastest changing log coordinate. The plain call fills the point buffer with a positive step of 1/32. See `phase_envelope_with_options` for branch and step choices.

### phase_envelope_with_options

**In plain words:** Follows part of a bubble or dew curve, with a chosen direction, step size and number of points.

**C name:** `rm_cubiceos_phase_envelope_with_options(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, double t, int32_t branch, double step, size_t npoints, double *points, size_t points_len, double *incipient, size_t incipient_len, size_t *sizes, rm_cubiceos_error_detail *detail)`

**Inputs:** The `RM-MIXTURE` record of `RMSTRUCT.cpy`; the feed amounts `z`; the start temperature `t` (K); `branch` (0 bubble, 1 dew); `step`, above 0; `npoints`, a whole number from 1 through 100000.

**Result:** `points` gets 4 values for each point (t in K, p in Pa, z_liquid, z_vapor); `incipient` gets n amounts for each point; `sizes` (3 `BINARY-C-LONG UNSIGNED` items) gets the number of points, the index of the highest temperature and the index of the highest pressure (indices start at 0).

**It fails when:** An argument is invalid, either output buffer is exhausted, or the Newton solver reaches a singular or nonconvergent boundary. The error preserves the count and prefix of complete samples. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

**Method:** Uses the same continuation equations as `phase_envelope`; selecting `EnvelopeBranch::Dew` fixes the vapor feed instead of the liquid feed. The derivation is in `src/envelope.rs`.

### full_phase_envelope

**In plain words:** Joins the bubble and dew curves at the critical point and refines their highest temperature and pressure.

**C name:** `rm_cubiceos_full_phase_envelope(const rm_cubiceos_mixture *mixture, const double *z, size_t z_len, double t, double step, size_t npoints, double *points, size_t points_len, double *incipient, size_t incipient_len, size_t *sizes, double *values, rm_cubiceos_error_detail *detail)`

**Inputs:** The `RM-MIXTURE` record of `RMSTRUCT.cpy`; the feed amounts `z`; the start temperature `t` (K); `step`, above 0; `npoints`, the number of points on each branch (1 through 100000).

**Result:** `points` and `incipient` as for `phase_envelope`; `sizes` (2 items) gets the number of points and the index of the critical point (starts at 0); `values` (11 `COMP-2` items) gets the critical t, p and v, then t, p, z_liquid and z_vapor of the highest temperature and of the highest pressure.

**It fails when:** Inputs or buffers are invalid, the critical-point solve fails, either branch cannot reach the critical neighbourhood within its point limit, or extremum refinement fails. Errors include a count of complete samples written. The call returns a status other than 0 in `RETURNING`; no result is written, and `RM-ERROR-DETAIL` names the field.

**Method:** Solves the critical conditions, continues each equal-fugacity branch toward that point, joins them, and refines interior sampled maxima between neighbouring points with golden-section search. Near the critical singularity, continuation stops within one step of the critical point, or within eight steps if the corrector fails.

Not in this language: deltas, new, family, components, count, kij, log_term, ln_z_minus_b, m_factor_batch, alpha_batch, ln_phi_shift_batch, force_scalar_kernel, from_f64, to_f64, abs, sqrt, cbrt, exp, ln, ln_1p, cos, acos, mul_add, is_finite.

Not in COBOL: `rm_cubiceos_alpha_derivs_ratio`, `rm_cubiceos_alpha_derivs_i64`, `rm_cubiceos_m_factor_ratio`, `rm_cubiceos_m_factor_i64`, `rm_cubiceos_alpha_ratio`, `rm_cubiceos_alpha_i64`, `rm_cubiceos_z_roots_ratio`, `rm_cubiceos_z_roots_i64`, `rm_cubiceos_ln_phi_shift_ratio`, `rm_cubiceos_ln_phi_shift_i64`: the forms of this language come with its own task.

## Measured inputs (-U calls)

The plain calls above do not change. For inputs that carry a standard deviation, copy `RMUNCERT.cpy` in
WORKING-STORAGE and `RMUNCERTP.cpy` in the PROCEDURE DIVISION (after your last paragraph). `RMUNCERTP.cpy` has one
paragraph per function with a C `_propagate` form, named `RM-<NAME>-U` (for example `RM-WILSON-K-U`). Each paragraph
calls `rm_cubiceos_<name>_propagate` with the arrays passed `BY REFERENCE`.

1. Fill `RMU-VALUE(1..n)` and `RMU-SD(1..n)` in plain input order (a component is Tc, Pc, omega, then the other
   inputs). Standard deviations are in the units of the input. An exact input has deviation 0.
2. Fill the exact arguments `RMU-FAMILY`, `RMU-FORM`, `RMU-F1` to `RMU-F3` and `RMU-PHASE` when the plain call has them.
3. For linked inputs fill `RMU-CORR` (row-major n x n) and set `RMU-CORR-ON` to 1. Without it the correlation is the identity.
4. `PERFORM RM-<NAME>-U`. `RMU-STAT` is 0 on success. A status other than 0 is `kind + 256 * (input position + 1)`:
   kind 7 is a negative, infinite or NaN deviation (`RM-ED-FIELD` names `std_dev`), 9 means no output is available,
   and the other kinds are the plain error kinds with the plain reason.
5. Read `RMU-OUT-VALUE`, `RMU-OUT-SD` and the gradient `RMU-GRAD` (row-major, outputs x inputs). `RMU-NOTE(k)` is the
   note of output k: 0 is normal; otherwise kind 1 (`near_limit`) or 2 (`unavailable`) and the 1-based input position
   that caused it. `MOVE` it to `RMU-NOTE-IN` and `PERFORM RM-NOTE-TEXT-U` to get the text in `RMU-NOTE-LINE`.

A `near_limit` note is a success: the results are complete. The nominal values are the same bits as the plain call.
Compile with `cobc -x -free -static`. `examples/uncertain.cob` shows paired plain and -U calls, notes, errors and a
jump. The copybooks are written by `python3 tools/gen_cobol_uncertain.py`.

## Release notes

- 0.1.2: this page has a section for each function of the C library that COBOL can call.

## Validation and buffer helpers

Validate a populated `RM-MIXTURE` before calculations:

```cobol
CALL "rm_cubiceos_mixture_check" USING BY REFERENCE RM-MIXTURE
    BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
```

Status 0 means the family, components and interaction table are valid; an invalid field returns an error status and detail.

Query envelope buffer lengths with `BINARY-C-LONG UNSIGNED` counts `N` and `NPTS` and a two-entry table `LENGTHS`:

```cobol
CALL "rm_cubiceos_phase_envelope_size" USING BY VALUE N BY VALUE NPTS
    BY REFERENCE LENGTHS BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
```

On status 0, LENGTHS contains the point and incipient real buffer lengths. Invalid counts, overflow and capacity violations return an error status without writing lengths.

The version call returns a pointer to a library-owned null-terminated string, with no detail or status argument:

```cobol
CALL "rm_cubiceos_version" RETURNING VER-PTR
```

Declare `VER-PTR` as `USAGE POINTER`; do not free or modify the string.

## Technical notes

`tests/functions.cob` (with `tests/rmfn.c`) replays all rows of these functions in `tests/data/` and
the value rows in `tests/` at the bounds of the Rust tests, with the rows of invalid input; its output is
`FUNCTIONS OK`. `tools/gate.sh` runs `tests/run.sh`, and it fails when `cobc` (GnuCOBOL 3 or later) is missing.

`tests/reference.cob` replays every row of `tests/data/alpha.tsv` and `tests/data/mixing_ge.tsv` (read in place) at the
tolerance of the Rust tests (1e-9 relative), checks `kij_value` against A + B T + C / T, checks that `pt_flash_stable`
and `pt_flash` agree on a two-phase state, and sends one invalid input to each of the 12 functions.
`tests/rmref.c` reads the files for it. Run `tests/run.sh <results.tsv> <libricemath_cubic_eos_capi.a>`; the folder of
the data files can be set with `RICEMATH_CUBIC_EOS_DATA`.

The example output of these calls is the output of that test: `REFERENCE OK`.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

