# cubiceos for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cubic-eos/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cubic-eos/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cubic-eos/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cubic-eos/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)

This package calls the cubic equation-of-state library from R.
It finds the pressure of a gas or liquid, the space it needs, and how a mixture splits into phases.
The package has no table of substance data, so you give the constants of each substance.
The R binding is under construction. The function names and the argument order are those of the C library.

## Use

Give plain numbers. A component is a list with `tc` (critical temperature, K), `pc` (critical pressure, Pa) and `omega` (acentric factor). The family code of Peng-Robinson is `2L`.

```r
library(cubiceos)

methane <- list(tc = 190.564, pc = 4599200, omega = 0.01142)
pure_a(2L, methane, 250)
```

The call gives `0.221928` (printed to six digits). Each function returns plain R numbers, and a failed call raises an R error that names the input.

## Functions

Each section gives the call, the inputs with their units and limits, the result and the errors.

### omega_a

**R:** `omega_a(family)`

**In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.

**Inputs:** `family` (no unit): any Family choice.

**Result:** The dimensionless attraction constant.

**It fails when:** It has no error return. The call raises an R error that names the input.

### omega_b

**R:** `omega_b(family)`

**In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.

**Inputs:** `family` (no unit): any Family choice.

**Result:** The dimensionless co-volume constant.

**It fails when:** It has no error return. The call raises an R error that names the input.

### m_factor

**R:** `m_factor(family, omega)`

**In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.

**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3].

**Result:** The dimensionless factor m.

**It fails when:** Omega is nonfinite or outside [-1, 3]. The call raises an R error that names the input.

### alpha

**R:** `alpha(family, omega, tr)`

**In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.

**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3]. `tr` (1): finite temperature ratio T/Tc > 0; its root factor must be positive.

**Result:** The dimensionless attraction multiplier.

**It fails when:** Omega or tr breaks a stated rule, or the root factor is not positive; overflow can give infinity without an Error. The call raises an R error that names the input.

### pure_a

**R:** `pure_a(family, comp, t)`

**In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.

**Result:** Attraction a in Pa m⁶/mol².

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The call raises an R error that names the input.

### pure_da_dt

**R:** `pure_da_dt(family, comp, t)`

**In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.

**Result:** The derivative da/dT in Pa m⁶/(mol² K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The call raises an R error that names the input.

### pure_b

**R:** `pure_b(family, comp)`

**In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.

**Result:** Co-volume b in m³/mol.

**It fails when:** A component field breaks a stated rule or the result is not finite. The call raises an R error that names the input.

### mixture_params

**R:** `mixture_params(mixture, x, t)`

**In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.

**Inputs:** `mixture` (no unit): a checked Mixture. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The call raises an R error that names the input.

### mixture_d2a_dt2

**R:** `mixture_d2a_dt2(mixture, x, t)`

**In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.

**Inputs:** `mixture` (no unit): a checked Mixture. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** The second derivative of a in Pa m⁶/(mol² K²).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The call raises an R error that names the input.

### reduced

**R:** `reduced(params, t, p)`

**In plain words:** Converts mixture values into the scale used by the root solvers. Use it with the same temperature that made the mixture values.

**Inputs:** `self`: MixParams with a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K); da_dt is unused. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** Reduced with dimensionless A and B.

**It fails when:** It has no checks or error return; bad inputs or overflow can give nonfinite values. The call raises an R error that names the input.

### z_roots

**R:** `z_roots(family, a, b)`

**In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.

**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0.

**Result:** Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots.

**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite. The call raises an R error that names the input.

### z_phase

**R:** `z_phase(family, a, b, phase)`

**In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.

**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0. `phase` (no unit): Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie.

**Result:** One dimensionless compressibility factor Z > B.

**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite. The call raises an R error that names the input.

### pressure

**R:** `pressure(mixture, x, t, v)`

**In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.

**Inputs:** `mixture` (no unit): a checked Mixture. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `v` (m³/mol): finite volume > 0 and > the computed co-volume b.

**Result:** Pressure in Pa; the returned finite value can be negative.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The call raises an R error that names the input.

### translated_volume

**R:** `translated_volume(x, c, v)`

**In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.

**Inputs:** `x` (1 or mol): finite amounts >= 0, with a finite sum > 0. `c` (m³/mol): one finite shift per entry of x; either sign. `v` (m³/mol): finite unshifted volume; either sign.

**Result:** The shifted molar volume in m³/mol; it can be zero or negative.

**It fails when:** The composition is invalid, c has the wrong length or a nonfinite value, v is nonfinite, or the result is nonfinite. The call raises an R error that names the input.

### ln_phi_shift

**R:** `ln_phi_shift(c, t, p)`

**In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.

**Inputs:** `c` (m³/mol): finite component shift; either sign. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** An additive dimensionless correction to ln phi.

**It fails when:** An input breaks a stated rule or the result is not finite. The call raises an R error that names the input.

### ln_phi

**R:** `ln_phi(mixture, x, t, p, z)`

**In plain words:** Finds how each substance departs from ideal-gas behavior in one phase. Use it to compare the tendency of substances to move between liquid and vapor.

**Inputs:** `mixture` (no unit): a checked Mixture. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `z` (1): finite compressibility factor > 0 and > B at this state.

**Result:** Writes n dimensionless natural logarithms of fugacity coefficients.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The call raises an R error that names the input.

### residual_enthalpy

**R:** `residual_enthalpy(mixture, x, t, p, z)`

**In plain words:** Finds the energy correction to an ideal-gas heat calculation. Add it to the ideal-gas enthalpy at the same temperature and pressure.

**Inputs:** `mixture` (no unit): a checked Mixture. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `z` (1): finite compressibility factor > 0 and > B at this state.

**Result:** Residual enthalpy in J/mol.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The call raises an R error that names the input.

### residual_entropy

**R:** `residual_entropy(mixture, x, t, p, z)`

**In plain words:** Finds the entropy correction to an ideal-gas calculation. Add it to ideal-gas entropy at the same temperature and pressure.

**Inputs:** `mixture` (no unit): a checked Mixture. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `z` (1): finite compressibility factor > 0 and > B at this state.

**Result:** Residual entropy in J/(mol K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The call raises an R error that names the input.

### residual_gibbs

**R:** `residual_gibbs(mixture, x, t, p, z)`

**In plain words:** Finds the energy correction used to compare phase states. Use it with the ideal-gas Gibbs energy at the same temperature and pressure.

**Inputs:** `mixture` (no unit): a checked Mixture. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `z` (1): finite compressibility factor > 0 and > B at this state.

**Result:** Residual Gibbs energy in J/mol.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite. The call raises an R error that names the input.

### rachford_rice

**R:** `rachford_rice(z, k)`

**In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.

**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry.

**Result:** A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash.

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. The call raises an R error that names the input.

### phase_compositions

**R:** `phase_compositions(z, k, v)`

**In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.

**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry. `v` (1): finite vapor fraction; for each positive feed entry, 1 + v * (k; 1) must be > 0.

**Result:** Writes liquid x and vapor y; with a balance root, each phase sums to one.

**It fails when:** An input breaks a stated rule or an output value is not finite. The call raises an R error that names the input.

### wilson_k

**R:** `wilson_k(comp, t, p)`

**In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** A dimensionless K estimate.

**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero. The call raises an R error that names the input.

### wilson_ln_k

**R:** `wilson_ln_k(comp, t, p)`

**In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** The dimensionless natural logarithm of the K estimate.

**It fails when:** A component or state input breaks a stated rule or the result is not finite. The call raises an R error that names the input.

### wilson_pressure

**R:** `wilson_pressure(comp, t)`

**In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0.

**Result:** An estimated vapor pressure in Pa.

**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero. The call raises an R error that names the input.

### wilson_bubble_pressure

**R:** `wilson_bubble_pressure(comps, x, t)`

**In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty list; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** The estimated bubble pressure in Pa.

**It fails when:** An input breaks a stated rule, no finite result exists. The call raises an R error that names the input.

### wilson_bubble_temperature

**R:** `wilson_bubble_temperature(comps, x, p)`

**In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty list; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.

**Result:** The estimated bubble temperature in K.

**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps. The call raises an R error that names the input.

### wilson_dew_pressure

**R:** `wilson_dew_pressure(comps, y, t)`

**In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty list; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** The estimated dew pressure in Pa.

**It fails when:** An input breaks a stated rule, no finite result exists. The call raises an R error that names the input.

### wilson_dew_temperature

**R:** `wilson_dew_temperature(comps, y, p)`

**In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**Inputs:** `comps` (components): a nonempty list; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.

**Result:** The estimated dew temperature in K.

**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps. The call raises an R error that names the input.

### wilson_vapor_fraction

**R:** `wilson_vapor_fraction(comps, z, t, p)`

**In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.

**Inputs:** `comps` (components): a nonempty list; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1].

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through. The call raises an R error that names the input.

### wilson_flash

**R:** `wilson_flash(comps, z, t, p)`

**In plain words:** Estimates the vapor share and the contents of both phases. Use it for a quick separation estimate without an EOS equilibrium solve.

**Inputs:** `comps` (components): a nonempty list; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** A dimensionless vapor fraction; writes K and liquid x and vapor y. The fraction can be outside [0, 1].

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through. The call raises an R error that names the input.

### pt_flash

**R:** `pt_flash(mixture, z, t, p)`

**In plain words:** Finds how a feed divides into liquid and vapor at a set pressure and temperature. Use it to estimate a separator outlet.

**Inputs:** `mixture` (no unit): a checked Mixture. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** Flash with phase, vapor fraction v, liquid and vapor Z, and iteration count; writes x and y. Liquid and Vapor give both compositions as the normalized feed; Single marks a trivial solution and has a NaN vapor fraction.

**It fails when:** An input breaks a stated rule, a property is unavailable or nonfinite, or an iteration fails; flash limit is 500 steps. It does not run stability_test and can converge slowly near a critical point. The call raises an R error that names the input.

### tangent_plane_distance

**R:** `tangent_plane_distance(mixture, z, w, t, p)`

**In plain words:** Tests whether a proposed composition has an energy advantage over the feed. Use a negative result as evidence that the feed can separate.

**Inputs:** `mixture` (no unit): a checked Mixture. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `w` (1 or mol): trial composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** A dimensionless tangent-plane distance. Zero trial fractions contribute zero.

**It fails when:** An input breaks a stated rule, a positive trial entry has zero feed amount, a model calculation fails, or the result is nonfinite. The call raises an R error that names the input.

### stability_test

**R:** `stability_test(mixture, z, t, p)`

**In plain words:** Checks two trial splits for evidence that the feed can separate. Use it before accepting a single-phase state.

**Inputs:** `mixture` (no unit): a checked Mixture. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** The smaller dimensionless trial energy and its normalized composition in out; a negative value indicates instability. Zero can indicate a trivial trial, so this is a two-trial test, not a global proof.

**It fails when:** An input breaks a stated rule, a model calculation fails, a trial amount underflows, a result is nonfinite, or a trial exceeds 500 steps. The call raises an R error that names the input.

### saturation_pressure

**R:** `saturation_pressure(family, comp, t)`

**In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.

**Result:** Saturation pressure in Pa.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. The call raises an R error that names the input.

### saturation_z

**R:** `saturation_z(family, comp, t)`

**In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.

**Result:** Two dimensionless Z values in liquid, vapor order.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. The call raises an R error that names the input.

### saturation_temperature

**R:** `saturation_temperature(family, comp, p)`

**In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `p` (Pa): finite pressure > 0 and < pc.

**Result:** Saturation temperature in K.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps. The call raises an R error that names the input.

### bubble_pressure

**R:** `bubble_pressure(mixture, x, t)`

**In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.

**Inputs:** `mixture` (no unit): a checked Mixture. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** Pressure in Pa and the normalized new-phase composition in y.

**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc. The call raises an R error that names the input.

### dew_pressure

**R:** `dew_pressure(mixture, y, t)`

**In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.

**Inputs:** `mixture` (no unit): a checked Mixture. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** Pressure in Pa and the normalized new-phase composition in x.

**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc. The call raises an R error that names the input.

### pt_flash_stable

**R:** `pt_flash_stable(mixture, z, t, p)`

**In plain words:** Finds liquid and vapor compositions at a set temperature and pressure after checking the feed for instability.

**Inputs:** A valid mixture; the feed amounts `z` (finite, not negative, with a sum above 0); `t` (K) and `p` (Pa), both finite and above 0.

**Result:** The vapor fraction, the roots and the iteration count, the phase code, and the liquid and vapor compositions. A feed that the stability check finds stable gives a single phase, a vapor fraction that is not a number, and the feed as both compositions.

**It fails when:** An input is not valid, a property is not available, or the stability check or the split does not converge within 500 steps. The call raises an R error that names the input.

### alpha_derivs

**R:** `alpha_derivs(form, f1, f2, f3, tc, t)`

**In plain words:** Calculates how the attraction multiplier changes with temperature for a chosen alpha form.

**Inputs:** `form` (no unit): 0 for Redlich-Kwong 1949, 1 for Twu or 2 for Mathias-Copeman; `f1`, `f2` and `f3` are the finite dimensionless parameters of that form; `tc` (K) and `t` (K) are finite and above 0.

**Result:** Three values: alpha without unit, its first derivative in 1/K and its second derivative in 1/K².

**It fails when:** The temperature or a parameter is not valid, the Mathias-Copeman root factor is not positive, or a result is not finite. The call raises an R error that names the input.

### pure_a_derivs

**R:** `pure_a_derivs(family, form, f1, f2, f3, comp, t)`

**In plain words:** Calculates attraction and its temperature changes for one substance using a chosen alpha form.

**Inputs:** `family` (no unit), `form`, `f1`, `f2` and `f3` as for `alpha_derivs`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), and `t` (K), finite and above 0.

**Result:** Three values: the attraction a in Pa m⁶/mol², its first derivative in Pa m⁶/(mol² K) and its second derivative in Pa m⁶/(mol² K²).

**It fails when:** The component, the temperature or a form parameter is not valid, the root factor is not positive, or a result is not finite. The call raises an R error that names the input.

### pressure_alpha

**R:** `pressure_alpha(family, form, f1, f2, f3, comp, t, v)`

**In plain words:** Calculates the pressure of one substance using a chosen alpha form.

**Inputs:** `family`, `form`, `f1`, `f2`, `f3`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K, finite and above 0) and the molar volume `v` (m³/mol, finite and larger than the co-volume b).

**Result:** The pressure in Pa. A finite negative model pressure can be returned.

**It fails when:** The component, the temperature, a form parameter or the volume is not valid, or a result is not finite. The call raises an R error that names the input.

### z_alpha

**R:** `z_alpha(family, form, f1, f2, f3, comp, t, p, phase)`

**In plain words:** Finds the volume ratio of one substance to an ideal gas using a chosen alpha form.

**Inputs:** `family`, `form`, `f1`, `f2`, `f3`, a component `comp` (`tc` in K, `pc` in Pa and `omega` without unit, in [-1, 3]), `t` (K) and `p` (Pa), both finite and above 0, and `phase` (liquid, vapor or stable).

**Result:** The compressibility factor Z of the chosen phase, without unit.

**It fails when:** An input or the root factor is not valid, a result is not finite, or no physical root exists. The call raises an R error that names the input.

### ln_phi_alpha

**R:** `ln_phi_alpha(family, form, f1, f2, f3, comp, t, p, phase)`

**In plain words:** Calculates a correction for the tendency of one substance to leave a phase using a chosen alpha form.

**Inputs:** The same `family`, `form`, `f1`, `f2`, `f3`, component, `t` (K), `p` (Pa) and `phase` as `z_alpha`.

**Result:** The natural logarithm of the fugacity coefficient and the compressibility factor Z, both without unit.

**It fails when:** An input is not valid, a result is not finite, or no physical root exists. The call raises an R error that names the input.

### mixture_pressure_alpha

**R:** `mixture_pressure_alpha(mixture, forms, x, t, v)`

**In plain words:** Calculates mixture pressure with a chosen alpha form for each substance.

**Inputs:** A valid mixture; `forms`, which holds 4 numbers for each component (form, f1, f2, f3); the amounts `x` (one for each component, finite, not negative, with a sum above 0); `t` (K, finite and above 0); and the molar volume `v` (m³/mol, finite and larger than the b of the mixture).

**Result:** The pressure of the mixture in Pa. A finite negative model pressure can be returned.

**It fails when:** An amount, the temperature, a form parameter or the volume is not valid, a table is too short, or a result is not finite. The call raises an R error that names the input.

### mixture_z_alpha

**R:** `mixture_z_alpha(mixture, forms, x, t, p, phase)`

**In plain words:** Finds the volume ratio of a mixture to an ideal gas with a chosen alpha form for each substance.

**Inputs:** A valid mixture; `forms` and `x` as for `mixture_pressure_alpha`; `t` (K) and `p` (Pa), both finite and above 0; and `phase` (liquid, vapor or stable).

**Result:** The compressibility factor Z of the mixture for the chosen phase, without unit.

**It fails when:** An input or a table length is not valid, a result is not finite, or no physical root exists. The call raises an R error that names the input.

### mixture_ln_phi_alpha

**R:** `mixture_ln_phi_alpha(mixture, forms, x, t, p, phase)`

**In plain words:** Calculates phase corrections for every substance in a mixture using chosen alpha forms.

**Inputs:** The mixture, `forms`, `x`, `t`, `p` and `phase` of `mixture_z_alpha`.

**Result:** The natural logarithm of the fugacity coefficient of each component, without unit, and the compressibility factor Z of the mixture.

**It fails when:** An input or a table length is not valid, a result is not finite, or no physical root exists. The call raises an R error that names the input.

### ph_flash

**R:** `ph_flash(mixture, z, coefficients, reference, p, target, t_min, t_max)`

**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar enthalpy.

**Inputs:** A valid mixture; the feed amounts `z`; `coefficients`, the heat-capacity polynomial of each component (3 values for each component, row after row); `reference`, 4 values for each component (`t_ref` K, `p_ref` Pa, `h_ref` J/mol, `s_ref` J/(mol K)); `p` (Pa); `target`, the molar enthalpy (J/mol); `t_min` and `t_max` (K), the search limits.

**Result:** A list with `t` (K), `v`, `z_liquid`, `z_vapor`, `phase`, `iterations`, and the composition vectors `x` and `y`.

**It fails when:** Inputs are invalid, the caloric target has no endpoint bracket, the EOS fails, or iteration cannot meet the caloric residual tolerance. The call raises an R error that names the input.

**Method:** Integrates caller ideal-gas heat capacities, adds residual enthalpy, and bisects temperature around PT flash. Pure coexistence uses a saturation lever rule.

### ps_flash

**R:** `ps_flash(mixture, z, coefficients, reference, p, target, t_min, t_max)`

**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar entropy.

**Inputs:** A valid mixture; the feed amounts `z`; `coefficients`, the heat-capacity polynomial of each component (3 values for each component, row after row); `reference`, 4 values for each component (`t_ref` K, `p_ref` Pa, `h_ref` J/mol, `s_ref` J/(mol K)); `p` (Pa); `target`, the molar entropy (J/(mol K)); `t_min` and `t_max` (K), the search limits.

**Result:** A list with `t` (K), `v`, `z_liquid`, `z_vapor`, `phase`, `iterations`, and the composition vectors `x` and `y`.

**It fails when:** Inputs are invalid, the caloric target has no endpoint bracket, the EOS fails, or iteration cannot meet the caloric residual tolerance. The call raises an R error that names the input.

**Method:** Integrates Cp/T with ideal mixing entropy, adds residual entropy, and bisects temperature around PT flash. Pure coexistence uses a saturation lever rule.

### critical_point

**R:** `critical_point(mixture, z)`

**In plain words:** Finds the temperature, pressure and molar volume where the two phases of a mixture become identical.

**Inputs:** A valid mixture and the feed amounts `z` (finite, not negative, with a sum above 0).

**Result:** A list with the critical temperature `t` (K), pressure `p` (Pa) and volume `v` (m^3/mol of feed).

**It fails when:** Feed amounts or scratch are invalid, arithmetic has no finite value, or the critical-point iteration does not converge. The call raises an R error that names the input.

**Method:** Starts at the feed-weighted component critical temperature and a volume of 3.9 times the mixture covolume, then calls `critical_point_from`.

### critical_point_from

**R:** `critical_point_from(mixture, z, t_guess, v_guess)`

**In plain words:** Finds the critical point of a mixture from your temperature and volume estimate.

**Inputs:** A valid mixture; the feed amounts `z`; `t_guess` (K) and `v_guess` (m^3/mol), both finite and above 0.

**Result:** A list with the critical temperature `t` (K), pressure `p` (Pa) and volume `v` (m^3/mol of feed).

**It fails when:** Feed amounts, the estimate or scratch are invalid, arithmetic has no finite value, or the damped Newton iteration does not converge. The call raises an R error that names the input.

**Method:** Solves for a zero smallest eigenvalue of the scaled chemical-potential derivative matrix and a zero cubic derivative along its null direction, using Newton steps in log temperature and log volume.

### phase_envelope

**R:** `phase_envelope(mixture, z, t, npoints)`

**In plain words:** Follows a chosen number of points where a fixed liquid mixture begins to form vapor.

**Inputs:** A valid mixture; the feed amounts `z`; the start temperature `t` (K); `npoints`, a whole number from 1 through 100000.

**Result:** A list with `points` (a matrix with one row for each point: t in K, p in Pa, z_liquid, z_vapor), `incipient` (a matrix with one row of n amounts for each point), `count`, `max_temperature_index` and `max_pressure_index` (indices start at 1).

**It fails when:** Inputs or scratch are invalid, output space runs out, the seed cannot converge, or regular continuation fails. The error gives the number of complete points written. The call raises an R error that names the input.

**Method:** Newton correction of equal fugacities, with a step in the fastest changing log coordinate. The plain call fills the point buffer with a positive step of 1/32. See `phase_envelope_with_options` for branch and step choices.

### phase_envelope_with_options

**R:** `phase_envelope_with_options(mixture, z, t, branch, step, npoints)`

**In plain words:** Follows part of a bubble or dew curve, with a chosen direction, step size and number of points.

**Inputs:** A valid mixture; the feed amounts `z`; the start temperature `t` (K); `branch` (0 bubble, 1 dew); `step`, above 0; `npoints`, a whole number from 1 through 100000.

**Result:** A list with `points` (a matrix with one row for each point: t in K, p in Pa, z_liquid, z_vapor), `incipient` (a matrix with one row of n amounts for each point), `count`, `max_temperature_index` and `max_pressure_index` (indices start at 1).

**It fails when:** An argument is invalid, either output buffer is exhausted, or the Newton solver reaches a singular or nonconvergent boundary. The error preserves the count and prefix of complete samples. The call raises an R error that names the input.

**Method:** Uses the same continuation equations as `phase_envelope`; selecting `EnvelopeBranch::Dew` fixes the vapor feed instead of the liquid feed. The derivation is in `src/envelope.rs`.

### full_phase_envelope

**R:** `full_phase_envelope(mixture, z, t, step, npoints)`

**In plain words:** Joins the bubble and dew curves at the critical point and refines their highest temperature and pressure.

**Inputs:** A valid mixture; the feed amounts `z`; the start temperature `t` (K); `step`, above 0; `npoints`, the number of points on each branch (1 through 100000).

**Result:** A list with `points`, `incipient` and `count` as for `phase_envelope`, `critical_index` (starts at 1), `critical` (t, p, v), and `max_temperature` and `max_pressure` (t, p, z_liquid, z_vapor).

**It fails when:** Inputs or buffers are invalid, the critical-point solve fails, either branch cannot reach the critical neighbourhood within its point limit, or extremum refinement fails. Errors include a count of complete samples written. The call raises an R error that names the input.

**Method:** Solves the critical conditions, continues each equal-fugacity branch toward that point, joins them, and refines interior sampled maxima between neighbouring points with golden-section search. Near the critical singularity, continuation stops within one step of the critical point, or within eight steps if the corrector fails.

Not in this language: deltas, new, family, components, count, kij, log_term, ln_z_minus_b, m_factor_batch, alpha_batch, ln_phi_shift_batch, force_scalar_kernel, from_f64, to_f64, abs, sqrt, cbrt, exp, ln, ln_1p, cos, acos, mul_add, is_finite.

## Measured inputs

Plain calls do not change. A plain call gives the same type and the same result bits as before, and the package imports no uncertainty package.

A measured input is an S3 object of class `uncertain` with the fields `nominal` and `std_dev`. You give it in the same place as the plain number, under the same function name and in the same argument order. Give one value and one standard deviation for each measured input. The result is built with the operators of your class.

These functions take measured inputs: `m_factor`, `alpha`, `pure_a`, `pure_da_dt`, `pure_b`, `wilson_k`, `wilson_ln_k`, `wilson_pressure`, `ln_phi_shift`, `z_roots`, `z_phase`, `alpha_derivs`, `pure_a_derivs`, `pressure_alpha`, `z_alpha`, `ln_phi_alpha`, `saturation_pressure`, `saturation_z` and `saturation_temperature`.

| Plain call | Measured call |
| --- | --- |
| `pure_a(2L, methane, 250)` | `pure_a(2L, methane, t)` with `t$nominal == 250` and `t$std_dev == 0.5` |

The measured call supports the operators `+`, `-` and `*` of your class. The nominal result of the measured call has the same bits as the plain result. If one measured input is used in two calls, the difference of the results has the standard deviation of the combined slope, not that of two independent values. When an input has a function `covariance(other)`, the call uses it; without it the inputs are independent. A point where the plain call fails raises the same error, with the name of the input or output. A result near a corner or an input limit comes with a warning of the kind `near_limit`.

For the test doubles that check these calls, read `r/tests/testthat/test-uncertain.R`.

### version

`version()` returns the version string of the loaded C library. It takes no inputs.
Envelope functions allocate their own point and composition arrays, so callers do
not need the C buffer-size helper.

## Release notes

- 0.1.2: this page has a section for each function of the R package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
