# ricemath-cubic-eos

**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cubic-eos/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cubic-eos/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cubic-eos/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cubic-eos/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)

## In plain words

This library helps you estimate the pressure in a tank and how much space a gas or liquid needs.
It also estimates how much liquid forms when you cool a mixture.

You supply the properties of each substance, called a <abbr title="One substance in a mixture.">component</abbr>.
The library has no table of substance properties.
It uses a <abbr title="A mathematical model that relates pressure, temperature and volume.">cubic equation of state (EOS)</abbr> to describe the mixture.
Here, cubic means that the volume equation has a highest power of three.
A model result is an estimate whose accuracy depends on your substance data and model choice.

#### What you can do with it

- [Find the pressure in a vessel](#pressure) from its temperature and <abbr title="Volume per mole, in cubic metres per mole.">molar volume</abbr>.
- [Find possible liquid and gas volumes](#z_roots) at a chosen temperature and pressure.
- [Calculate liquid and gas amounts](#pt_flash_stable) for a <abbr title="The mixture before it separates.">feed</abbr> at a set pressure and temperature.
  This calculation is called a <abbr title="A calculation of the liquid and vapor shares and their compositions.">flash</abbr>.
- [Find when the first liquid drop forms](#dew_pressure) as pressure changes.
- [Calculate an energy correction](#residual_enthalpy) for a heat balance using <abbr title="An energy measure used to calculate heat transfer at constant pressure.">enthalpy</abbr>.
- [Find temperature from an energy target](#ph_flash) when pressure and enthalpy are known.

#### Who uses it

- Process engineers estimate the liquid collected in a <abbr title="A container with separate outlets for liquid and vapor.">separator</abbr>.
- Mechanical engineers estimate pressure changes in a vessel as its contents warm.
- Chemical researchers compare model choices against measurements for their mixtures.
- Software developers put these calculations into simulation programs and equipment tools.

#### Main topics

- [Model choices and pure substances](#model-choices-and-pure-substances).
  Choose a pressure model and prepare the data for one substance.
- [Mixtures and scaled parameters](#mixtures-and-scaled-parameters).
  Combine substance data into the values that the pressure model needs.
- [Volume states](#volumes-and-phase-roots).
  Find the possible volume states and select a liquid or gas state.
- [Phase comparisons and energy corrections](#fugacity-and-residual-properties).
  Compare the tendency of substances to move between liquid and gas, and calculate corrections to energy properties.
- [Liquid and gas amounts from supplied ratios](#phase-amounts-from-supplied-ratios).
  Find liquid and gas shares when you already know how each substance divides between them.
- [Quick starting estimates](#wilson-estimates).
  Make quick starting estimates before a more detailed calculation.
- [Liquid and gas splits](#equilibrium-flash-and-stability).
  Calculate the split and check whether a single state can separate.
- [First drops or bubbles](#saturation-and-first-drops-or-bubbles).
  Find conditions where liquid and gas begin to coexist.
- [Batch functions](#batch-functions).
  Apply the same calculation to several inputs in one call.
- [Number operations](#number-operations-through-float).
  Use the common number operations that support both available precisions.
- [Temperature from energy targets](#caloric-flashes-rust).
  Find temperature from pressure and an energy target.
- [Separation boundaries](#phase_envelope).
  Follow where separation begins and find where liquid and gas become indistinguishable.
- [Alternative mixing rules](#excess-gibbs-mixing-rules-and-asymmetric-interaction-matrices).
  Supply extra mixture information when the default rule does not suit your model.
- [Other temperature rules for attraction](#caller-supplied-alpha-functions).
  Choose another rule for how particle attraction changes with temperature.

#### A short worked example

Suppose a feed contains equal amounts of two components.
You already know their <abbr title="The ratio of a component's vapor mole fraction to its liquid mole fraction.">K values</abbr>: 2 and 0.5.
The <abbr title="The amount balance used to find the vapor share from K values.">Rachford-Rice equation</abbr> gives a gas share of 0.5.
Half the total amount is gas and half is liquid.
The liquid <abbr title="A component's share of the total amount, counted in moles.">mole fractions</abbr> are 1/3 and 2/3.
The gas mole fractions are 2/3 and 1/3.
For example, the first component's total share is `0.5 * (1/3) + 0.5 * (2/3) = 0.5`.

```rust
use ricemath_cubic_eos::{rachford_rice, phase_compositions};
let feed = [0.5_f64, 0.5];
let k = [2.0, 0.5];
let gas_share = rachford_rice(&feed, &k).unwrap();
let (mut liquid, mut gas) = ([0.0; 2], [0.0; 2]);
phase_compositions(&feed, &k, gas_share, &mut liquid, &mut gas).unwrap();
assert!((gas_share - 0.5).abs() < 1e-14);
assert!((liquid[0] - 1.0 / 3.0).abs() < 1e-14);
assert!((liquid[1] - 2.0 / 3.0).abs() < 1e-14);
assert!((gas[0] - 2.0 / 3.0).abs() < 1e-14);
assert!((gas[1] - 1.0 / 3.0).abs() < 1e-14);
```

This example checks the amount balance for supplied K values.
Use [a flash at set pressure and temperature](#pt_flash_stable) when the model must determine the split instead.

![A feed enters a separator; gas leaves above and liquid leaves below.](../images/overview-separator.svg)

The separator drawing is an illustration, not to scale.
The calculation returns amounts and <abbr title="The amounts or mole fractions of all components.">compositions</abbr>; it does not size a separator.

## Words to know

- **<abbr title="a gas or a liquid.">[Fluid](https://en.wikipedia.org/wiki/Fluid)</abbr>:** a gas or a liquid.
- **<abbr title="one substance in a mixture.">[Component](https://en.wikipedia.org/wiki/Component_(thermodynamics))</abbr>:** one substance in a mixture.
- **<abbr title="a unit for an amount of substance, based on the number of particles.">[Mole (mol)](https://en.wikipedia.org/wiki/Mole_(unit))</abbr>:** a unit for an amount of substance, based on the number of particles.
- **<abbr title="a component&#x27;s share of the total amount, counted in moles.">[Mole fraction](https://en.wikipedia.org/wiki/Mole_fraction)</abbr>:** a component's share of the total amount, counted in moles.
- **<abbr title="the amounts or mole fractions of all components.">[Composition](https://en.wikipedia.org/wiki/Chemical_composition)</abbr>:** the amounts or mole fractions of all components.
- **<abbr title="the mixture before it separates.">[Feed](https://en.wikipedia.org/wiki/Feedstock)</abbr>:** the mixture before it separates.
- **<abbr title="a container with separate outlets for liquid and vapor.">[Separator](https://en.wikipedia.org/wiki/Separator_(oil_production))</abbr>:** a container with separate outlets for liquid and vapor.
- **<abbr title="a part of a fluid with one physical form, such as liquid or gas.">[Phase](https://en.wikipedia.org/wiki/Phase_(matter))</abbr>:** a part of a fluid with one physical form, such as liquid or gas.
- **<abbr title="the gas phase of a substance that can also be liquid.">[Vapor](https://en.wikipedia.org/wiki/Vapor)</abbr>:** the gas phase of a substance that can also be liquid.
- **<abbr title="a state with no net transfer of a component between phases.">[Equilibrium](https://en.wikipedia.org/wiki/Thermodynamic_equilibrium)</abbr>:** a state with no net transfer of a component between phases.
- **<abbr title="a mathematical model that relates pressure, temperature and volume.">[Equation of state (EOS)](https://en.wikipedia.org/wiki/Equation_of_state)</abbr>:** a mathematical model that relates pressure, temperature and volume.
- **<abbr title="a model whose volume equation has a highest power of three.">[Cubic](https://en.wikipedia.org/wiki/Cubic_equations_of_state)</abbr>:** a model whose volume equation has a highest power of three.
- **<abbr title="one model choice, named van der Waals, SRK, PR or PR78 in this library.">[Family](https://en.wikipedia.org/wiki/Cubic_equations_of_state)</abbr>:** one model choice, named van der Waals, SRK, PR or PR78 in this library.
- **<abbr title="the Soave-Redlich-Kwong model.">[SRK](https://en.wikipedia.org/wiki/Cubic_equations_of_state)</abbr>:** the Soave-Redlich-Kwong model.
- **<abbr title="the Peng-Robinson model.">[PR](https://en.wikipedia.org/wiki/Cubic_equations_of_state)</abbr>:** the Peng-Robinson model.
- **<abbr title="the Peng-Robinson model with a revised rule for some substances.">[PR78](https://en.wikipedia.org/wiki/Cubic_equations_of_state)</abbr>:** the Peng-Robinson model with a revised rule for some substances.
- **<abbr title="the temperature and pressure where liquid and vapor become the same phase.">[Critical point](https://en.wikipedia.org/wiki/Critical_point_(thermodynamics))</abbr>:** the temperature and pressure where liquid and vapor become the same phase.
- **<abbr title="a number that describes a substance&#x27;s vapor-pressure behavior.">[Acentric factor (omega)](https://en.wikipedia.org/wiki/Acentric_factor)</abbr>:** a number that describes a substance's vapor-pressure behavior.
- **<abbr title="a model value that describes forces that draw particles together.">[Attraction parameter (a)](https://en.wikipedia.org/wiki/Cubic_equations_of_state)</abbr>:** a model value that describes forces that draw particles together.
- **<abbr title="a model value that accounts for the space taken by particles.">[Co-volume (b)](https://en.wikipedia.org/wiki/Cubic_equations_of_state)</abbr>:** a model value that accounts for the space taken by particles.
- **<abbr title="the multiplier that changes attraction with temperature.">[Alpha](https://en.wikipedia.org/wiki/Cubic_equations_of_state)</abbr>:** the multiplier that changes attraction with temperature.
- **<abbr title="the positive square root of alpha used by this model.">Root factor</abbr>:** the positive square root of alpha used by this model.
- **<abbr title="a supplied adjustment for the attraction between two components.">[Binary interaction (kij)](https://en.wikipedia.org/wiki/Combining_rules)</abbr>:** a supplied adjustment for the attraction between two components.
- **<abbr title="versions of a and b scaled by pressure and temperature, with no units.">[Reduced parameters (A and B)](https://en.wikipedia.org/wiki/Nondimensionalization)</abbr>:** versions of a and b scaled by pressure and temperature, with no units.
- **<abbr title="a ratio that compares a fluid&#x27;s molar volume with that of an ideal gas.">[Compressibility factor (Z)](https://en.wikipedia.org/wiki/Compressibility_factor)</abbr>:** a ratio that compares a fluid's molar volume with that of an ideal gas.
- **<abbr title="a reference model that ignores particle size and attraction.">[Ideal gas](https://en.wikipedia.org/wiki/Ideal_gas)</abbr>:** a reference model that ignores particle size and attraction.
- **<abbr title="a value that satisfies an equation.">[Root](https://en.wikipedia.org/wiki/Zero_of_a_function)</abbr>:** a value that satisfies an equation.
- **<abbr title="the available root with the least Gibbs energy in the model.">[Stable root](https://en.wikipedia.org/wiki/Gibbs_free_energy)</abbr>:** the available root with the least Gibbs energy in the model.
- **<abbr title="a factor that corrects ideal-gas behavior in phase-equilibrium calculations.">[Fugacity coefficient (phi)](https://en.wikipedia.org/wiki/Fugacity)</abbr>:** a factor that corrects ideal-gas behavior in phase-equilibrium calculations.
- **<abbr title="a logarithm with base e, where e is about 2.718.">[Natural logarithm (ln)](https://en.wikipedia.org/wiki/Natural_logarithm)</abbr>:** a logarithm with base e, where e is about 2.718.
- **<abbr title="an energy measure used to calculate heat transfer at constant pressure.">[Enthalpy](https://en.wikipedia.org/wiki/Enthalpy)</abbr>:** an energy measure used to calculate heat transfer at constant pressure.
- **<abbr title="a property used to track energy spread and reversible heat transfer.">[Entropy](https://en.wikipedia.org/wiki/Entropy)</abbr>:** a property used to track energy spread and reversible heat transfer.
- **<abbr title="an energy measure used at fixed temperature and volume.">[Helmholtz energy](https://en.wikipedia.org/wiki/Helmholtz_free_energy)</abbr>:** an energy measure used at fixed temperature and volume.
- **<abbr title="the constant that relates pressure, volume, amount and temperature in an ideal gas.">[Gas constant](https://en.wikipedia.org/wiki/Gas_constant)</abbr>:** the constant that relates pressure, volume, amount and temperature in an ideal gas.
- **<abbr title="the square root of the product of two values.">[Geometric mean](https://en.wikipedia.org/wiki/Geometric_mean)</abbr>:** the square root of the product of two values.
- **<abbr title="removal of a known root to reduce the degree of an equation.">[Deflation](https://en.wikipedia.org/wiki/Polynomial_long_division)</abbr>:** removal of a known root to reduce the degree of an equation.
- **<abbr title="a sum of terms with whole-number powers of a variable.">[Polynomial](https://en.wikipedia.org/wiki/Polynomial)</abbr>:** a sum of terms with whole-number powers of a variable.
- **<abbr title="one repeat of a solver update.">[Iteration](https://en.wikipedia.org/wiki/Iteration)</abbr>:** one repeat of a solver update.
- **<abbr title="a solver reaching its required small change or error.">[Convergence](https://en.wikipedia.org/wiki/Rate_of_convergence)</abbr>:** a solver reaching its required small change or error.
- **<abbr title="an energy measure used to compare equilibrium states at fixed temperature and pressure.">[Gibbs energy](https://en.wikipedia.org/wiki/Gibbs_free_energy)</abbr>:** an energy measure used to compare equilibrium states at fixed temperature and pressure.
- **<abbr title="the difference from the ideal gas at the same temperature and pressure.">[Residual property](https://en.wikipedia.org/wiki/Departure_function)</abbr>:** the difference from the ideal gas at the same temperature and pressure.
- **<abbr title="the rate at which one value changes as another value changes.">[Derivative](https://en.wikipedia.org/wiki/Derivative)</abbr>:** the rate at which one value changes as another value changes.
- **<abbr title="a dimensionless energy test that compares a trial composition with the feed.">[Tangent-plane distance](https://en.wikipedia.org/wiki/Gibbs_free_energy)</abbr>:** a dimensionless energy test that compares a trial composition with the feed.
- **<abbr title="the state where the first vapor forms from a liquid.">[Bubble point](https://en.wikipedia.org/wiki/Bubble_point)</abbr>:** the state where the first vapor forms from a liquid.
- **<abbr title="the state where the first liquid forms from a vapor.">[Dew point](https://en.wikipedia.org/wiki/Dew_point)</abbr>:** the state where the first liquid forms from a vapor.
- **<abbr title="the state where liquid and vapor coexist in equilibrium.">[Saturation](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium)</abbr>:** the state where liquid and vapor coexist in equilibrium.
- **<abbr title="the ratio of a component&#x27;s vapor mole fraction to its liquid mole fraction.">[K value](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium)</abbr>:** the ratio of a component's vapor mole fraction to its liquid mole fraction.
- **<abbr title="a quick estimate of K values from supplied critical properties and omega.">[Wilson estimate](https://en.wikipedia.org/wiki/Flash_evaporation)</abbr>:** a quick estimate of K values from supplied critical properties and omega.
- **<abbr title="the amount balance used to find the vapor share from K values.">[Rachford-Rice equation](https://en.wikipedia.org/wiki/Flash_evaporation)</abbr>:** the amount balance used to find the vapor share from K values.
- **<abbr title="a calculation of the liquid and vapor shares and their compositions.">[Flash](https://en.wikipedia.org/wiki/Flash_evaporation)</abbr>:** a calculation of the liquid and vapor shares and their compositions.
- **<abbr title="a flash at a specified pressure and temperature.">[PT flash](https://en.wikipedia.org/wiki/Flash_evaporation)</abbr>:** a flash at a specified pressure and temperature.
- **<abbr title="an extended balance calculation whose vapor share can be outside zero to one.">[Negative flash](https://en.wikipedia.org/wiki/Flash_evaporation)</abbr>:** an extended balance calculation whose vapor share can be outside zero to one.
- **<abbr title="a method that repeatedly updates estimates from the previous result.">[Successive substitution](https://en.wikipedia.org/wiki/Fixed-point_iteration)</abbr>:** a method that repeatedly updates estimates from the previous result.
- **<abbr title="a solver update that uses a derivative to choose the next estimate.">[Newton step](https://en.wikipedia.org/wiki/Newton%27s_method)</abbr>:** a solver update that uses a derivative to choose the next estimate.
- **<abbr title="a solver step that halves an interval containing a solution.">[Bisection](https://en.wikipedia.org/wiki/Bisection_method)</abbr>:** a solver step that halves an interval containing a solution.
- **<abbr title="a supplied shift of the model&#x27;s molar volume.">[Volume translation](https://en.wikipedia.org/wiki/Cubic_equations_of_state)</abbr>:** a supplied shift of the model's molar volume.
- **<abbr title="volume per mole, in cubic metres per mole (m³/mol).">[Molar volume](https://en.wikipedia.org/wiki/Molar_volume)</abbr>:** volume per mole, in cubic metres per mole (m³/mol).
- **<abbr title="the unit of absolute temperature; do not supply degrees Celsius.">[Kelvin (K)](https://en.wikipedia.org/wiki/Kelvin)</abbr>:** the unit of absolute temperature; do not supply degrees Celsius.
- **<abbr title="the pressure unit; do not supply bar.">[Pascal (Pa)](https://en.wikipedia.org/wiki/Pascal_(unit))</abbr>:** the pressure unit; do not supply bar.
- **<abbr title="a unit of energy.">[Joule (J)](https://en.wikipedia.org/wiki/Joule)</abbr>:** a unit of energy.
- **<abbr title="a ratio of the side next to an angle to the longest side in a right triangle.">[Cosine](https://en.wikipedia.org/wiki/Trigonometric_functions)</abbr>:** a ratio of the side next to an angle to the longest side in a right triangle.
- **<abbr title="the ratio of a circle&#x27;s circumference to its diameter.">[Pi](https://en.wikipedia.org/wiki/Pi)</abbr>:** the ratio of a circle's circumference to its diameter.
- **<abbr title="an angle unit, with a full turn equal to twice pi.">[Radian (rad)](https://en.wikipedia.org/wiki/Radian)</abbr>:** an angle unit, with a full turn equal to twice pi.
- **<abbr title="a value with no physical unit.">[Dimensionless (1)](https://en.wikipedia.org/wiki/Dimensionless_quantity)</abbr>:** a value with no physical unit.
- **<abbr title="a value that is neither infinity nor NaN, which means an undefined number.">[Finite](https://en.wikipedia.org/wiki/Floating-point_arithmetic)</abbr>:** a value that is neither infinity nor NaN, which means an undefined number.
- **<abbr title="a borrowed array of values supplied by the caller.">Slice</abbr>:** a borrowed array of values supplied by the caller.
- **<abbr title="a caller-owned slice used for temporary values.">Work slice</abbr>:** a caller-owned slice used for temporary values.
- **<abbr title="Rust number types with about seven and sixteen significant decimal digits.">[f32 and f64](https://en.wikipedia.org/wiki/Floating-point_arithmetic)</abbr>:** Rust number types with about seven and sixteen significant decimal digits.
- **<abbr title="the library trait that provides number operations for f32 and f64.">Float</abbr>:** the library trait that provides number operations for f32 and f64.
- **<abbr title="the math library used for the elementary number operations.">libm</abbr>:** the math library used for the elementary number operations.

- **<abbr title="the share of the total amount that is in the gas phase.">[Vapor fraction](https://en.wikipedia.org/wiki/Flash_evaporation)</abbr>:** the share of the total amount that is in the gas phase.
- **<abbr title="a check for whether a single phase can lower its energy by separating.">[Stability test](https://en.wikipedia.org/wiki/Thermodynamic_equilibrium)</abbr>:** a check for whether a single phase can lower its energy by separating.
- **<abbr title="a curve of conditions where a mixture starts to separate into liquid and vapor.">[Phase envelope](https://en.wikipedia.org/wiki/Phase_diagram)</abbr>:** a curve of conditions where a mixture starts to separate into liquid and vapor.
- **<abbr title="the energy needed per degree of temperature change under stated conditions.">[Heat capacity](https://en.wikipedia.org/wiki/Heat_capacity)</abbr>:** the energy needed per degree of temperature change under stated conditions.
- **<abbr title="a flash that finds temperature from pressure and an enthalpy or entropy target.">[Caloric flash](https://en.wikipedia.org/wiki/Flash_evaporation)</abbr>:** a flash that finds temperature from pressure and an enthalpy or entropy target.
- **<abbr title="a rule that combines pure-substance parameters into mixture parameters.">[Mixing rule](https://en.wikipedia.org/wiki/Combining_rules)</abbr>:** a rule that combines pure-substance parameters into mixture parameters.
- **<abbr title="the difference between a mixture&#x27;s Gibbs energy and that of an ideal mixture at the same temperature, pressure and composition.">[Excess Gibbs energy](https://en.wikipedia.org/wiki/Excess_molar_quantity)</abbr>:** the difference between a mixture's Gibbs energy and that of an ideal mixture at the same temperature, pressure and composition.
- **<abbr title="a factor that corrects ideal-mixture behavior for a component.">[Activity coefficient](https://en.wikipedia.org/wiki/Activity_coefficient)</abbr>:** a factor that corrects ideal-mixture behavior for a component.
- **<abbr title="a table whose entry for a component pair may differ when the pair order is reversed.">[Asymmetric matrix](https://en.wikipedia.org/wiki/Matrix_(mathematics))</abbr>:** a table whose entry for a component pair may differ when the pair order is reversed.

- **<abbr title="a group of inputs processed by one function call.">[Batch](https://en.wikipedia.org/wiki/Array_programming)</abbr>:** a group of inputs processed by one function call.
- **<abbr title="one number rather than an array of numbers.">[Scalar](https://en.wikipedia.org/wiki/Scalar_(mathematics))</abbr>:** one number rather than an array of numbers.
- **<abbr title="the number of significant digits a number type can retain.">[Precision](https://en.wikipedia.org/wiki/Floating-point_arithmetic)</abbr>:** the number of significant digits a number type can retain.

- **<abbr title="The rate at which a first derivative changes.">[Second derivative](https://en.wikipedia.org/wiki/Second_derivative)</abbr>:** The rate at which a first derivative changes.
- **<abbr title="A derivative evaluated from a differentiated formula rather than nearby sampled values.">[Analytic derivative](https://en.wikipedia.org/wiki/Derivative)</abbr>:** A derivative evaluated from a differentiated formula rather than nearby sampled values.
- **<abbr title="An estimate of a derivative from differences between nearby function values.">[Numerical difference](https://en.wikipedia.org/wiki/Finite_difference)</abbr>:** An estimate of a derivative from differences between nearby function values.
- **<abbr title="The gap from one to the next larger representable floating-point value.">[Machine epsilon](https://en.wikipedia.org/wiki/Machine_epsilon)</abbr>:** The gap from one to the next larger representable floating-point value.
- **<abbr title="Replacing a value by one representable in the chosen number type.">[Rounding](https://en.wikipedia.org/wiki/Rounding)</abbr>:** Replacing a value by one representable in the chosen number type.
- **<abbr title="A computed magnitude too large for the number type.">[Overflow](https://en.wikipedia.org/wiki/Arithmetic_overflow)</abbr>:** A computed magnitude too large for the number type.
- **<abbr title="A computed nonzero magnitude too small to retain at full precision.">[Underflow](https://en.wikipedia.org/wiki/Arithmetic_underflow)</abbr>:** A computed nonzero magnitude too small to retain at full precision.
- **<abbr title="A floating-point marker for an undefined numerical result.">[NaN](https://en.wikipedia.org/wiki/NaN)</abbr>:** A floating-point marker for an undefined numerical result.
- **<abbr title="A floating-point marker for an unbounded or overflowed magnitude.">[Infinity](https://en.wikipedia.org/wiki/IEEE_754)</abbr>:** A floating-point marker for an unbounded or overflowed magnitude.
- **<abbr title="Loss of relative accuracy when nearby quantities are subtracted.">[Cancellation](https://en.wikipedia.org/wiki/Catastrophic_cancellation)</abbr>:** Loss of relative accuracy when nearby quantities are subtracted.
- **<abbr title="A sum of values divided by their count, or a weighted sum when weights add to one.">[Arithmetic mean](https://en.wikipedia.org/wiki/Arithmetic_mean)</abbr>:** A sum of values divided by their count, or a weighted sum when weights add to one.
- **<abbr title="The reciprocal of the mean of reciprocal values.">[Harmonic mean](https://en.wikipedia.org/wiki/Harmonic_mean)</abbr>:** The reciprocal of the mean of reciprocal values.
- **<abbr title="A logarithm used as a solver variable instead of the original positive value.">[Log coordinate](https://en.wikipedia.org/wiki/Logarithm)</abbr>:** A logarithm used as a solver variable instead of the original positive value.
- **<abbr title="An interval whose endpoint residuals have opposite signs.">[Bracket](https://en.wikipedia.org/wiki/Root-finding_algorithms)</abbr>:** An interval whose endpoint residuals have opposite signs.
- **<abbr title="The allowed size of the difference between a model equation and its target.">[Residual tolerance](https://en.wikipedia.org/wiki/Errors_and_residuals)</abbr>:** The allowed size of the difference between a model equation and its target.
- **<abbr title="A solver update limited or replaced when it would leave a permitted region.">Guarded step</abbr>:** A solver update limited or replaced when it would leave a permitted region.
- **<abbr title="A Newton update shortened to improve the trial result.">[Damped Newton step](https://en.wikipedia.org/wiki/Newton%27s_method)</abbr>:** A Newton update shortened to improve the trial result.
- **<abbr title="Tracing a solution curve through a sequence of nearby solutions.">[Continuation](https://en.wikipedia.org/wiki/Numerical_continuation)</abbr>:** Tracing a solution curve through a sequence of nearby solutions.
- **<abbr title="The equation-solving stage that refines a predicted point on a solution curve.">[Corrector](https://en.wikipedia.org/wiki/Predictor%E2%80%93corrector_method)</abbr>:** The equation-solving stage that refines a predicted point on a solution curve.
- **<abbr title="One connected part of a solution curve.">[Branch](https://en.wikipedia.org/wiki/Numerical_continuation)</abbr>:** One connected part of a solution curve.
- **<abbr title="The liquid or vapor that first appears at a separation boundary.">[Incipient phase](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium)</abbr>:** The liquid or vapor that first appears at a separation boundary.
- **<abbr title="A scale factor for a direction that a matrix maps onto itself.">[Eigenvalue](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors)</abbr>:** A scale factor for a direction that a matrix maps onto itself.
- **<abbr title="A nonzero direction that a matrix maps to zero.">[Null direction](https://en.wikipedia.org/wiki/Kernel_(linear_algebra))</abbr>:** A nonzero direction that a matrix maps to zero.
- **<abbr title="The change of energy with added component amount under specified fixed conditions.">[Chemical potential](https://en.wikipedia.org/wiki/Chemical_potential)</abbr>:** The change of energy with added component amount under specified fixed conditions.
- **<abbr title="A solver speedup that estimates the slowest-decaying error direction.">[Dominant-eigenvalue acceleration](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors)</abbr>:** A solver speedup that estimates the slowest-decaying error direction.
- **<abbr title="A state where the local linear solver cannot determine a unique update.">[Singular](https://en.wikipedia.org/wiki/Invertible_matrix)</abbr>:** A state where the local linear solver cannot determine a unique update.
- **<abbr title="A local maximum or minimum of a quantity.">[Extremum](https://en.wikipedia.org/wiki/Maxima_and_minima)</abbr>:** A local maximum or minimum of a quantity.
- **<abbr title="An interval-reduction method for locating a one-variable extremum.">[Golden-section search](https://en.wikipedia.org/wiki/Golden-section_search)</abbr>:** An interval-reduction method for locating a one-variable extremum.
- **<abbr title="A balance that weights the two coexisting phase properties by their amounts.">[Lever rule](https://en.wikipedia.org/wiki/Lever_rule)</abbr>:** A balance that weights the two coexisting phase properties by their amounts.
- **<abbr title="A derivative with respect to one component amount while the required other quantities stay fixed.">[Partial term](https://en.wikipedia.org/wiki/Partial_derivative)</abbr>:** A derivative with respect to one component amount while the required other quantities stay fixed.
- **<abbr title="Integer arithmetic that stops at the type limit rather than wrapping around.">[Saturating arithmetic](https://en.wikipedia.org/wiki/Saturation_arithmetic)</abbr>:** Integer arithmetic that stops at the type limit rather than wrapping around.
- **<abbr title="The Rust integer type used for slice lengths and indices.">usize</abbr>:** The Rust integer type used for slice lengths and indices.
- **<abbr title="A value that is either true or false.">[Boolean](https://en.wikipedia.org/wiki/Boolean_data_type)</abbr>:** A value that is either true or false.
- **<abbr title="One input position and its matching result in a batch call.">Lane</abbr>:** One input position and its matching result in a batch call.
- **<abbr title="One processor instruction that acts on several data values at once.">[SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data)</abbr>:** One processor instruction that acts on several data values at once.
- **<abbr title="A multiplication followed by addition with one final rounding.">[Fused multiply-add](https://en.wikipedia.org/wiki/Multiply%E2%80%93accumulate_operation)</abbr>:** A multiplication followed by addition with one final rounding.
- **<abbr title="The function that raises e to the supplied power.">[Exponential](https://en.wikipedia.org/wiki/Exponential_function)</abbr>:** The function that raises e to the supplied power.
- **<abbr title="The nonnegative real number whose square is the supplied nonnegative value.">[Square root](https://en.wikipedia.org/wiki/Square_root)</abbr>:** The nonnegative real number whose square is the supplied nonnegative value.
- **<abbr title="The real number whose cube is the supplied value.">[Cube root](https://en.wikipedia.org/wiki/Cube_root)</abbr>:** The real number whose cube is the supplied value.
- **<abbr title="The angle from zero to pi whose cosine is the supplied value.">[Inverse cosine](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions)</abbr>:** The angle from zero to pi whose cosine is the supplied value.
- **<abbr title="The critical temperature and pressure supplied for a component.">[Critical constants](https://en.wikipedia.org/wiki/Critical_point_(thermodynamics))</abbr>:** The critical temperature and pressure supplied for a component.
- **<abbr title="Below the relevant critical temperature or pressure.">[Subcritical](https://en.wikipedia.org/wiki/Critical_point_(thermodynamics))</abbr>:** Below the relevant critical temperature or pressure.
- **<abbr title="Liquid and vapor present together in equilibrium.">[Coexistence](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium)</abbr>:** Liquid and vapor present together in equilibrium.
- **<abbr title="A search intended to cover all candidate regions rather than only nearby solutions.">[Global search](https://en.wikipedia.org/wiki/Global_optimization)</abbr>:** A search intended to cover all candidate regions rather than only nearby solutions.
- **<abbr title="An error sequence approximated by repeated multiplication by one factor.">[Geometric tail](https://en.wikipedia.org/wiki/Geometric_progression)</abbr>:** An error sequence approximated by repeated multiplication by one factor.
- **<abbr title="A caller-parameterized attraction multiplier built from powers and an exponential.">Twu form</abbr>:** A caller-parameterized attraction multiplier built from powers and an exponential.
- **<abbr title="A squared polynomial in one minus the square root of reduced temperature, with a separate above-critical rule.">Mathias-Copeman form</abbr>:** A squared polynomial in one minus the square root of reduced temperature, with a separate above-critical rule.
- **<abbr title="A mixing rule that matches supplied excess Gibbs energy while averaging co-volume linearly.">Huron-Vidal rule</abbr>:** A mixing rule that matches supplied excess Gibbs energy while averaging co-volume linearly.
- **<abbr title="A mixing rule that combines supplied excess Gibbs energy with a low-density pair constraint.">[Wong-Sandler rule](https://en.wikipedia.org/wiki/Wong%E2%80%93Sandler_mixing_rule)</abbr>:** A mixing rule that combines supplied excess Gibbs energy with a low-density pair constraint.
- **<abbr title="A requirement on model behavior as molar volume becomes large.">[Low-density constraint](https://en.wikipedia.org/wiki/Virial_expansion)</abbr>:** A requirement on model behavior as molar volume becomes large.
- **<abbr title="The loss of independent liquid and vapor equations as their states merge.">[Critical singularity](https://en.wikipedia.org/wiki/Critical_point_(thermodynamics))</abbr>:** The loss of independent liquid and vapor equations as their states merge.
- **<abbr title="The consecutive entries successfully written from the start of an output slice.">Prefix</abbr>:** The consecutive entries successfully written from the start of an output slice.
- **<abbr title="A Rust interface that specifies shared operations for types.">Trait</abbr>:** A Rust interface that specifies shared operations for types.
- **<abbr title="A Rust declaration that permits future variants beyond those known by a caller.">Non-exhaustive</abbr>:** A Rust declaration that permits future variants beyond those known by a caller.

- **<abbr title="Dividing each component amount by the total so the resulting shares sum to one.">[Normalization](https://en.wikipedia.org/wiki/Mole_fraction)</abbr>:** Dividing each component amount by the total so the resulting shares sum to one.
- **<abbr title="A table whose value is unchanged when its row and column indices are swapped.">[Symmetric matrix](https://en.wikipedia.org/wiki/Symmetric_matrix)</abbr>:** A table whose value is unchanged when its row and column indices are swapped.
- **<abbr title="The entries whose row and column indices are equal.">[Diagonal](https://en.wikipedia.org/wiki/Main_diagonal)</abbr>:** The entries whose row and column indices are equal.
- **<abbr title="A position number starting at zero for these slices.">[Index](https://en.wikipedia.org/wiki/Array_(data_structure))</abbr>:** A position number starting at zero for these slices.
- **<abbr title="A flat table layout that stores every entry of one row before the next row.">[Row order](https://en.wikipedia.org/wiki/Row-_and_column-major_order)</abbr>:** A flat table layout that stores every entry of one row before the next row.
- **<abbr title="An ordered collection of values addressed by position.">[Array](https://en.wikipedia.org/wiki/Array_(data_structure))</abbr>:** An ordered collection of values addressed by position.
- **<abbr title="A rule that combines inputs through weighted sums without products between those inputs.">[Linear rule](https://en.wikipedia.org/wiki/Linear_combination)</abbr>:** A rule that combines inputs through weighted sums without products between those inputs.
- **<abbr title="The accuracy restriction imposed by finite representable digits and numerical operations.">[Precision limit](https://en.wikipedia.org/wiki/Floating-point_arithmetic)</abbr>:** The accuracy restriction imposed by finite representable digits and numerical operations.
- **<abbr title="The saturation pressure rate with temperature obtained from the phase entropy and volume differences.">[Clapeyron slope](https://en.wikipedia.org/wiki/Clausius%E2%80%93Clapeyron_relation)</abbr>:** The saturation pressure rate with temperature obtained from the phase entropy and volume differences.
- **<abbr title="The behavior approached as volume per mole grows and density tends to zero.">[Low-density limit](https://en.wikipedia.org/wiki/Virial_expansion)</abbr>:** The behavior approached as volume per mole grows and density tends to zero.
- **<abbr title="A table of rates of change of several outputs with respect to several inputs.">[Derivative matrix](https://en.wikipedia.org/wiki/Jacobian_matrix_and_determinant)</abbr>:** A table of rates of change of several outputs with respect to several inputs.
- **<abbr title="The attraction parameter before applying the temperature multiplier.">[Critical attraction scale](https://en.wikipedia.org/wiki/Cubic_equations_of_state)</abbr>:** The attraction parameter before applying the temperature multiplier.
- **<abbr title="The chosen angle in a fixed range when many angles have the same trigonometric value.">[Principal angle](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions)</abbr>:** The chosen angle in a fixed range when many angles have the same trigonometric value.
- **<abbr title="The enthalpy change per degree at fixed pressure.">[Constant-pressure heat capacity (Cp)](https://en.wikipedia.org/wiki/Heat_capacity)</abbr>:** The enthalpy change per degree at fixed pressure.
- **<abbr title="The international system of measurement units used for the inputs and outputs.">[SI units](https://en.wikipedia.org/wiki/International_System_of_Units)</abbr>:** The international system of measurement units used for the inputs and outputs.
- **<abbr title="A step whose sign selects the initial tracing direction.">Signed step</abbr>:** A step whose sign selects the initial tracing direction.
- **<abbr title="A property that stays unchanged during an operation.">Invariant</abbr>:** A property that stays unchanged during an operation.

Wikipedia links are optional background reading, not citations for the implementation or its numerical bounds.

## How the parts fit together

The usual path starts with your substance data and ends with a property or a liquid and gas split.
The diagram shows that path.
The bullets give the same information without the drawing.

![Substance data form a mixture; scaled parameters lead to volume roots and properties, while flash functions find phase amounts and compositions.](../images/overview-call-flow.svg)

The call-flow drawing is an illustration, not to scale.

- **Choose and prepare.** Select a <abbr title="One model choice, named van der Waals, SRK, PR or PR78 in this library.">family</abbr>.
  The model choices are van der Waals, <abbr title="The Soave-Redlich-Kwong model.">SRK</abbr>, <abbr title="The Peng-Robinson model.">PR</abbr> and <abbr title="The Peng-Robinson model with a revised rule for some substances.">PR78</abbr>.
  Supply each component's <abbr title="The temperature and pressure where liquid and vapor become the same phase.">critical point</abbr> and <abbr title="A number that describes a substance's vapor-pressure behavior.">acentric factor</abbr>.
  Use [`pure_a`](#pure_a), [`pure_b`](#pure_b) and [`pure_da_dt`](#pure_da_dt) for one substance.
  [`alpha`](#alpha) gives the <abbr title="The multiplier that changes attraction with temperature.">alpha</abbr> multiplier alone.
- **Build the mixture.** [`Mixture::new`](#new) checks and borrows your component data and <abbr title="A supplied adjustment for the attraction between two components.">binary interaction</abbr> table.
  [`family`](#family), [`components`](#components), [`count`](#count) and [`kij`](#kij) inspect that mixture.
  Pass it with a <abbr title="The amounts or mole fractions of all components.">composition</abbr> and temperature to [`mixture_params`](#mixture_params).
  Its <abbr title="A model value that describes forces that draw particles together.">attraction parameter a</abbr> and <abbr title="A model value that accounts for the space taken by particles.">co-volume b</abbr> feed [`reduced`](#reduced) together with temperature and pressure.
  That method returns the <abbr title="Versions of a and b scaled by pressure and temperature, with no units.">reduced parameters A and B</abbr>.
  [`mixture_d2a_dt2`](#mixture_d2a_dt2) supplies the second temperature <abbr title="The rate at which one value changes as another value changes.">derivative</abbr> of attraction when needed.
- **Choose a volume state.** Pass A, B and the same family to [`z_roots`](#z_roots) for all available <abbr title="A value that satisfies an equation.">roots</abbr>, or to [`z_phase`](#z_phase) for one selected root.
  Its result is the <abbr title="A ratio that compares a fluid's molar volume with that of an ideal gas.">compressibility factor Z</abbr>.
  Convert it to molar volume with `v = Z * R * T / P`, where R is the <abbr title="The constant that relates pressure, volume, amount and temperature in an ideal gas.">gas constant</abbr>.
  [`pressure`](#pressure) is the alternative direction: it starts from a known molar volume.
  [`translated_volume`](#translated_volume) applies a caller-supplied <abbr title="A supplied shift of the model's molar volume.">volume translation</abbr> afterward.
  [`ln_phi_shift`](#ln_phi_shift) gives its matching correction for phase comparisons.
- **Calculate properties of that state.** Pass Z, mixture, composition, temperature and pressure to [`ln_phi`](#ln_phi) for <abbr title="A factor that corrects ideal-gas behavior in phase-equilibrium calculations.">fugacity coefficients</abbr> in <abbr title="A logarithm with base e, where e is about 2.718.">natural logarithm</abbr> form.
  A <abbr title="A part of a fluid with one physical form, such as liquid or gas.">phase</abbr> has its own composition and Z.
  The <abbr title="The difference from the ideal gas at the same temperature and pressure.">residual property</abbr> functions give corrections for [enthalpy](#residual_enthalpy), [<abbr title="A property used to track energy spread and reversible heat transfer.">entropy</abbr>](#residual_entropy) and [<abbr title="An energy measure used to compare equilibrium states at fixed temperature and pressure.">Gibbs energy</abbr>](#residual_gibbs).
  Add them to your <abbr title="A reference model that ignores particle size and attraction.">ideal gas</abbr> values at the same temperature and pressure.
- **Find the split.** If K values are known, call [`rachford_rice`](#rachford_rice), then feed its <abbr title="The share of the total amount that is in the gas phase.">vapor fraction</abbr> to [`phase_compositions`](#phase_compositions).
  The balance permits fractions outside zero to one; those extended results do not describe physical phase amounts.
  [`wilson_k`](#wilson_k) and the other [Wilson functions](#wilson-estimates) provide quick estimates.
  [`pt_flash`](#pt_flash) instead updates the split from the pressure model at fixed pressure and temperature.
  It does not call [`stability_test`](#stability_test).
  [`pt_flash_stable`](#pt_flash_stable) is the alternative that starts with a <abbr title="A check for whether a single phase can lower its energy by separating.">stability test</abbr>.
  The test uses a <abbr title="A dimensionless energy test that compares a trial composition with the feed.">tangent-plane distance</abbr>.
  Its limited starting trials do not guarantee a global search.
- **Find separation boundaries.** The [saturation functions](#saturation_pressure) find where a pure substance's liquid and <abbr title="The gas phase of a substance that can also be liquid.">vapor</abbr> coexist in <abbr title="A state with no net transfer of a component between phases.">equilibrium</abbr>.
  [`bubble_pressure`](#bubble_pressure) finds a mixture's first vapor; [`dew_pressure`](#dew_pressure) finds its first liquid.
  [`phase_envelope`](#phase_envelope) follows a <abbr title="A curve of conditions where a mixture starts to separate into liquid and vapor.">phase envelope</abbr> from one boundary point to the next.
  [`phase_envelope_with_options`](#phase_envelope_with_options) chooses the boundary and direction.
  [`critical_point`](#critical_point) and [`critical_point_from`](#critical_point_from) solve for a mixture critical point.
  [`full_phase_envelope`](#full_phase_envelope) joins boundary tracing with a critical-point calculation.
  Use [`critical_work_size`](#critical_work_size) and [`full_envelope_work_size`](#full_envelope_work_size) to size their temporary storage.
- **Start from an energy target.** [`ph_flash`](#ph_flash) uses pressure and enthalpy; [`ps_flash`](#ps_flash) uses pressure and entropy.
  Each finds temperature and a phase split.
  Both need your ideal-gas <abbr title="The energy needed per degree of temperature change under stated conditions.">heat capacity</abbr> data and reference values.
- **Choose another attraction or mixture rule.** The [caller-supplied alpha functions](#caller-supplied-alpha-functions) replace the temperature rule for attraction.
  Their `pressure`, `z` and `ln_phi` variants support that chosen rule for pure substances or mixtures.
  The [alternative mixing functions](#excess-gibbs-mixing-rules-and-asymmetric-interaction-matrices) use supplied interaction data or <abbr title="The difference between a mixture's Gibbs energy and that of an ideal mixture at the same temperature, pressure and composition.">excess Gibbs energy</abbr>.
  Choose `vdw_asym_params`, `huron_vidal_params` or `wong_sandler_params`, then pass its result and filled work storage to [`ln_phi_ge`](#ln_phi_ge).
  These are separate property paths; selecting one does not change the existing flash functions.
- **Supply storage and precision.** [Batch functions](#batch-functions) repeat selected scalar operations over arrays.
  [Float operations](#number-operations-through-float) support <abbr title="Rust number types with about seven and sixteen significant decimal digits.">f32 and f64</abbr>.
  A <abbr title="A borrowed array of values supplied by the caller.">slice</abbr> holds input or output values.
  A <abbr title="A caller-owned slice used for temporary values.">work slice</abbr> provides temporary storage.
  You own this storage; the library does not allocate it.

The public functions have matching number forms: `name` takes `f64`, `name_f32` takes `f32` and rounds one time, `name_u` takes measured numbers, and `name_ratio` takes integers and exact ratios. For example, `omega_a(Family::Pr)` returns `0.4572355289213822`, `m_factor_f32(Family::Pr, 0.0_f32)` returns `0.37464`, and `eos::m_factor_u(Family::Pr, Measured::new(0.0_f64, 0.1)?)` returns a measured value centered at `0.37464`. `ln_phi_shift_ratio((3, 100_000), 300, 100_000)` returns the exact fraction `-250_000_000_000/207_861_565_453_831`. A ratio result is exact when the function has a formula made from integer addition, subtraction, multiplication, division, and whole powers; otherwise it returns `f64`. A 64-bit integer that `f64` cannot hold is an error. The complete list is `docs/number-forms.tsv`.

#### Shared input rules

All numeric inputs use f32 or f64 through Float.
Use one precision for all numbers in a call.
A family input accepts any of the four Family choices and has no unit.
A component input has finite tc > 0 K, finite pc > 0 Pa, and finite omega in [-1, 3].
A composition has one finite nonnegative entry per component and a finite positive sum.
It can contain mole fractions (1) or amounts (mol); the function normalizes them.
In the sections below, n is the number of components.
For temperature-dependent attraction, the root factor must satisfy `1 + m (1 - sqrt(t / tc)) > 0` for every component.
The input checks do not establish the physical accuracy of a model for a substance.
Functions that return Error can report InvalidInput for bad inputs, NoValue for unavailable or nonfinite results, and NoConvergence for an iteration limit.
Output and work slices can be partly written when a call fails.
COBOL calls the C export of each function by name; `cobol/README.md` lists the arguments, units and errors of the mixture, saturation, stability and Wilson functions.

## Model choices and pure substances

These functions are in `eos`; the free functions are also at the crate root.
Call `deltas` as a method on a Family value.

### deltas
**In plain words:** Gives the two constants that set the shape of the chosen pressure model. Use them when you build your own calculation.

**More detail:** The pair sets the two volume offsets in the attraction denominator of a [cubic equation of state](https://en.wikipedia.org/wiki/Cubic_equations_of_state). Each family returns its own fixed pair without using temperature or composition.

**How it fits:** Use these constants with [`omega_a`](#omega_a) and [`omega_b`](#omega_b) when writing a model expression.

**Inputs:** `self` (no unit): any Family choice.

**Result:** Two dimensionless constants, d1 and d2.

**It fails when:** It has no error return.

**Method:** Selects stored constants for the family.

### omega_a
**In plain words:** Gives the fixed scale for attraction in your chosen model. Use it when you build a parameter calculation.

**More detail:** This constant sets the attraction scale at the critical point in a [cubic equation of state](https://en.wikipedia.org/wiki/Cubic_equations_of_state). The temperature multiplier is applied separately. The stored value is rounded to the selected number type.

**How it fits:** Call [`pure_a`](#pure_a) to include the component data and temperature rather than assembling the scale yourself.

**Inputs:** `family` (no unit): any Family choice.

**Result:** The dimensionless attraction constant.

**It fails when:** It has no error return.

**Method:** Selects the family constant and rounds it to the chosen precision.

**Sources:** this crate, kind derived. Method: [docs/methods/eos.md#omega_a](../methods/eos.md#omega_a).

### omega_b
**In plain words:** Gives the fixed scale for co-volume in your chosen model. Use it when you build a parameter calculation.

**More detail:** This constant sets the particle-space scale in a [cubic equation of state](https://en.wikipedia.org/wiki/Cubic_equations_of_state). Multiplying it by the gas constant and critical temperature, then dividing by critical pressure, gives co-volume. The stored value is rounded to the selected number type.

**How it fits:** Use [`pure_b`](#pure_b) to carry out that conversion for a component.

**Inputs:** `family` (no unit): any Family choice.

**Result:** The dimensionless co-volume constant.

**It fails when:** It has no error return.

**Method:** Selects the family constant and rounds it to the chosen precision.

**Sources:** this crate, kind derived. Method: [docs/methods/eos.md#omega_b](../methods/eos.md#omega_b).

### m_factor
**In plain words:** Tells you how strongly the model changes attraction with temperature for this substance. Use it to inspect the temperature rule.

**More detail:** The [Soave and Peng–Robinson temperature rules](https://en.wikipedia.org/wiki/Cubic_equations_of_state) use this factor to set how attraction varies with temperature. The calculation evaluates a polynomial in the acentric factor. PR78 switches polynomial above omega = 0.491; input omega must stay in [-1, 3].

**How it fits:** Pass the same family and omega to [`alpha`](#alpha) when you need the full temperature multiplier.

**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3].

**Result:** The dimensionless factor m.

**It fails when:** Omega is nonfinite or outside [-1, 3].

**Method:** Evaluates the family polynomial in f64 and rounds once; PR78 changes its rule above omega = 0.491.

**Sources:** Soave, G. (1972), none; Peng, D. Y. (1976), none. Method: [docs/methods/eos.md#m_factor](../methods/eos.md#m_factor).

### alpha
**In plain words:** Tells you how much to change attraction at a chosen temperature. Use it when you need the multiplier alone.

**More detail:** The [Soave-type alpha rule](https://en.wikipedia.org/wiki/Cubic_equations_of_state) first adjusts one by m times one minus the square root of the temperature ratio. Squaring that root factor gives alpha. The root factor must be positive; that check does not establish physical model accuracy.

**How it fits:** Use [`m_factor`](#m_factor) to inspect m or [`pure_a`](#pure_a) to include the attraction scale.

**Inputs:** `family` (no unit): any Family choice. `omega` (1): finite acentric factor in [-1, 3]. `tr` (1): finite temperature ratio T/Tc > 0; its root factor must be positive.

**Result:** The dimensionless attraction multiplier.

**It fails when:** Omega or tr breaks a stated rule, or the root factor is not positive; overflow can give infinity without an Error.

**Method:** Squares the temperature root factor.

**Sources:** Soave, G. (1972), none; Peng, D. Y. (1976), none. Method: [docs/methods/eos.md#alpha](../methods/eos.md#alpha).

### pure_a
**In plain words:** Finds how strongly one substance attracts itself at a temperature. Use it to prepare a model for a pure fluid.

**More detail:** The [cubic model attraction rule](https://en.wikipedia.org/wiki/Cubic_equations_of_state) starts from the family constant and the component critical properties. It multiplies that scale by alpha at the requested temperature. A positive root factor is required, and a nonfinite attraction is rejected.

**How it fits:** Use [`pure_b`](#pure_b) for the companion space parameter and [`pure_da_dt`](#pure_da_dt) for its temperature rate.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.

**Result:** Attraction a in Pa m⁶/mol².

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Scales the critical attraction parameter by alpha.

**Sources:** this crate, kind definition. Method: [docs/methods/eos.md#pure_a](../methods/eos.md#pure_a).

### pure_da_dt
**In plain words:** Finds how fast attraction changes as you heat one substance. Use it to calculate residual heat properties.

**More detail:** This is the [derivative](https://en.wikipedia.org/wiki/Derivative) of pure attraction with respect to temperature. It differentiates the alpha rule while keeping the component critical properties fixed. It requires the same positive root factor as the attraction calculation.

**How it fits:** Pair it with [`pure_a`](#pure_a) when building energy corrections such as [`residual_enthalpy`](#residual_enthalpy).

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. The root factor must be positive.

**Result:** The derivative da/dT in Pa m⁶/(mol² K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Differentiates the attraction rule analytically.

**Sources:** this crate, kind derived. Method: [docs/methods/eos.md#pure_da_dt](../methods/eos.md#pure_da_dt).

### pure_b
**In plain words:** Finds the model space taken by particles of one substance. Use it to prepare a pure-fluid calculation.

**More detail:** The [cubic co-volume rule](https://en.wikipedia.org/wiki/Cubic_equations_of_state) scales critical temperature divided by critical pressure with the gas constant and family constant. This parameter accounts for particle space. It is independent of the working temperature in these models.

**How it fits:** Combine it with [`pure_a`](#pure_a), or use [`mixture_params`](#mixture_params) to combine several components.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite.

**Result:** Co-volume b in m³/mol.

**It fails when:** A component field breaks a stated rule or the result is not finite.

**Method:** Scales the critical molar volume by the family constant.

## Mixtures and scaled parameters

Call `new` as `Mixture::new`.
Call `family`, `components`, `count` and `kij` on a Mixture value.
Call `reduced` on MixParams, and the two logarithm methods on Reduced.
Import `mixture_d2a_dt2` from `mixing`; `mixture_params` is also at the crate root.

**Sources:** this crate, kind definition. Method: [docs/methods/eos.md#pure_b](../methods/eos.md#pure_b).

### new
**In plain words:** Checks your substance data and makes a mixture that other functions can use. Call it before you calculate mixture properties.

**More detail:** This is a checked constructor for a [mixture model](https://en.wikipedia.org/wiki/Mixture). It borrows the component data and checks the supplied interaction table before later calculations use it. An empty interaction table means zero interactions; a supplied table must be symmetric with a zero diagonal.

**How it fits:** Inspect the result with [`components`](#components) and [`count`](#count), then call [`mixture_params`](#mixture_params).

**Inputs:** `family` (no unit): any Family choice. `comps` (components): at least one; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `kij` (1): empty for zeros, or n * n finite entries < 1 in row order; exact symmetry and zero diagonal.

**Result:** A Mixture that borrows the input slices.

**It fails when:** Components are empty, a component is invalid, or kij breaks a stated rule.

**Method:** Validates the component fields and interaction table before borrowing them.

### family
**In plain words:** Tells you which model a mixture uses. Use it to select matching root calculations.

**More detail:** This accessor returns the stored [cubic model](https://en.wikipedia.org/wiki/Cubic_equations_of_state) choice. It performs no property calculation and introduces no numerical approximation.

**How it fits:** Call it on a mixture made by [`new`](#new) to select the matching family for [`z_phase`](#z_phase).

**Inputs:** `self` (no unit): a checked Mixture.

**Result:** The stored Family choice.

**It fails when:** It has no error return.

**Method:** Reads the stored mixture data.

### components
**In plain words:** Gives you the original substance data in their input order. Use it to inspect the mixture inputs.

**More detail:** This accessor returns the borrowed [component](https://en.wikipedia.org/wiki/Component_(thermodynamics)) data. The input order is preserved, so each position still matches the composition and interaction inputs. No component values are recomputed.

**How it fits:** Use [`count`](#count) for the length or [`kij`](#kij) to inspect interactions in that same order.

**Inputs:** `self` (no unit): a checked Mixture.

**Result:** A borrowed slice of the checked Component values.

**It fails when:** It has no error return.

**Method:** Reads the stored mixture data.

### count
**In plain words:** Tells you how many substances the mixture contains. Use it to size your arrays.

**More detail:** This accessor returns the number of components in the checked [mixture](https://en.wikipedia.org/wiki/Mixture). It counts the stored slice entries exactly. A checked mixture always contains at least one component.

**How it fits:** Use the result to size the work and output slices for [`mixture_params`](#mixture_params) or [`pt_flash`](#pt_flash).

**Inputs:** `self` (no unit): a checked Mixture.

**Result:** An integer n >= 1 (no unit).

**It fails when:** It has no error return.

**Method:** Reads the stored mixture data.

### kij
**In plain words:** Gives the adjustment for attraction between two substances. Use it to inspect one pair in your mixture.

**More detail:** The interaction table adjusts each pair contribution in the [one-fluid mixing rule](https://en.wikipedia.org/wiki/Combining_rules). This accessor reads the row-order offset without validating the two indices. Keep each index below the component count; an out-of-range column can select another row.

**How it fits:** Use [`count`](#count) to bound the indices and [`mixture_params`](#mixture_params) to apply the table.

**Inputs:** `self` (no unit): a checked Mixture. `i`, `j` (no unit): zero-based indices; use each in 0..n.

**Result:** The dimensionless interaction value, or zero for an empty table or a missing flattened entry.

**It fails when:** It does not validate indices; index arithmetic can overflow and panic, and an oversized column can access another row.

**Method:** Looks up the flattened row-order offset, with zero for a missing entry.

### mixture_params
**In plain words:** Combines the substances into one set of model values at your chosen temperature. Use it before finding volumes or phase properties.

**More detail:** The [van der Waals one-fluid rule](https://en.wikipedia.org/wiki/Combining_rules) sums pair attractions using the geometric mean of the pure attractions and the supplied interactions. It averages co-volumes by mole fraction and differentiates the attraction sum for its temperature rate. Amounts are normalized, and each component must have a positive alpha root factor.

**How it fits:** Call [`reduced`](#reduced) on the result before [`z_roots`](#z_roots), or pass the same mixture to [`pressure`](#pressure).

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.

**Result:** MixParams: a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Uses the van der Waals one-fluid mixing rule with geometric-mean attraction and supplied interactions.

**Sources:** this crate, kind derived. Method: [docs/methods/mixing.md#mixture_params](../methods/mixing.md#mixture_params).

### mixture_d2a_dt2
**In plain words:** Finds how the temperature rate of attraction itself changes. Use it when a calculation needs a second temperature derivative.

**More detail:** This [second derivative](https://en.wikipedia.org/wiki/Second_derivative) measures the curvature of mixture attraction with temperature. The method differentiates the pair-attraction sum twice while keeping composition fixed. It uses the standard family alpha rule and requires a positive root factor for every component.

**How it fits:** Use [`mixture_params`](#mixture_params) for attraction and its first temperature derivative.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 3 * n entries (MIX_WORK * n). The root factor must be positive for every component.

**Result:** The second derivative of a in Pa m⁶/(mol² K²).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Differentiates the one-fluid attraction sum twice at fixed composition.

**Sources:** this crate, kind derived. Method: [docs/methods/mixing.md#mixture_d2a_dt2](../methods/mixing.md#mixture_d2a_dt2).

### reduced
**In plain words:** Converts mixture values into the scale used by the root solvers. Use it with the same temperature that made the mixture values.

**More detail:** This [nondimensionalization](https://en.wikipedia.org/wiki/Nondimensionalization) converts attraction and co-volume to the scales used by the cubic in Z. Attraction is multiplied by pressure and divided by the square of gas constant times temperature. Co-volume is multiplied by pressure and divided by gas constant times temperature; the method does not check inputs or overflow.

**How it fits:** Build the inputs with [`mixture_params`](#mixture_params), then pass A and B to [`z_phase`](#z_phase).

**Inputs:** `self`: MixParams with a in Pa m⁶/mol², b in m³/mol, and da_dt in Pa m⁶/(mol² K); da_dt is unused. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** Reduced with dimensionless A and B.

**It fails when:** It has no checks or error return; bad inputs or overflow can give nonfinite values.

**Method:** Scales a and b with temperature, pressure and the gas constant.

### log_term
**In plain words:** Gives the attraction part of a property calculation without losing small changes at low pressure. Use it when you build a residual-property calculation.

**More detail:** This helper evaluates the attraction logarithm in [cubic residual properties](https://en.wikipedia.org/wiki/Departure_function). It uses the logarithm of one plus a small change to retain small low-pressure terms. The van der Waals limit has a direct expression; input validity remains the caller's responsibility.

**How it fits:** Use [`ln_z_minus_b`](#ln_z_minus_b) for the space term, or [`ln_phi`](#ln_phi) for a complete coefficient calculation.

**Inputs:** `self`: Reduced with finite dimensionless B >= 0; A is unused. `family` (no unit): any Family choice. `z` (1): finite compressibility factor > B.

**Result:** The dimensionless attraction logarithm L.

**It fails when:** It has no checks or error return; invalid inputs can give NaN or infinity.

**Method:** Uses ln_1p for the log ratio, with the van der Waals limit handled directly.

### ln_z_minus_b
**In plain words:** Gives the particle-space part of a property calculation with care near ideal-gas behavior. Use it when you build a residual-property calculation.

**More detail:** This [logarithm](https://en.wikipedia.org/wiki/Natural_logarithm) measures the available space term after subtracting reduced co-volume from Z. Near ideal-gas behavior it evaluates the small departure from one with log-one-plus. It requires Z greater than B but does not check that condition.

**How it fits:** Use it with [`log_term`](#log_term) in custom properties, or call [`residual_gibbs`](#residual_gibbs) for the full energy correction.

**Inputs:** `self`: Reduced with finite dimensionless B >= 0; A is unused. `z` (1): finite compressibility factor > B.

**Result:** The dimensionless natural logarithm of Z minus B.

**It fails when:** It has no checks or error return; invalid inputs can give NaN or infinity.

**Method:** Uses ln_1p near the ideal-gas limit and the ordinary logarithm elsewhere.

## Volumes and phase roots

### z_roots
**In plain words:** Finds the possible volume states in the chosen model. Use it when you need to compare liquid and vapor states.

**More detail:** The [cubic root method](https://en.wikipedia.org/wiki/Cubic_equation) finds real Z values that satisfy the pressure model. Removing a known root reduces the remaining equation, and [Newton refinement](https://en.wikipedia.org/wiki/Newton%27s_method) improves the candidates. Only roots greater than B are returned, in ascending order; nearly repeated roots are numerically sensitive.

**How it fits:** Obtain A and B with [`reduced`](#reduced), or call [`z_phase`](#z_phase) when you need only one root.

**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0.

**Result:** Roots with count from 1 to 3 and that many dimensionless Z values in ascending order; ignore unused slots.

**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite.

**Method:** Solves the cubic, recovers the smaller roots by deflation, and refines the roots with Newton steps.

**Sources:** this crate, kind derived. Method: [docs/methods/roots.md#z_roots](../methods/roots.md#z_roots).

### z_phase
**In plain words:** Finds the volume state for liquid, vapor or the lowest-energy root. Use it when you need one state for a property calculation.

**More detail:** The [cubic equation](https://en.wikipedia.org/wiki/Cubic_equation) can admit several real volume states at one temperature and pressure. Liquid selects the smallest available root, and vapor selects the largest. Stable selects the least residual Gibbs energy among those roots, choosing the first on a tie.

**How it fits:** Use [`z_roots`](#z_roots) to inspect all candidates before passing a selected Z to [`ln_phi`](#ln_phi).

**Inputs:** `family` (no unit): any Family choice. `a` (1): finite reduced attraction A >= 0. `b` (1): finite reduced co-volume B > 0. `phase` (no unit): Liquid for smallest root, Vapor for largest, or Stable for least residual Gibbs energy; first root wins a tie.

**Result:** One dimensionless compressibility factor Z > B.

**It fails when:** A or B breaks a stated rule, no root is greater than B, or a required result is not finite.

**Method:** Selects from z_roots by size or residual Gibbs energy.

**Sources:** this crate, kind derived. Method: [docs/methods/roots.md#z_phase](../methods/roots.md#z_phase).

### pressure
**In plain words:** Finds the pressure of a mixture when you know its temperature and the space per mole. Use it for a volume state you already have.

**More detail:** The [cubic pressure equation](https://en.wikipedia.org/wiki/Cubic_equations_of_state) subtracts an attraction term from a particle-space term. It first mixes the component parameters at the supplied temperature. Volume must exceed mixture co-volume; cancellation between the two terms can reduce relative accuracy, and finite negative pressure is allowed.

**How it fits:** Use [`z_phase`](#z_phase) for the opposite direction, or [`translated_volume`](#translated_volume) to adjust an unshifted volume afterward.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `v` (m³/mol): finite volume > 0 and > the computed co-volume b. `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

**Result:** Pressure in Pa; the returned finite value can be negative.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Evaluates the chosen cubic pressure model without volume translation.

**Sources:** this crate, kind derived. Method: [docs/methods/volume.md#pressure](../methods/volume.md#pressure).

### translated_volume
**In plain words:** Adjusts the model volume with shifts that you supply. Use it when you have volume corrections for your substances.

**More detail:** The Peneloux-style [volume translation](https://en.wikipedia.org/wiki/Cubic_equations_of_state) subtracts the composition-weighted component shifts from the model volume. The shifts are caller inputs and do not depend on temperature in this operation. The arithmetic permits zero or negative translated volume, so check suitability for your application.

**How it fits:** Apply it after a volume calculation and use [`ln_phi_shift`](#ln_phi_shift) for the matching coefficient correction.

**Inputs:** `x` (1 or mol): finite amounts >= 0, with a finite sum > 0. `c` (m³/mol): one finite shift per entry of x; either sign. `v` (m³/mol): finite unshifted volume; either sign.

**Result:** The shifted molar volume in m³/mol; it can be zero or negative.

**It fails when:** The composition is invalid, c has the wrong length or a nonfinite value, v is nonfinite, or the result is nonfinite.

**Method:** Subtracts the composition-weighted shift from v.

**Sources:** this crate, kind definition. Method: [docs/methods/volume.md#translated_volume](../methods/volume.md#translated_volume).

### ln_phi_shift
**In plain words:** Finds the change to a component fugacity coefficient caused by a volume shift. Add it to that component's unshifted log coefficient.

**More detail:** The [volume-translation correction](https://en.wikipedia.org/wiki/Cubic_equations_of_state) is minus pressure times component shift divided by gas constant times temperature. Because the result is a logarithmic correction, adding it multiplies the original coefficient by the corresponding exponential factor. Both signs of finite shift are accepted.

**How it fits:** Add the result to the component output of [`ln_phi`](#ln_phi), and use [`translated_volume`](#translated_volume) for the volume correction.

**Inputs:** `c` (m³/mol): finite component shift; either sign. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** An additive dimensionless correction to ln phi.

**It fails when:** An input breaks a stated rule or the result is not finite.

**Method:** Scales the negative component shift by pressure divided by the gas constant and temperature.

## Fugacity and residual properties

**Sources:** this crate, kind derived. Method: [docs/methods/volume.md#ln_phi_shift](../methods/volume.md#ln_phi_shift).

### ln_phi
**In plain words:** Finds how each substance departs from ideal-gas behavior in one phase. Use it to compare the tendency of substances to move between liquid and vapor.

**More detail:** The [residual Helmholtz method](https://en.wikipedia.org/wiki/Helmholtz_free_energy) differentiates the mixture energy with respect to component amount. It returns the logarithmic correction for each component at the supplied composition and Z. Stable logarithms retain small low-pressure contributions, and the expression is defined at any valid Z greater than B, including a rounded root.

**How it fits:** Choose a Z with [`z_phase`](#z_phase) first, or use [`pt_flash_stable`](#pt_flash_stable) to find both equilibrium phases.

**Inputs:**

- `mix` (no unit): a checked Mixture, made with new.
- `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0.
- `t` (K): finite temperature > 0.
- `p` (Pa): finite pressure > 0.
- `z` (1): finite compressibility factor > 0 and > B at this state.
- `work` (temporary values): at least 3 * n entries (MIX_WORK * n).
- `out` (1): writable output with at least n entries.

**Result:** Writes n dimensionless natural logarithms of fugacity coefficients.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Uses the derivative of residual Helmholtz energy with stable logarithms.

**Sources:** this crate, kind derived. Method: [docs/methods/fugacity.md#ln_phi](../methods/fugacity.md#ln_phi).

### residual_enthalpy
**In plain words:** Finds the energy correction to an ideal-gas heat calculation. Add it to the ideal-gas enthalpy at the same temperature and pressure.

**More detail:** The [departure-function method](https://en.wikipedia.org/wiki/Departure_function) gives the real-model enthalpy minus ideal-gas enthalpy at the same temperature and pressure. It combines the volume departure with attraction and its temperature derivative. Stable logarithms help near ideal-gas behavior; the supplied Z must be greater than B.

**How it fits:** Select Z with [`z_phase`](#z_phase), or use [`ph_flash`](#ph_flash) to find temperature from total enthalpy.

**Inputs:**

- `mix` (no unit): a checked Mixture, made with new.
- `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0.
- `t` (K): finite temperature > 0.
- `p` (Pa): finite pressure > 0.
- `z` (1): finite compressibility factor > 0 and > B at this state.
- `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

**Result:** Residual enthalpy in J/mol.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Combines the cubic residual-property terms with stable logarithms.

**Sources:** this crate, kind derived. Method: [docs/methods/residual.md#residual_enthalpy](../methods/residual.md#residual_enthalpy).

### residual_entropy
**In plain words:** Finds the entropy correction to an ideal-gas calculation. Add it to ideal-gas entropy at the same temperature and pressure.

**More detail:** The [departure-function method](https://en.wikipedia.org/wiki/Departure_function) gives the model entropy minus ideal-gas entropy at the same temperature and pressure. It combines the available-space logarithm with the temperature derivative of attraction. The routine uses stable logarithms and requires Z greater than B.

**How it fits:** Use [`residual_enthalpy`](#residual_enthalpy) for the companion energy correction, or [`ps_flash`](#ps_flash) to invert a total entropy target.

**Inputs:**

- `mix` (no unit): a checked Mixture, made with new.
- `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0.
- `t` (K): finite temperature > 0.
- `p` (Pa): finite pressure > 0.
- `z` (1): finite compressibility factor > 0 and > B at this state.
- `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

**Result:** Residual entropy in J/(mol K).

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Combines the cubic residual-property terms with stable logarithms.

**Sources:** this crate, kind derived. Method: [docs/methods/residual.md#residual_entropy](../methods/residual.md#residual_entropy).

### residual_gibbs
**In plain words:** Finds the energy correction used to compare phase states. Use it with the ideal-gas Gibbs energy at the same temperature and pressure.

**More detail:** The [departure-function method](https://en.wikipedia.org/wiki/Departure_function) gives the model Gibbs energy minus its ideal-gas value at the same temperature and pressure. It combines the Z departure, space logarithm and attraction term. Cancellation can reduce relative accuracy for liquids even though the logarithms use stable forms.

**How it fits:** Use [`z_phase`](#z_phase) to select the root with least residual Gibbs energy, or [`residual_enthalpy`](#residual_enthalpy) for a heat balance.

**Inputs:**

- `mix` (no unit): a checked Mixture, made with new.
- `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0.
- `t` (K): finite temperature > 0.
- `p` (Pa): finite pressure > 0.
- `z` (1): finite compressibility factor > 0 and > B at this state.
- `work` (temporary values): at least 3 * n entries (MIX_WORK * n).

**Result:** Residual Gibbs energy in J/mol.

**It fails when:** An input breaks a stated rule, the root factor is not positive, or a computed result is not finite.

**Method:** Combines the cubic residual-property terms with stable logarithms.

## Phase amounts from supplied ratios

**Sources:** this crate, kind derived. Method: [docs/methods/residual.md#residual_gibbs](../methods/residual.md#residual_gibbs).

### rachford_rice
**In plain words:** Finds the share of a feed that becomes vapor for K values you already know. Use it to solve the amount balance without a full fluid model.

**More detail:** The [Rachford–Rice equation](https://en.wikipedia.org/wiki/Flash_evaporation) enforces the component amount balances for supplied K values. Guarded [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) fall back to [bisection](https://en.wikipedia.org/wiki/Bisection_method) when needed. The solver permits an extended fraction outside zero to one and stops with an error after 200 steps.

**How it fits:** Pass its result to [`phase_compositions`](#phase_compositions), or use [`wilson_vapor_fraction`](#wilson_vapor_fraction) when K values must first be estimated.

**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry.

**Result:** A dimensionless vapor fraction, which can be outside [0, 1] for a negative flash.

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps.

**Method:** Solves the Rachford-Rice balance with guarded Newton steps and bisection.

**Sources:** Rachford, H. H. (1952), none. Method: [docs/methods/rachford_rice.md#rachford_rice](../methods/rachford_rice.md#rachford_rice).

### phase_compositions
**In plain words:** Finds what is in the liquid and vapor when their relative amounts are known. Use it after solving for the vapor share.

**More detail:** The [flash amount balance](https://en.wikipedia.org/wiki/Flash_evaporation) divides each feed share by one plus the product of vapor fraction and the difference between K and one. Multiplying that liquid share by K gives the vapor share. Each positive feed contribution needs a positive denominator; both phase sums equal one when the supplied fraction solves the balance.

**How it fits:** Call [`rachford_rice`](#rachford_rice) first, or use [`wilson_flash`](#wilson_flash) to estimate K and perform both steps.

**Inputs:** `z` (1 or mol): feed composition with one or more finite entries >= 0 and a finite sum > 0. `k` (1): exactly one finite K value > 0 per feed entry. `v` (1): finite vapor fraction; for each positive feed entry, 1 + v * (k - 1) must be > 0. `x`, `y` (1): writable liquid and vapor outputs, each with at least one slot per feed entry.

**Result:** Writes liquid x and vapor y; with a balance root, each phase sums to one.

**It fails when:** An input breaks a stated rule or an output value is not finite.

**Method:** Uses the component amount balance and multiplies liquid fractions by K.

## Wilson estimates

These functions are in `wilson`.
Only `wilson_k`, `wilson_ln_k` and `wilson_pressure` are also at the crate root.

**Sources:** Rachford, H. H. (1952), none. Method: [docs/methods/rachford_rice.md#phase_compositions](../methods/rachford_rice.md#phase_compositions).

### wilson_k
**In plain words:** Estimates how much a substance favors vapor over liquid. Use it as a quick starting ratio for a flash.

**More detail:** The Wilson correlation estimates the component ratio used in [flash calculations](https://en.wikipedia.org/wiki/Flash_evaporation) from critical properties and acentric factor. It divides the estimated pure vapor pressure by the working pressure. It is a starting estimate rather than an EOS equilibrium result; an exponential can underflow to zero.

**How it fits:** Use [`wilson_ln_k`](#wilson_ln_k) for log ratios, or feed K values to [`rachford_rice`](#rachford_rice).

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** A dimensionless K estimate.

**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.

**Method:** Uses the Wilson correlation from supplied critical properties and omega.

**Sources:** this crate, kind published. Method: [docs/methods/wilson.md#wilson_k](../methods/wilson.md#wilson_k).

### wilson_ln_k
**In plain words:** Estimates the vapor-to-liquid ratio on a logarithmic scale. Use it to start a flash that updates log ratios.

**More detail:** The Wilson correlation gives a starting ratio for a [flash calculation](https://en.wikipedia.org/wiki/Flash_evaporation) on the natural-logarithm scale. It combines a log pressure ratio with the temperature-dependent critical-property correction. Working directly in logs avoids first forming an extreme exponential K value.

**How it fits:** Use [`wilson_k`](#wilson_k) when an ordinary ratio is needed, or [`pt_flash`](#pt_flash) to update ratios with the EOS.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0.

**Result:** The dimensionless natural logarithm of the K estimate.

**It fails when:** A component or state input breaks a stated rule or the result is not finite.

**Method:** Uses the Wilson correlation from supplied critical properties and omega.

**Sources:** this crate, kind published. Method: [docs/methods/wilson.md#wilson_ln_k](../methods/wilson.md#wilson_ln_k).

### wilson_pressure
**In plain words:** Estimates the pressure where a pure substance can change between liquid and vapor. Use it as a starting pressure for a more detailed model.

**More detail:** The Wilson correlation makes a pure [vapor-pressure](https://en.wikipedia.org/wiki/Vapor_pressure) estimate from critical pressure, temperature and acentric factor. Its exponential temperature factor equals one at the critical temperature. This is an estimate for initialization; underflow can produce zero.

**How it fits:** Use [`saturation_pressure`](#saturation_pressure) to enforce pure-fluid equilibrium with the chosen EOS.

**Inputs:** `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0.

**Result:** An estimated vapor pressure in Pa.

**It fails when:** A component or state input breaks a stated rule or the result is not finite; an exponential can underflow to zero.

**Method:** Uses the Wilson correlation from supplied critical properties and omega.

**Sources:** this crate, kind published. Method: [docs/methods/wilson.md#wilson_pressure](../methods/wilson.md#wilson_pressure).

### wilson_bubble_pressure
**In plain words:** Estimates the pressure where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**More detail:** The Wilson estimate forms an [arithmetic mean](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean) of pure estimated vapor pressures with liquid mole-fraction weights. This makes the first-vapor amount balance hold for those estimates. It does not equalize EOS fugacities.

**How it fits:** Use [`wilson_pressure`](#wilson_pressure) for one component or [`bubble_pressure`](#bubble_pressure) for an EOS calculation.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** The estimated bubble pressure in Pa.

**It fails when:** An input breaks a stated rule, no finite result exists.

**Method:** Combines pure Wilson pressures with composition weights.

**Sources:** this crate, kind algorithm. Method: [docs/methods/wilson.md#wilson_bubble_pressure](../methods/wilson.md#wilson_bubble_pressure).

### wilson_bubble_temperature
**In plain words:** Estimates the temperature where the first vapor forms from a liquid. Use it for a quick estimate before a full equilibrium calculation.

**More detail:** The Wilson bubble balance is solved at fixed pressure by varying inverse temperature. Guarded [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) and [bisection](https://en.wikipedia.org/wiki/Bisection_method) find where the liquid-weighted estimated pressures equal the supplied pressure. The temperature solve is limited to 100 steps and retains the accuracy limits of Wilson estimates.

**How it fits:** Use [`wilson_bubble_pressure`](#wilson_bubble_pressure) when temperature is known, or [`bubble_pressure`](#bubble_pressure) for an EOS boundary pressure.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.

**Result:** The estimated bubble temperature in K.

**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps.

**Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

**Sources:** this crate, kind algorithm. Method: [docs/methods/wilson.md#wilson_bubble_temperature](../methods/wilson.md#wilson_bubble_temperature).

### wilson_dew_pressure
**In plain words:** Estimates the pressure where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**More detail:** The Wilson estimate forms a weighted [harmonic mean](https://en.wikipedia.org/wiki/Harmonic_mean) of pure estimated vapor pressures. Vapor composition supplies the weights. It solves the estimated first-liquid balance without an EOS equilibrium solve.

**How it fits:** Use [`dew_pressure`](#dew_pressure) for an EOS boundary, or [`wilson_dew_temperature`](#wilson_dew_temperature) when pressure is known instead.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0.

**Result:** The estimated dew pressure in Pa.

**It fails when:** An input breaks a stated rule, no finite result exists.

**Method:** Combines pure Wilson pressures with composition weights.

**Sources:** this crate, kind algorithm. Method: [docs/methods/wilson.md#wilson_dew_pressure](../methods/wilson.md#wilson_dew_pressure).

### wilson_dew_temperature
**In plain words:** Estimates the temperature where the first liquid forms from a vapor. Use it for a quick estimate before a full equilibrium calculation.

**More detail:** The Wilson dew balance varies inverse temperature until the vapor-weighted reciprocal pressure relation is satisfied. It uses guarded [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) with [bisection](https://en.wikipedia.org/wiki/Bisection_method). It can stop after 100 steps and remains a correlation estimate.

**How it fits:** Use [`wilson_dew_pressure`](#wilson_dew_pressure) for a known temperature or [`dew_pressure`](#dew_pressure) for an EOS pressure calculation.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `p` (Pa): finite pressure > 0.

**Result:** The estimated dew temperature in K.

**It fails when:** An input breaks a stated rule, no finite result exists, or the temperature solver exceeds 100 steps.

**Method:** Solves the Wilson phase balance in inverse temperature with guarded Newton steps and bisection.

**Sources:** this crate, kind algorithm. Method: [docs/methods/wilson.md#wilson_dew_temperature](../methods/wilson.md#wilson_dew_temperature).

### wilson_vapor_fraction
**In plain words:** Estimates the vapor share from temperature, pressure and substance data. Use it when a quick split estimate is enough.

**More detail:** This combines a Wilson starting estimate with the [Rachford–Rice balance](https://en.wikipedia.org/wiki/Flash_evaporation). It writes the estimated K values before solving for the vapor fraction. The fraction can lie outside zero to one, and positive feed components must have K values on both sides of one.

**How it fits:** Use [`wilson_flash`](#wilson_flash) when phase compositions are also needed, or [`pt_flash_stable`](#pt_flash_stable) for an EOS split.

**Inputs:** `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3]. `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `p` (Pa): finite pressure > 0. `k` (1): writable K output with at least n entries.

**Result:** A dimensionless vapor fraction; writes K. The fraction can be outside [0, 1].

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through.

**Method:** Computes Wilson K values, then solves the Rachford-Rice balance.

**Sources:** this crate, kind algorithm. Method: [docs/methods/wilson.md#wilson_vapor_fraction](../methods/wilson.md#wilson_vapor_fraction).

### wilson_flash
**In plain words:** Estimates the vapor share and the contents of both phases. Use it for a quick separation estimate without an EOS equilibrium solve.

**More detail:** This estimate chains Wilson K values, the [Rachford–Rice balance](https://en.wikipedia.org/wiki/Flash_evaporation) and component amount balances. It returns a vapor share and both phase compositions without updating K from EOS fugacities. Extended shares outside zero to one are possible and do not represent physical phase amounts.

**How it fits:** Use [`wilson_vapor_fraction`](#wilson_vapor_fraction) for the share alone or [`pt_flash_stable`](#pt_flash_stable) for a stability-screened EOS calculation.

**Inputs:**

- `comps` (components): a nonempty slice; each has finite tc > 0 K, pc > 0 Pa, and omega in [-1, 3].
- `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0.
- `t` (K): finite temperature > 0.
- `p` (Pa): finite pressure > 0.
- `k` (1): writable K output with at least n entries.
- `x`, `y` (1): writable liquid and vapor outputs, each with at least n entries.

**Result:** A dimensionless vapor fraction; writes K and liquid x and vapor y. The fraction can be outside [0, 1].

**It fails when:** An input breaks a stated rule, or the positive feed entries do not have K values both above and below 1; the solver can exceed 200 steps. Component errors and nonfinite results also pass through.

**Method:** Computes Wilson K values, then solves the Rachford-Rice balance and phase compositions.

## Equilibrium flash and stability

Import `pt_flash` from the crate root.
Import `tangent_plane_distance` and `stability_test` from `fugacity`.

**Sources:** this crate, kind algorithm. Method: [docs/methods/wilson.md#wilson_flash](../methods/wilson.md#wilson_flash).

### pt_flash
**In plain words:** Finds how a feed divides into liquid and vapor at a set pressure and temperature. Use it to estimate a separator outlet.

**More detail:** The [successive-substitution method](https://en.wikipedia.org/wiki/Fixed-point_iteration) updates log K values from liquid and vapor fugacity coefficients. Each update solves the extended amount balance until the log ratios change little enough. The call has a 500-step limit and does not perform a stability test, so its single-phase decisions have the limits stated below.

**How it fits:** Use [`pt_flash_stable`](#pt_flash_stable) for stability screening or [`wilson_flash`](#wilson_flash) for a quick starting estimate.

**Inputs:**

- `mix` (no unit): a checked Mixture, made with new.
- `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0.
- `t` (K): finite temperature > 0.
- `p` (Pa): finite pressure > 0.
- `work` (temporary values): at least 6 * n entries (FLASH_WORK * n).
- `x`, `y` (1): writable liquid and vapor outputs, each with at least n entries.

**Result:** Flash with phase, vapor fraction v, liquid and vapor Z, and iteration count; writes x and y. Liquid and Vapor give both compositions as the normalized feed; Single marks a trivial solution and has a NaN vapor fraction.

**It fails when:** An input breaks a stated rule, a property is unavailable or nonfinite, or an iteration fails; flash limit is 500 steps. It does not run stability_test and can converge slowly near a critical point.

**Method:** Starts with Wilson log K values and updates them by successive substitution of phase fugacity coefficients.

**Sources:** this crate, kind derived. Method: [docs/methods/flash.md#pt_flash](../methods/flash.md#pt_flash).

### tangent_plane_distance
**In plain words:** Tests whether a proposed composition has an energy advantage over the feed. Use a negative result as evidence that the feed can separate.

**More detail:** The [Gibbs-energy stability test](https://en.wikipedia.org/wiki/Gibbs_free_energy) compares a trial composition with the tangent energy reference at the feed. It weights logarithmic composition and fugacity differences by the trial shares. A negative value proves an energy advantage for that trial; a nonnegative value for one trial does not exclude all possible splits.

**How it fits:** Use [`stability_test`](#stability_test) to refine two starting trials, or [`pt_flash_stable`](#pt_flash_stable) to include screening in a flash.

**Inputs:**

- `mix` (no unit): a checked Mixture, made with new.
- `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0.
- `w` (1 or mol): trial composition with n finite entries >= 0 and a finite sum > 0.
- `t` (K): finite temperature > 0.
- `p` (Pa): finite pressure > 0.
- `work` (temporary values): at least 5 * n entries.

**Result:** A dimensionless tangent-plane distance. Zero trial fractions contribute zero.

**It fails when:** An input breaks a stated rule, a positive trial entry has zero feed amount, a model calculation fails, or the result is nonfinite.

**Method:** Compares the feed and trial using stable-root log fugacity coefficients.

**Sources:** this crate, kind derived. Method: [docs/methods/fugacity.md#tangent_plane_distance](../methods/fugacity.md#tangent_plane_distance).

### stability_test
**In plain words:** Checks two trial splits for evidence that the feed can separate. Use it before accepting a single-phase state.

**More detail:** The Michelsen-style search uses [successive substitution](https://en.wikipedia.org/wiki/Fixed-point_iteration) to refine liquid-like and vapor-like Wilson trials. It compares their tangent-plane distances and returns the smaller value and composition. Each trial has a 500-step limit; two trials do not prove global stability.

**How it fits:** Use [`tangent_plane_distance`](#tangent_plane_distance) to test a specific trial or [`pt_flash_stable`](#pt_flash_stable) to continue into a split solve.

**Inputs:**

- `mix` (no unit): a checked Mixture, made with new.
- `z` (1 or mol): feed composition with n finite entries >= 0 and a finite sum > 0.
- `t` (K): finite temperature > 0.
- `p` (Pa): finite pressure > 0.
- `work` (temporary values): at least 6 * n entries.
- `out` (1): writable trial-composition output with at least n entries.

**Result:** The smaller dimensionless trial energy and its normalized composition in out; a negative value indicates instability. Zero can indicate a trivial trial, so this is a two-trial test, not a global proof.

**It fails when:** An input breaks a stated rule, a model calculation fails, a trial amount underflows, a result is nonfinite, or a trial exceeds 500 steps.

**Method:** Refines vapor-like and liquid-like Wilson trials by successive substitution.

## Saturation and first drops or bubbles

Import these functions from `fugacity`.

**Sources:** this crate, kind derived. Method: [docs/methods/fugacity.md#stability_test](../methods/fugacity.md#stability_test).

### saturation_pressure
**In plain words:** Finds the pressure where a pure substance has liquid and vapor together. Use it at a temperature below its critical temperature.

**More detail:** Pure-fluid [vapor–liquid equilibrium](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium) requires equal liquid and vapor fugacity. The method varies log pressure using guarded [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) until the two root coefficients agree. It requires temperature below the critical temperature and allows 100 updates to find distinct liquid and vapor roots.

**How it fits:** Use [`wilson_pressure`](#wilson_pressure) for a starting estimate or [`saturation_z`](#saturation_z) when both phase roots are needed.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.

**Result:** Saturation pressure in Pa.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.

**Method:** Balances liquid and vapor fugacity with guarded Newton steps in log pressure.

**Sources:** this crate, kind derived. Method: [docs/methods/fugacity.md#saturation_pressure](../methods/fugacity.md#saturation_pressure).

### saturation_z
**In plain words:** Finds the liquid and vapor volume factors where a pure substance boils. Use it when you need both saturated volumes.

**More detail:** This pure-fluid [saturation calculation](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium) first finds pressure by matching liquid and vapor fugacity. It then returns the smallest and largest roots at that pressure. It inherits the saturation pressure solver's subcritical range and convergence limits.

**How it fits:** Use [`saturation_pressure`](#saturation_pressure) for pressure alone or [`saturation_temperature`](#saturation_temperature) to invert a known pressure.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `t` (K): finite temperature > 0 and < tc.

**Result:** Two dimensionless Z values in liquid, vapor order.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.

**Method:** Solves saturation pressure, then selects the smallest and largest roots.

**Sources:** this crate, kind derived. Method: [docs/methods/fugacity.md#saturation_z](../methods/fugacity.md#saturation_z).

### saturation_temperature
**In plain words:** Finds the boiling temperature of a pure substance at a pressure. Use it below the critical pressure.

**More detail:** This inverts the pure-fluid [saturation relation](https://en.wikipedia.org/wiki/Vapor%E2%80%93liquid_equilibrium). Guarded [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) adjust temperature until the model saturation pressure matches the supplied pressure. Pressure must be below critical pressure; the temperature solver permits 100 updates and uses the [Clapeyron saturation slope](https://en.wikipedia.org/wiki/Clausius%E2%80%93Clapeyron_relation).

**How it fits:** Use [`saturation_pressure`](#saturation_pressure) for the forward calculation or [`wilson_dew_temperature`](#wilson_dew_temperature) for a quick estimate.

**Inputs:** `family` (no unit): any Family choice. `comp` (component): tc > 0 K, pc > 0 Pa, omega in [-1, 3]; all fields finite. `p` (Pa): finite pressure > 0 and < pc.

**Result:** Saturation temperature in K.

**It fails when:** An input is invalid, the temperature is at or above tc or the pressure is at or above pc as applicable, no finite phase state is available, or a saturation solver exceeds 100 steps.

**Method:** Solves the saturation pressure relation with guarded Newton steps in temperature.

**Sources:** this crate, kind derived. Method: [docs/methods/fugacity.md#saturation_temperature](../methods/fugacity.md#saturation_temperature).

### bubble_pressure
**In plain words:** Finds the pressure where the first vapor forms from a liquid mixture. Use it to locate the start of a phase change at a set temperature.

**More detail:** At a [bubble point](https://en.wikipedia.org/wiki/Bubble_point), the liquid composition is fixed and a first vapor composition is sought. Wilson estimates start pressure and component ratios, then updates enforce equal phase fugacities. This is an iterative EOS boundary calculation and can fail before reaching a valid two-root state.

**How it fits:** Use [`wilson_bubble_pressure`](#wilson_bubble_pressure) for a quick estimate or [`phase_envelope`](#phase_envelope) to follow successive boundary points.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `x` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `y` (1): writable new-phase composition with at least n entries.

**Result:** Pressure in Pa and the normalized new-phase composition in y.

**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc.

**Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

**Sources:** this crate, kind derived. Method: [docs/methods/fugacity.md#bubble_pressure](../methods/fugacity.md#bubble_pressure).

### dew_pressure
**In plain words:** Finds the pressure where the first liquid forms from a vapor mixture. Use it to locate the start of a phase change at a set temperature.

**More detail:** At a [dew point](https://en.wikipedia.org/wiki/Dew_point), the vapor composition is fixed and a first liquid composition is sought. The method starts with Wilson estimates and updates pressure and ratios to match phase fugacities. Convergence requires a suitable EOS coexistence state.

**How it fits:** Use [`wilson_dew_pressure`](#wilson_dew_pressure) for a quick estimate or [`phase_envelope_with_options`](#phase_envelope_with_options) to follow a dew branch.

**Inputs:** `mix` (no unit): a checked Mixture, made with new. `y` (1 or mol): composition with n finite entries >= 0 and a finite sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least SATURATION_WORK * n entries, which is 6 * n. `x` (1): writable new-phase composition with at least n entries.

**Result:** Pressure in Pa and the normalized new-phase composition in x.

**It fails when:** An input breaks a stated rule, a model result is unavailable or nonfinite, a multi-component solution has trivial K values, or 500 updates do not converge; one component requires t < tc.

**Method:** Starts from Wilson estimates and updates pressure and phase ratios to equalize fugacities.

## Batch functions

These functions are in `batch`. Each takes slices and fills a slice of results. Each lane gives the same bits as the single-value function.

**Sources:** this crate, kind derived. Method: [docs/methods/fugacity.md#dew_pressure](../methods/fugacity.md#dew_pressure).

### m_factor_batch
**In plain words:** Runs `m_factor` for many acentric factors in one call. Use it when you have a list of components.

**More detail:** This [batch operation](https://en.wikipedia.org/wiki/Array_programming) applies the same m-factor rule to each input lane. It processes chunks of at most 64 while retaining the scalar function's omega range and PR78 switch. A bad input lane stores its own error while other lanes are still evaluated.

**How it fits:** Use [`m_factor`](#m_factor) for one value or [`alpha_batch`](#alpha_batch) for full temperature multipliers.

**Inputs:** `family`, `omega` (slice, each finite in [-1, 3]), `out` (slice of results, same length as `omega`).

**Result:** Each lane of `out` holds the value or the error of `m_factor` for that element.

**It fails when:** `out` has a different length than `omega`; then nothing is written. A bad element gives its error in its own lane.

**Method:** Runs the single-value function on each lane, in chunks of at most 64.

**Sources:** Same method as `m_factor`.

### alpha_batch
**In plain words:** Runs `alpha` for many pairs of acentric factor and reduced temperature in one call.

**More detail:** This [batch operation](https://en.wikipedia.org/wiki/Array_programming) applies the alpha rule to corresponding omega and temperature-ratio entries. Each lane needs a positive temperature ratio and root factor, just as in the scalar call. Chunks contain at most 64 values, and a bad lane stores its own error without stopping other lanes.

**How it fits:** Use [`alpha`](#alpha) for one value or [`m_factor_batch`](#m_factor_batch) for only the factors.

**Inputs:** `family`, `omega` (slice), `tr` (slice, same length), `out` (slice of results, same length).

**Result:** Each lane of `out` holds the value or the error of `alpha` for that pair.

**It fails when:** A slice has a different length than `omega`; then nothing is written. A bad pair gives its error in its own lane.

**Method:** Runs the single-value function on each lane, in chunks of at most 64.

**Sources:** Same method as `alpha`.

### ln_phi_shift_batch
**In plain words:** Runs `ln_phi_shift` for many volume shifts and states in one call.

**More detail:** This [batch operation](https://en.wikipedia.org/wiki/Array_programming) evaluates the volume-shift correction for each supplied lane. It multiplies negative shift by pressure divided by gas constant times temperature. Each lane follows the scalar input rules; chunks contain at most 64 values and store a separate result or error for each lane.

**How it fits:** Use [`ln_phi_shift`](#ln_phi_shift) for a single correction or [`translated_volume`](#translated_volume) for the associated volume adjustment.

**Inputs:** `c`, `t`, `p` (slices of the same length) and `out` (slice of results, same length).

**Result:** Each lane of `out` holds the value or the error of `ln_phi_shift` for that triple.

**It fails when:** A slice has a different length than `c`; then nothing is written. A bad triple gives its error in its own lane.

**Method:** Runs the single-value function on each lane, in chunks of at most 64.

**Sources:** Same method as `ln_phi_shift`.

### force_scalar_kernel
**In plain words:** Makes the batch functions use the scalar kernel. It exists with the `simd` feature. Tests use it to compare the kernels.

**More detail:** This control selects the scalar path instead of a [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) kernel when such a kernel is available. It changes dispatch rather than the physical model. The setting applies across threads, so coordinate callers that change it.

**How it fits:** Use it when comparing execution paths of [`m_factor_batch`](#m_factor_batch) or [`alpha_batch`](#alpha_batch).

**Inputs:** `on` (true forces the scalar kernel, false lets the processor check choose).

**Result:** None. `batch_kernel` then names the kernel in use.

**It fails when:** It does not fail.

**Method:** Sets a flag that the kernel choice reads.

## Number operations through Float

These are methods of the Float trait.
Use `Float::method(value)` or a qualified call such as `<f32 as Float>::from_f64(value)`.

**Sources:** this crate, kind definition. Method: [docs/methods/kernel.md#force_scalar_kernel](../methods/kernel.md#force_scalar_kernel).

### from_f64
**In plain words:** Converts a number to the precision used by your calculation. Use it when a generic function needs a constant.

**More detail:** This [floating-point conversion](https://en.wikipedia.org/wiki/Floating-point_arithmetic) expresses an f64 input in the target Float type. Choosing f32 rounds to its smaller set of representable numbers; choosing f64 retains the value. Large finite f64 values can become infinity in f32.

**How it fits:** Use [`to_f64`](#to_f64) for the reverse direction and [`is_finite`](#is_finite) to detect an infinite result.

**Inputs:** `v` (units unchanged): any f64 value, including NaN and infinity.

**Result:** The nearest value in the target f32 or f64 type.

**It fails when:** It has no error return; values beyond the target range can become infinity.

**Method:** Rounds f64 once to the target type.

### to_f64
**In plain words:** Converts a stored number to f64. Use it to inspect or report a generic result.

**More detail:** This [floating-point conversion](https://en.wikipedia.org/wiki/Floating-point_arithmetic) expresses the value as f64. Every finite f32 value fits exactly in f64, so widening introduces no rounding error. An f64 value is unchanged.

**How it fits:** Use [`from_f64`](#from_f64) when entering generic code; widening does not recover digits already lost there.

**Inputs:** `self` (units unchanged): any f32 or f64 value.

**Result:** The value as f64, exact for finite input.

**It fails when:** It has no error return; special values remain special values.

**Method:** Widens f32 exactly or keeps f64 unchanged.

### abs
**In plain words:** Gives the size of a number without its sign. Use it to compare errors.

**More detail:** The [absolute-value operation](https://en.wikipedia.org/wiki/Absolute_value) returns magnitude by clearing the sign. It introduces no rounding for a finite floating-point input. NaN remains NaN and either infinity becomes positive infinity.

**How it fits:** Apply [`is_finite`](#is_finite) when magnitude must be a usable finite value.

**Inputs:** `self` (units unchanged): any number.

**Result:** The absolute value.

**It fails when:** It has no error return; NaN stays NaN.

**Method:** Clears the sign through the number type.

### sqrt
**In plain words:** Finds the nonnegative number whose square is your input. Use it in model calculations.

**More detail:** The [square root](https://en.wikipedia.org/wiki/Square_root) is the nonnegative number whose square equals the input. The implementation delegates to libm in the selected precision. Negative inputs produce NaN rather than a library Error.

**How it fits:** Use [`cbrt`](#cbrt) for a cube root, which also accepts negative real inputs.

**Inputs:** `self` (input units): use a value >= 0 for a real result.

**Result:** The square root; its units are the square root of the input units.

**It fails when:** It has no error return; negative input gives NaN.

**Method:** Calls libm square root.

### cbrt
**In plain words:** Finds the number whose cube is your input. Use it when solving cubic expressions.

**More detail:** The [cube root](https://en.wikipedia.org/wiki/Cube_root) is the real number whose cube equals the input. It keeps the sign of a negative input. The implementation delegates to libm in the selected precision.

**How it fits:** Use [`sqrt`](#sqrt) for square roots or [`abs`](#abs) when only magnitude is needed.

**Inputs:** `self` (input units): any number, including negative values.

**Result:** The cube root; its units are the cube root of the input units.

**It fails when:** It has no error return; NaN stays NaN.

**Method:** Calls libm cube root.

### exp
**In plain words:** Converts a natural logarithm back to its value. Use it to recover K or phi from a log value.

**More detail:** The [exponential function](https://en.wikipedia.org/wiki/Exponential_function) raises e to the input power. This maps a logarithmic quantity back to an ordinary positive scale using libm. Extreme inputs can overflow to infinity or underflow to zero.

**How it fits:** Use [`ln`](#ln) for the inverse on positive values and [`is_finite`](#is_finite) to detect overflow.

**Inputs:** `self` (1): any exponent.

**Result:** The dimensionless exponential.

**It fails when:** It has no error return; overflow gives infinity, underflow can give zero, and NaN stays NaN.

**Method:** Calls libm exponential.

### ln
**In plain words:** Finds the natural logarithm of a positive value. Use it to work with large ratios.

**More detail:** The [natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm) gives the power of e corresponding to a positive input. The operation uses libm in the selected precision. Zero gives negative infinity, and a negative input gives NaN.

**How it fits:** Use [`ln_1p`](#ln_1p) for the logarithm of one plus a small value, or [`exp`](#exp) for the inverse.

**Inputs:** `self` (1): use a value > 0 for a finite result.

**Result:** The dimensionless natural logarithm.

**It fails when:** It has no error return; zero gives negative infinity, negative input gives NaN, and infinity stays infinity.

**Method:** Calls libm natural logarithm.

### ln_1p
**In plain words:** Finds the logarithm of one plus a small change. Use it to keep small changes accurate.

**More detail:** The [log-one-plus operation](https://en.wikipedia.org/wiki/Natural_logarithm) evaluates the natural logarithm of one plus the input. Its libm implementation avoids losing a small input by first rounding the sum to one. Inputs below minus one give NaN, and minus one gives negative infinity.

**How it fits:** Use [`ln`](#ln) for a directly supplied positive argument; [`log_term`](#log_term) uses this stable idea in residual properties.

**Inputs:** `self` (1): use a value > -1 for a finite result.

**Result:** The dimensionless natural logarithm of one plus the input.

**It fails when:** It has no error return; -1 gives negative infinity, smaller input gives NaN, and positive infinity stays infinity.

**Method:** Calls libm log-one-plus.

### cos
**In plain words:** Finds the cosine of an angle. Use it in the three-root cubic calculation.

**More detail:** The [cosine function](https://en.wikipedia.org/wiki/Trigonometric_functions) maps an angle in radians to a value between minus one and one. It uses libm in the selected precision. Infinite angles give NaN.

**How it fits:** Use [`acos`](#acos) for a principal inverse angle in the range zero to pi.

**Inputs:** `self` (rad): any finite angle for a defined result.

**Result:** A dimensionless value in [-1, 1] for finite input.

**It fails when:** It has no error return; infinite or NaN input gives NaN.

**Method:** Calls libm cosine.

### acos
**In plain words:** Finds the angle with a given cosine. Use it in the three-root cubic calculation.

**More detail:** The [inverse cosine](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions) returns the principal angle whose cosine is the input. It uses libm and returns radians from zero to pi. Inputs outside [-1, 1] produce NaN.

**How it fits:** Use [`cos`](#cos) for the forward operation and [`is_finite`](#is_finite) when checking a computed angle.

**Inputs:** `self` (1): use a finite value in [-1, 1].

**Result:** An angle in rad in [0, pi].

**It fails when:** It has no error return; input outside [-1, 1] or NaN gives NaN.

**Method:** Calls libm inverse cosine.

### mul_add
**In plain words:** Multiplies two numbers and adds a third with one final rounding. Use it to keep a small balance accurate.

**More detail:** The [fused multiply-add](https://en.wikipedia.org/wiki/Multiply%E2%80%93accumulate_operation) multiplies self by the first argument and adds the second with one final rounding. A separate multiplication followed by addition can round twice and lose a small remainder. The implementation uses libm; extreme inputs can still give nonfinite results.

**How it fits:** Use [`is_finite`](#is_finite) to check the result; [`rachford_rice`](#rachford_rice) uses this operation in its denominators.

**Inputs:** `self`, `a`: numbers with any units whose product has the units of b. `b`: number with the same units as the product; all numeric values are accepted.

**Result:** The rounded product plus b, in the units of b.

**It fails when:** It has no error return; undefined operations give NaN and overflow can give infinity.

**Method:** Calls libm fused multiply-add.

### is_finite
**In plain words:** Tells you whether a number can be used as a finite value. Use it to detect infinity or an undefined result.

**More detail:** This [floating-point classification](https://en.wikipedia.org/wiki/IEEE_754) checks whether a value is neither an infinity nor NaN. It returns a Boolean without approximating the input. True includes zero and negative values, so positivity must be checked separately.

**How it fits:** Use it after [`from_f64`](#from_f64) or [`exp`](#exp) when overflow is possible.

**Inputs:** `self` (any units): any number.

**Result:** True for finite values and false for infinity or NaN.

**It fails when:** It has no error return.

**Method:** Uses the number type's finite-value test.

## Caloric flashes (Rust)

### ph_flash
**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar enthalpy.

**More detail:** This [enthalpy-based flash](https://en.wikipedia.org/wiki/Flash_evaporation) integrates the supplied ideal-gas heat capacities and adds the EOS enthalpy departure. [Bisection](https://en.wikipedia.org/wiki/Bisection_method) varies temperature around PT flashes until the energy target is met. Pure coexistence uses a [lever rule](https://en.wikipedia.org/wiki/Lever_rule); mixture results inherit the inner PT flash limitations and require valid heat-capacity data across the interval.

**How it fits:** Use [`residual_enthalpy`](#residual_enthalpy) for a correction at known temperature, or [`ps_flash`](#ps_flash) for an entropy target.

**Inputs:** Caller heat-capacity polynomials and references, pressure in Pa, enthalpy in J/mol, positive temperature bounds in K, feed amounts and caller scratch/output slices.

**Result:** Temperature in K, vapor fraction and compressibility factors; writes normalized phase compositions.

**It fails when:** Inputs are invalid, the caloric target has no endpoint bracket, the EOS fails, or iteration cannot meet the caloric residual tolerance.

**Method:** Integrates caller ideal-gas heat capacities, adds residual enthalpy, and bisects temperature around PT flash. Pure coexistence uses a saturation lever rule.

**Availability:** Rust, Go, Ada, C, C#, Java, Python, Perl, MATLAB, R, Fortran, COBOL and Excel (XLL) (C: `rm_cubiceos_ph_flash`).

**Sources:** this crate, kind derived. Method: [docs/methods/flash_energy.md#ph_flash](../methods/flash_energy.md#ph_flash).

### ps_flash
**In plain words:** Finds temperature and the liquid and vapor amounts from pressure and molar entropy.

**More detail:** This [entropy-based flash](https://en.wikipedia.org/wiki/Flash_evaporation) integrates heat capacity divided by temperature and adds ideal mixing and residual entropy terms. [Bisection](https://en.wikipedia.org/wiki/Bisection_method) adjusts temperature around PT flashes to match the entropy target. Pure coexistence uses a [lever rule](https://en.wikipedia.org/wiki/Lever_rule); the caller's heat-capacity data must apply throughout the temperature interval.

**How it fits:** Use [`residual_entropy`](#residual_entropy) at a known state or [`ph_flash`](#ph_flash) when the target is enthalpy.

**Inputs:** Caller heat-capacity polynomials and references, pressure in Pa, entropy in J/(mol K), positive temperature bounds in K, feed amounts and caller scratch/output slices.

**Result:** Temperature in K, vapor fraction and compressibility factors; writes normalized phase compositions.

**It fails when:** Inputs are invalid, the caloric target has no endpoint bracket, the EOS fails, or iteration cannot meet the caloric residual tolerance.

**Method:** Integrates Cp/T with ideal mixing entropy, adds residual entropy, and bisects temperature around PT flash. Pure coexistence uses a saturation lever rule.

**Availability:** Rust, Go, Ada, C, C#, Java, Python, Perl, MATLAB, R, Fortran, COBOL and Excel (XLL) (C: `rm_cubiceos_ps_flash`).

## Pressure–enthalpy and pressure–entropy flashes (Rust)

Call `flash_energy::ph_flash` with pressure in Pa and molar enthalpy in J/mol, or
`flash_energy::ps_flash` with molar entropy in J/(mol K). Both return temperature in
K and the phase split, and write liquid/vapor compositions into caller slices.

```rust
use ricemath_cubic_eos::{Component, Family, Mixture};
use ricemath_cubic_eos::flash_energy::{ph_flash, ps_flash, EnergyFlashInput, IdealGasCp};
let comps = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
let cp = [IdealGasCp { coefficients: &[30.0], t_ref: 300.0, p_ref: 1e5,
    h_ref: 0.0, s_ref: 0.0 }];
let input = EnergyFlashInput { p: 1e5, target: 0.0, t_min: 250.0, t_max: 400.0 };
let h = ph_flash(&mix, &[1.0], &cp, input,
    &mut [0.0; 6], &mut [0.0], &mut [0.0]).unwrap();
let s = ps_flash(&mix, &[1.0], &cp, input,
    &mut [0.0; 6], &mut [0.0], &mut [0.0]).unwrap();
assert!(h.t > 300.0 && s.t > 300.0);
```

Supply one `IdealGasCp` per component. Its nonempty finite polynomial coefficients
are in ascending powers of T; coefficient k has units J/(mol K^(k+1)). References
use K, Pa, J/mol and J/(mol K). The caller ensures the polynomial is valid over the
entire interval. `0 < t_min < t_max` and pressure must be finite and positive;
the target and caloric references must be finite. Feed amounts must be finite,
nonnegative and have positive sum. Scratch space needs `FLASH_WORK * n` entries;
composition outputs need n each.

Invalid arguments return `InvalidInput`. Targets without an endpoint sign bracket
return `NoValue` (pure coexistence has a separate saturation/lever-rule path).
Overflow and inner EOS errors pass through; unresolved caloric residuals return
`NoConvergence`. Mixtures inherit PT flash limitations. Multiple roots are not
searched globally. The embedded Flash iteration count is zero for pure saturation.
See [the expansion note](../expansion/x58-ph-flash-ps-flash.md) for signatures and limits.

**Sources:** this crate, kind derived. Method: [docs/methods/flash_energy.md#ps_flash](../methods/flash_energy.md#ps_flash).

### pt_flash_stable

**In plain words:** Finds liquid and vapor compositions at a set temperature and pressure after checking the feed for instability.

**More detail:** The Michelsen-style stability screen tests two trial compositions before solving a split. An unstable feed proceeds through [successive substitution](https://en.wikipedia.org/wiki/Fixed-point_iteration), guarded acceleration and [Newton updates](https://en.wikipedia.org/wiki/Newton%27s_method) near convergence. Two trials do not prove global stability, and the split retains a 500-iteration cap. A nonnegative screen reports Single with a NaN vapor fraction.

**How it fits:** Use [`pt_flash`](#pt_flash) for the original solver or [`stability_test`](#stability_test) for screening alone.

**Availability:** Rust only.

**Inputs:** A mixture, nonnegative feed amounts, temperature in K, pressure in Pa, caller scratch with `n*n + 12*n` entries, and two output slices with `n` entries each. Temperature and pressure must be finite and positive.

**Result:** Normalized liquid and vapor compositions, dimensionless roots and vapor fraction. A nonnegative stability screen returns `Single` with NaN vapor fraction and the normalized feed in both outputs. The screen uses two trial compositions and cannot prove global stability.

**It fails when:** An input or buffer length is invalid, the component alpha factor is invalid, arithmetic is nonfinite, a root is missing, stability iteration fails, or the split cannot converge within 500 iterations.

**Method:** Stability screening, followed by successive substitution with safeguarded dominant-eigenvalue acceleration and Newton steps near convergence. The original `pt_flash` remains available.

```rust
use ricemath_cubic_eos::{Component, Family, Mixture};
use ricemath_cubic_eos::flash_stable::pt_flash_stable;
let comps = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
let result = pt_flash_stable(&mix, &[1.0], 300.0, 1e5,
    &mut [0.0; 13], &mut [0.0], &mut [0.0]).unwrap();
assert!(result.v.is_nan());
```

**Sources:** this crate, kind derived. Method: [docs/methods/flash_stable.md#pt_flash_stable](../methods/flash_stable.md#pt_flash_stable).

### phase_envelope

**In plain words:** Follows a chosen number of points where a fixed liquid mixture begins to form vapor.

**More detail:** The [numerical continuation method](https://en.wikipedia.org/wiki/Numerical_continuation) follows equal-fugacity states from an initial bubble point. Each new point uses a Newton correction after a step in the fastest-changing log coordinate. The default positive step is 1/32; reported maxima belong only to the returned samples and do not certify a critical point.

**How it fits:** Use [`phase_envelope_with_options`](#phase_envelope_with_options) to choose the branch and step, or [`full_phase_envelope`](#full_phase_envelope) to join branches at a solved critical point.

**Availability:** Rust, Go, Ada, C, C#, Java, Python, Perl, MATLAB, R, Fortran, COBOL and Excel (XLL) (C: `rm_cubiceos_phase_envelope`).

**Inputs:** A mixture, feed amounts, seed temperature in K, scratch with `(n+2)^2+8*(n+2)+7*n` entries, a point buffer, and a flat composition buffer. Feed amounts must be finite, nonnegative, with positive finite sum. Temperature must be finite and positive.

**Result:** Bubble points with temperature in K, pressure in Pa, dimensionless phase roots, and normalized vapor compositions. The summary marks the highest temperature and pressure among returned samples only. It does not locate a critical point or the global extrema of an envelope.

**It fails when:** Inputs or scratch are invalid, output space runs out, the seed cannot converge, or regular continuation fails. The error gives the number of complete points written.

**Method:** Newton correction of equal fugacities, with a step in the fastest changing log coordinate. The plain call fills the point buffer with a positive step of 1/32. See `phase_envelope_with_options` for branch and step choices.

```rust
use ricemath_cubic_eos::{Component, Family, Mixture};
use ricemath_cubic_eos::envelope::{phase_envelope, EnvelopePoint};
let c = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
let mut points = [EnvelopePoint::default(); 4];
let summary = phase_envelope(&mix, &[1.0], 140.0, &mut [0.0; 40],
    &mut points, &mut [0.0; 4]).unwrap();
assert_eq!(summary.written, 4);
```

**Sources:** this crate, kind derived. Method: [docs/methods/envelope.md#phase_envelope](../methods/envelope.md#phase_envelope).

### phase_envelope_with_options

**In plain words:** Follows part of a bubble or dew curve, with a chosen direction, step size and number of points.

**More detail:** This [continuation method](https://en.wikipedia.org/wiki/Numerical_continuation) uses the same equations as the default tracer while selecting either a fixed-liquid bubble branch or a fixed-vapor dew branch. The signed step initially raises or lowers temperature. Its nonzero magnitude must be at most one, and a singular or nonconvergent boundary can end the trace after a valid prefix.

**How it fits:** Use [`phase_envelope`](#phase_envelope) for default bubble tracing or [`full_phase_envelope`](#full_phase_envelope) to seek joined branches and refined maxima.

**Availability:** Rust, Go, Ada, C, C#, Java, Python, Perl, MATLAB, R, Fortran, COBOL and Excel (XLL) (C: `rm_cubiceos_phase_envelope_with_options`).

**Inputs:** The same buffers and seed as `phase_envelope`, plus `EnvelopeOptions` with a branch, positive point count, and finite nonzero signed step with absolute value at most one. Each point requires n entries in the composition buffer.

**Result:** A regular segment of the chosen branch, incipient compositions and indices of sampled maxima. Positive step initially raises temperature; negative step initially lowers it. No critical point or global extrema are certified.

**It fails when:** An argument is invalid, either output buffer is exhausted, or the Newton solver reaches a singular or nonconvergent boundary. The error preserves the count and prefix of complete samples.

**Method:** Uses the same continuation equations as `phase_envelope`; selecting `EnvelopeBranch::Dew` fixes the vapor feed instead of the liquid feed. The derivation is in `src/envelope.rs`.

**Sources:** this crate, kind derived. Method: [docs/methods/envelope.md#phase_envelope_with_options](../methods/envelope.md#phase_envelope_with_options).

### critical_work_size

**In plain words:** Tells you how many scratch entries the mixture critical-point solver needs.

**More detail:** This size calculation uses [saturating arithmetic](https://en.wikipedia.org/wiki/Saturation_arithmetic) to count temporary floating-point entries. It evaluates twice the square of the component count plus ten times that count. Overflow returns the largest usize value, which is a size-limit signal rather than practical storage.

**How it fits:** Use the result to prepare work for [`critical_point`](#critical_point) or [`critical_point_from`](#critical_point_from).

**Availability:** Rust only.

**Inputs:** The number of components `n`.

**Result:** A number of entries, independent of the floating-point type.

**It fails when:** It has no error return; an overflowing size saturates at `usize::MAX`.

**Method:** Computes `2*n*n + 10*n` with saturating integer arithmetic.

**Sources:** this crate, kind definition. Method: [docs/methods/envelope.md#critical_work_size](../methods/envelope.md#critical_work_size).

### critical_point

**In plain words:** Finds the temperature, pressure and molar volume where the two phases of a mixture become identical.

**More detail:** The [critical-point calculation](https://en.wikipedia.org/wiki/Critical_point_(thermodynamics)) seeks the state where the two phases become identical. It starts from the feed-weighted component critical temperature and a volume of 3.9 times mixture co-volume. It then runs the same local solver as the caller-seeded variant, so a default guess does not guarantee convergence.

**How it fits:** Use [`critical_work_size`](#critical_work_size) for storage, or [`critical_point_from`](#critical_point_from) when you have a better estimate.

**Availability:** Rust, Go, Ada, C, C#, Java, Python, Perl, MATLAB, R, Fortran, COBOL and Excel (XLL) (C: `rm_cubiceos_critical_point`).

**Inputs:** A mixture, `n` finite positive feed amounts with a finite sum, and scratch with `critical_work_size(n)` entries. Feed amounts are normalized internally.

**Result:** A `CriticalPoint` with temperature in K, pressure in Pa and molar volume in m³/mol.

**It fails when:** Feed amounts or scratch are invalid, arithmetic has no finite value, or the critical-point iteration does not converge.

**Method:** Starts at the feed-weighted component critical temperature and a volume of 3.9 times the mixture covolume, then calls `critical_point_from`.

**Sources:** this crate, kind derived. Method: [docs/methods/envelope.md#critical_point](../methods/envelope.md#critical_point).

### critical_point_from

**In plain words:** Finds the critical point of a mixture from your temperature and volume estimate.

**More detail:** The critical conditions require a zero smallest [eigenvalue](https://en.wikipedia.org/wiki/Eigenvalues_and_eigenvectors) of the chemical-potential derivative matrix and a zero cubic derivative along its null direction. Damped [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) adjust log temperature and log volume from your estimate. Numerical differences limit relative accuracy to about the square root of machine epsilon; the local solve need not find every critical solution.

**How it fits:** Use [`critical_work_size`](#critical_work_size) for storage or [`critical_point`](#critical_point) to choose a default estimate.

**Availability:** Rust, Go, Ada, C, C#, Java, Python, Perl, MATLAB, R, Fortran, COBOL and Excel (XLL) (C: `rm_cubiceos_critical_point_from`).

**Inputs:** A mixture, positive feed amounts, a finite positive `(temperature, molar volume)` estimate in K and m³/mol, and scratch with `critical_work_size(n)` entries.

**Result:** Critical temperature in K, pressure in Pa and molar volume in m³/mol. Numerical differences limit relative accuracy to about the square root of machine epsilon.

**It fails when:** Feed amounts, the estimate or scratch are invalid, arithmetic has no finite value, or the damped Newton iteration does not converge.

**Method:** Solves for a zero smallest eigenvalue of the scaled chemical-potential derivative matrix and a zero cubic derivative along its null direction, using Newton steps in log temperature and log volume.

**Sources:** this crate, kind derived. Method: [docs/methods/envelope.md#critical_point_from](../methods/envelope.md#critical_point_from).

### full_envelope_work_size

**In plain words:** Tells you how many scratch entries the joined bubble and dew curve needs.

**More detail:** This storage calculation chooses the larger workspace needed for critical solving and [numerical continuation](https://en.wikipedia.org/wiki/Numerical_continuation). Both stages reuse the same caller-owned scratch slice. Size overflow returns the largest usize value rather than a usable allocation size.

**How it fits:** Call it before [`full_phase_envelope`](#full_phase_envelope); use [`critical_work_size`](#critical_work_size) for a critical solve alone.

**Availability:** Rust only.

**Inputs:** The number of components `n`.

**Result:** Enough entries for both critical-point solving and branch continuation.

**It fails when:** It has no error return; a size overflow gives `usize::MAX`.

**Method:** Takes the larger of `critical_work_size(n)` and `(n+2)^2 + 8*(n+2) + 7*n`.

**Sources:** this crate, kind definition. Method: [docs/methods/envelope.md#full_envelope_work_size](../methods/envelope.md#full_envelope_work_size).

### full_phase_envelope

**In plain words:** Joins the bubble and dew curves at the critical point and refines their highest temperature and pressure.

**More detail:** This [continuation calculation](https://en.wikipedia.org/wiki/Numerical_continuation) traces bubble and dew branches toward a separately solved critical point. It joins the samples at that point and uses [golden-section search](https://en.wikipedia.org/wiki/Golden-section_search) to refine interior maxima between neighboring samples. Near the singular critical state, continuation can stop within one step, or eight steps after corrector failure. The seed must allow both branches to converge below the critical point.

**How it fits:** Use [`full_envelope_work_size`](#full_envelope_work_size) for storage or [`phase_envelope_with_options`](#phase_envelope_with_options) for a single regular segment.

**Availability:** Rust, Go, C, C#, Java, Python, Perl, MATLAB, R, Fortran, COBOL and Excel (XLL) (C: `rm_cubiceos_full_phase_envelope`). Ada does not have it: the Ada envelope package has no stop at a critical target and no golden-section refinement yet.

**Inputs:** A mixture, positive feed amounts, a finite positive seed temperature in K below the critical point where both branches converge, and `FullEnvelopeOptions` with a finite positive step at most one and a positive point limit per branch. Scratch needs `full_envelope_work_size(n)` entries; output space needs `2*points+1` points and `n` composition entries per point.

**Result:** Bubble samples, one critical point with identical phase roots and feed composition, then dew samples in reverse order toward the seed. The summary gives the written count, critical index and point, and refined temperature and pressure maxima in K and Pa.

**It fails when:** Inputs or buffers are invalid, the critical-point solve fails, either branch cannot reach the critical neighbourhood within its point limit, or extremum refinement fails. Errors include a count of complete samples written.

**Method:** Solves the critical conditions, continues each equal-fugacity branch toward that point, joins them, and refines interior sampled maxima between neighbouring points with golden-section search. Near the critical singularity, continuation stops within one step of the critical point, or within eight steps if the corrector fails.

## Excess-Gibbs mixing rules and asymmetric interaction matrices

Import from `mixing_ge`. Call `value` on a KijModel; `new` makes a KijModel or a MixtureGe.

**Sources:** this crate, kind derived. Method: [docs/methods/envelope.md#full_phase_envelope](../methods/envelope.md#full_phase_envelope).

### value

**Availability:** Rust only.

**In plain words:** Gives the interaction parameter k_ij of one pair at one temperature. The matrix may be asymmetric.

**More detail:** This temperature-dependent [interaction model](https://en.wikipedia.org/wiki/Combining_rules) adds a constant, a term proportional to temperature and a term proportional to inverse temperature. Pair order can change the result because the matrix can be asymmetric. Missing indices give zero; the accessor itself does not return an Error for an invalid temperature.

**How it fits:** Use it when inspecting data for [`vdw_asym_params`](#vdw_asym_params) or [`wong_sandler_params`](#wong_sandler_params).

**Inputs:** `i`, `j` (index): component numbers. `t` (K): temperature > 0.

**Result:** k_ij = A_ij + B_ij t + C_ij / t, dimensionless. An index outside the matrix gives 0.

**It fails when:** It has no error return; a nonpositive t gives a nonfinite value that the rules reject.

**Method:** Evaluates the stated form with the caller's A, B and C.

### vdw_asym_params

**Availability:** Rust only.

**In plain words:** Finds the mixture a and b with the van der Waals one-fluid rule and an asymmetric, temperature-dependent k_ij. Call it first, then ln_phi_ge.

**More detail:** The [van der Waals mixing rule](https://en.wikipedia.org/wiki/Combining_rules) sums composition-weighted geometric-mean pair attractions. It permits temperature-dependent interactions with different values for the two pair orders. Co-volume remains a mole-fraction average, and work storage retains the partial terms needed for coefficients.

**How it fits:** Pass the resulting parameters and the same work slice to [`ln_phi_ge`](#ln_phi_ge); use [`mixture_params`](#mixture_params) for the symmetric constant-interaction path.

**Inputs:** `mix` (no unit): a MixtureGe. `x` (1 or mol): n finite entries >= 0 with a sum > 0. `t` (K): finite temperature > 0. `work` (temporary values): at least 4 * n entries (GE_WORK * n).

**Result:** GeParams with a in Pa m⁶/mol² and b in m³/mol; work holds the partial terms for ln_phi_ge.

**It fails when:** An input breaks a stated rule, k_ij(t) is not finite or is >= 1, or the result is not finite.

**Method:** a = sum x_i x_j (1 - k_ij) sqrt(a_i a_j); b = sum x_i b_i.

**Sources:** this crate, kind definition. Method: [docs/methods/mixing_ge.md#vdw_asym_params](../methods/mixing_ge.md#vdw_asym_params).

### huron_vidal_params

**Availability:** Rust only.

**In plain words:** Finds a and b with the Huron-Vidal rule from the molar excess Gibbs energy and ln gamma that you give. The interaction matrix is not used.

**More detail:** The Huron–Vidal [mixing rule](https://en.wikipedia.org/wiki/Excess_molar_quantity) adjusts attraction to match caller-supplied excess Gibbs energy in the model's limiting state. Co-volume remains a composition-weighted sum. Supplied activity coefficients provide the component partial terms; the library does not fit or evaluate an activity model.

**How it fits:** Use [`ln_phi_ge`](#ln_phi_ge) with the filled work slice, or [`wong_sandler_params`](#wong_sandler_params) when co-volume must also follow the excess-energy rule.

**Inputs:** `mix`, `x`, `t`, `work` as for vdw_asym_params. `ge` (J/mol): finite molar excess Gibbs energy. `ln_gamma` (1): n finite values at the same t and x.

**Result:** GeParams (a in Pa m⁶/mol², b in m³/mol); work holds the partial terms.

**It fails when:** An input breaks a stated rule, or a is not finite and > 0 (no value).

**Method:** b = sum x_i b_i and a / b = sum x_i a_i / b_i - gE / L; the derivation is in the module doc.

**Sources:** this crate, kind derived. Method: [docs/methods/mixing_ge.md#huron_vidal_params](../methods/mixing_ge.md#huron_vidal_params).

### wong_sandler_params

**Availability:** Rust only.

**In plain words:** Finds a and b with the Wong-Sandler rule from the molar excess Gibbs energy and ln gamma that you give, with the interaction matrix k_ij(T).

**More detail:** The [Wong–Sandler mixing rule](https://en.wikipedia.org/wiki/Wong%E2%80%93Sandler_mixing_rule) combines caller-supplied excess Gibbs energy with a pair-weighted low-density constraint. It solves for co-volume as Q divided by one minus D, then obtains attraction from D times co-volume, gas constant and temperature. A zero denominator or invalid resulting parameters prevents a usable result.

**How it fits:** Pass its result and retained partial terms to [`ln_phi_ge`](#ln_phi_ge), or choose [`huron_vidal_params`](#huron_vidal_params) for a linear co-volume rule.

**Inputs:** As for huron_vidal_params.

**Result:** GeParams (a in Pa m⁶/mol², b in m³/mol); work holds the partial terms.

**It fails when:** An input breaks a stated rule, k_ij(t) is not finite or is >= 1, D is not finite or equals 1, or a or b is not finite and > 0.

**Method:** b = Q / (1 - D) and a = D b R T; the derivation is in the module doc.

**Sources:** this crate, kind algorithm. Method: [docs/methods/mixing_ge.md#wong_sandler_params](../methods/mixing_ge.md#wong_sandler_params).

### ln_phi_ge

**Availability:** Rust only.

**In plain words:** Finds the natural log of the fugacity coefficient of each component for any rule of this module.

**More detail:** The [Helmholtz-energy derivative method](https://en.wikipedia.org/wiki/Helmholtz_free_energy) converts mixture attraction, co-volume and their component partial terms into log fugacity coefficients. The selected mixing rule must have filled the work slice for exactly this state. The routine requires a valid Z greater than B; it does not choose the phase root for you.

**How it fits:** First call [`vdw_asym_params`](#vdw_asym_params), [`huron_vidal_params`](#huron_vidal_params) or [`wong_sandler_params`](#wong_sandler_params), then select Z with [`z_phase`](#z_phase).

**Inputs:** `mix`, `params` (the result of the rule), `t` (K), `p` (Pa), `z` (1): a root of the cubic with z > B, `work` (the slice that the rule filled), `out` (1): n entries.

**Result:** ln phi for each component in out.

**It fails when:** An input breaks a stated rule, z is not above B, a or b is not > 0, or a result is not finite.

**Method:** Uses the partial terms of a and b from the rule in the cubic fugacity expression.

## Caller-supplied alpha functions

These functions are in `alpha`. Use `Family::Srk` with `AlphaForm::Rk1949` for the
Redlich-Kwong 1949 model. Twu and Mathias-Copeman parameters are caller inputs;
there is no parameter table. Each example shows a plain call. To choose another
alpha form, replace `AlphaForm::Rk1949` with its parameterized variant.

**Sources:** this crate, kind derived. Method: [docs/methods/mixing_ge.md#ln_phi_ge](../methods/mixing_ge.md#ln_phi_ge).

### alpha_derivs

**In plain words:** Calculates how the attraction multiplier changes with temperature for a chosen alpha form.

**More detail:** This [analytic differentiation](https://en.wikipedia.org/wiki/Derivative) evaluates the caller-selected Redlich–Kwong, Twu or Mathias–Copeman alpha rule and its first two temperature derivatives. The rates divide by critical temperature once and twice to convert from temperature ratio to temperature. Mathias–Copeman requires a positive root factor and can have a second-derivative jump at the critical temperature.

**How it fits:** Use [`pure_a_derivs`](#pure_a_derivs) to scale these multipliers to attraction, or [`alpha`](#alpha) for the family's built-in rule.

**Availability:** Rust only.

**Inputs:** `form`: `AlphaForm::Rk1949`, `Twu { l, m, n }`, or `MathiasCopeman { c1, c2, c3 }`, with finite dimensionless parameters; finite positive `tc` and `t` in K.

**Result:** `AlphaDerivs` with dimensionless `value`, `d1` in 1/K and `d2` in 1/K².

**It fails when:** Temperature or a parameter is invalid, the Mathias-Copeman root factor is nonpositive, or arithmetic is nonfinite.

**Method:** Evaluates the chosen alpha definition and its analytic first and second temperature derivatives.

```rust
use ricemath_cubic_eos::alpha::{AlphaForm, alpha_derivs};
let d = alpha_derivs(AlphaForm::Rk1949, 190.0_f64, 190.0).unwrap();
assert_eq!(d.value, 1.0);
assert!((d.d1 + 0.5 / 190.0).abs() < 1e-15);
```

**Sources:** Redlich, O. (1949), none; Mathias, P. M. (1983), none. Method: [docs/methods/alpha.md#alpha_derivs](../methods/alpha.md#alpha_derivs).

### pure_a_derivs

**In plain words:** Calculates attraction and its temperature changes for one substance using a chosen alpha form.

**More detail:** The [cubic attraction construction](https://en.wikipedia.org/wiki/Cubic_equations_of_state) multiplies alpha and both derivatives by the same critical attraction scale. The family supplies the scale and shape constants while the caller-selected form supplies temperature dependence. Redlich–Kwong 1949 should be paired with the SRK family constants; finite parameters do not establish a fitted model's accuracy.

**How it fits:** Use [`alpha_derivs`](#alpha_derivs) for multipliers alone or [`pressure_alpha`](#pressure_alpha) to calculate pressure from the scaled attraction.

**Availability:** Rust only.

**Inputs:** `family`, `form`, a component with finite positive `tc` in K and `pc` in Pa and finite `omega` in [-1, 3], and finite positive `t` in K.

**Result:** `AlphaDerivs` with attraction in Pa m⁶/mol², its first derivative in Pa m⁶/(mol² K), and its second derivative in Pa m⁶/(mol² K²).

**It fails when:** Component data, temperature or form parameters are invalid, the root factor is nonpositive, or arithmetic is nonfinite.

**Method:** Scales `alpha_derivs` by the critical attraction constant of the selected family.

```rust
use ricemath_cubic_eos::alpha::{AlphaForm, pure_a_derivs};
use ricemath_cubic_eos::{Component, Family, pure_a};
let c = Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 };
let d = pure_a_derivs(Family::Srk, AlphaForm::Rk1949, &c,
    c.tc).unwrap();
let a = pure_a(Family::Srk, &c, c.tc).unwrap();
assert!((d.value - a).abs() <= 1e-12 * a);
```

**Sources:** this crate, kind derived. Method: [docs/methods/alpha.md#pure_a_derivs](../methods/alpha.md#pure_a_derivs).

### pressure_alpha

**In plain words:** Calculates the pressure of one substance using a chosen alpha form.

**More detail:** The [cubic pressure equation](https://en.wikipedia.org/wiki/Cubic_equations_of_state) uses the selected alpha form for attraction and the family for shape and co-volume. It subtracts attraction from the particle-space pressure term. Volume must exceed co-volume, and a finite negative model pressure is allowed.

**How it fits:** Use [`pure_a_derivs`](#pure_a_derivs) to inspect attraction or [`z_alpha`](#z_alpha) when pressure is known instead of volume.

**Availability:** Rust only.

**Inputs:** `family`, `form`, valid component data, finite positive `t` in K, and finite positive molar volume `v` in m³/mol greater than the co-volume b.

**Result:** Pressure in Pa; a finite negative model pressure can be returned.

**It fails when:** Component data, temperature, form parameters or volume are invalid, or arithmetic is nonfinite.

**Method:** Uses the attraction from `pure_a_derivs` in the cubic pressure equation.

```rust
use ricemath_cubic_eos::alpha::{AlphaForm, pressure_alpha};
use ricemath_cubic_eos::{Component, Family};
let c = Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 };
let p = pressure_alpha(Family::Srk, AlphaForm::Rk1949, &c, 250.0,
    1e-3).unwrap();
assert!(p > 0.0);
```

**Sources:** this crate, kind definition. Method: [docs/methods/alpha.md#pressure_alpha](../methods/alpha.md#pressure_alpha).

### z_alpha

**In plain words:** Finds the volume ratio of one substance to an ideal gas using a chosen alpha form.

**More detail:** The [cubic root calculation](https://en.wikipedia.org/wiki/Cubic_equation) scales the chosen pure attraction and co-volume with temperature and pressure. It then selects the liquid, vapor or least-Gibbs-energy root. The selected form replaces the family's built-in alpha rule, and a physical root must remain above reduced co-volume.

**How it fits:** Use [`pressure_alpha`](#pressure_alpha) for the volume-to-pressure direction or [`ln_phi_alpha`](#ln_phi_alpha) for a coefficient with its matching root.

**Availability:** Rust only.

**Inputs:** `family`, `form`, valid component data, finite positive `t` in K and `p` in Pa, and `phase` (`Liquid`, `Vapor`, or `Stable`).

**Result:** The dimensionless compressibility factor Z for the selected phase.

**It fails when:** Inputs or the root factor are invalid, arithmetic is nonfinite, or no physical root is available.

**Method:** Builds reduced attraction and co-volume, then selects a cubic root with `z_phase`.

```rust
use ricemath_cubic_eos::alpha::{AlphaForm, z_alpha};
use ricemath_cubic_eos::{Component, Family, Phase};
let c = Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 };
let z = z_alpha(Family::Srk, AlphaForm::Rk1949, &c, 300.0, 1e5,
    Phase::Vapor).unwrap();
assert!(z > 0.9 && z < 1.0);
```

**Sources:** this crate, kind derived. Method: [docs/methods/alpha.md#z_alpha](../methods/alpha.md#z_alpha).

### ln_phi_alpha

**In plain words:** Calculates a correction for the tendency of one substance to leave a phase using a chosen alpha form.

**More detail:** The [Helmholtz-energy derivative method](https://en.wikipedia.org/wiki/Helmholtz_free_energy) evaluates a pure-fluid log fugacity coefficient after selecting the requested root. Attraction follows the caller-selected alpha form. Returning the coefficient and Z together keeps the two results tied to one phase; a missing physical root causes failure.

**How it fits:** Use [`z_alpha`](#z_alpha) for Z alone or [`mixture_ln_phi_alpha`](#mixture_ln_phi_alpha) for multiple components.

**Availability:** Rust only.

**Inputs:** The same family, form, component, temperature in K, pressure in Pa and phase as `z_alpha`.

**Result:** A pair `(ln_phi, z)` of dimensionless values.

**It fails when:** The inputs are invalid, arithmetic is nonfinite, or no physical root is available.

**Method:** Selects the phase root and evaluates the residual Helmholtz derivative for that root.

```rust
use ricemath_cubic_eos::alpha::{AlphaForm, ln_phi_alpha};
use ricemath_cubic_eos::{Component, Family, Phase};
let c = Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 };
let (lp, z) = ln_phi_alpha(Family::Srk, AlphaForm::Rk1949, &c, 300.0,
    1e5, Phase::Vapor).unwrap();
assert!(lp < 0.0 && lp > -0.1 && z < 1.0);
```

**Sources:** this crate, kind derived. Method: [docs/methods/alpha.md#ln_phi_alpha](../methods/alpha.md#ln_phi_alpha).

### mixture_pressure_alpha

**In plain words:** Calculates mixture pressure with a chosen alpha form for each substance.

**More detail:** The [one-fluid mixing rule](https://en.wikipedia.org/wiki/Combining_rules) combines attractions from the separately supplied component alpha forms. It uses geometric means for pair attraction and mole-fraction averages for co-volume before evaluating cubic pressure. Volume must exceed mixture co-volume; the finite returned pressure can be negative.

**How it fits:** Use [`mixture_z_alpha`](#mixture_z_alpha) when pressure is known, or [`pressure`](#pressure) for the standard family temperature rule.

**Availability:** Rust only.

**Inputs:** A valid `Mixture`, at least n `forms`, exactly n finite nonnegative amounts `x` with finite positive sum, finite positive `t` in K, finite positive `v` in m³/mol greater than mixture b, and at least `ALPHA_WORK * n` scratch entries.

**Result:** Mixture pressure in Pa; a finite negative model pressure can be returned.

**It fails when:** An amount, temperature, form parameter, volume or buffer length is invalid, or arithmetic is nonfinite.

**Method:** Normalizes amounts and mixes attraction by geometric means with the supplied kij and co-volume by mole fractions before evaluating pressure.

```rust
use ricemath_cubic_eos::alpha::{ALPHA_WORK, AlphaForm,
    mixture_pressure_alpha};
use ricemath_cubic_eos::{Component, Family, Mixture};
let comps = [
    Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 },
    Component { tc: 425.1, pc: 3.8e6, omega: 0.2 },
];
let mix = Mixture::new(Family::Srk, &comps, &[]).unwrap();
let forms = [AlphaForm::Rk1949; 2];
let mut work = [0.0; 2 * ALPHA_WORK];
let p = mixture_pressure_alpha(&mix, &forms, &[0.4, 0.6], 300.0, 1e-3,
    &mut work).unwrap();
assert!(p > 0.0);
```

**Sources:** this crate, kind derived. Method: [docs/methods/alpha.md#mixture_pressure_alpha](../methods/alpha.md#mixture_pressure_alpha).

### mixture_z_alpha

**In plain words:** Finds the volume ratio of a mixture to an ideal gas with a chosen alpha form for each substance.

**More detail:** The [cubic root method](https://en.wikipedia.org/wiki/Cubic_equation) uses mixture parameters built from the caller's component alpha forms. It reduces them at the supplied temperature and pressure and selects the requested phase root. The same composition and forms must be used for any later property comparison.

**How it fits:** Use [`mixture_pressure_alpha`](#mixture_pressure_alpha) for a known volume or [`mixture_ln_phi_alpha`](#mixture_ln_phi_alpha) to return Z with all log coefficients.

**Availability:** Rust only.

**Inputs:** A valid `Mixture`, at least n `forms`, exactly n finite nonnegative amounts `x` with finite positive sum, `Conditions` with finite positive temperature in K and pressure in Pa and a phase choice, and at least `ALPHA_WORK * n` scratch entries.

**Result:** The dimensionless mixture compressibility factor Z for the chosen phase.

**It fails when:** An input or buffer length is invalid, arithmetic is nonfinite, or no physical root is available.

**Method:** Mixes attraction and co-volume, builds reduced parameters, and selects the phase root.

```rust
use ricemath_cubic_eos::alpha::{ALPHA_WORK, AlphaForm, Conditions,
    mixture_z_alpha};
use ricemath_cubic_eos::{Component, Family, Mixture, Phase};
let comps = [Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 }];
let mix = Mixture::new(Family::Srk, &comps, &[]).unwrap();
let mut work = [0.0; ALPHA_WORK];
let cond = Conditions { t: 300.0, p: 1e5, phase: Phase::Vapor };
let z = mixture_z_alpha(&mix, &[AlphaForm::Rk1949], &[1.0], &cond, &mut
    work).unwrap();
assert!(z > 0.9 && z < 1.0);
```

**Sources:** this crate, kind derived. Method: [docs/methods/alpha.md#mixture_z_alpha](../methods/alpha.md#mixture_z_alpha).

### mixture_ln_phi_alpha

**In plain words:** Calculates phase corrections for every substance in a mixture using chosen alpha forms.

**More detail:** The [Helmholtz-energy derivative method](https://en.wikipedia.org/wiki/Helmholtz_free_energy) evaluates component log fugacity coefficients for the selected mixture root. Each component's caller-selected alpha form enters the geometric-mean attraction sum. The returned Z and written coefficients describe the same state; failed calls can leave partial work and output.

**How it fits:** Use [`mixture_z_alpha`](#mixture_z_alpha) for the root alone or [`ln_phi`](#ln_phi) for coefficients under the built-in family temperature rule.

**Availability:** Rust only.

**Inputs:** The mixture, forms, amounts, conditions and scratch of `mixture_z_alpha`, plus `out` with at least n entries.

**Result:** Returns dimensionless Z and writes dimensionless ln phi for each component into `out`.

**It fails when:** An input or buffer length is invalid, arithmetic is nonfinite, or no physical root is available. Output and scratch can be partly written on failure.

**Method:** Uses geometric-mean mixture attraction and the residual Helmholtz composition derivative at the selected phase root.

```rust
use ricemath_cubic_eos::alpha::{ALPHA_WORK, AlphaForm, Conditions,
    mixture_ln_phi_alpha};
use ricemath_cubic_eos::{Component, Family, Mixture, Phase};
let comps = [
    Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 },
    Component { tc: 425.1, pc: 3.8e6, omega: 0.2 },
];
let mix = Mixture::new(Family::Srk, &comps, &[]).unwrap();
let forms = [AlphaForm::Rk1949; 2];
let (mut work, mut out) = ([0.0; 2 * ALPHA_WORK], [0.0; 2]);
let cond = Conditions { t: 300.0, p: 1e5, phase: Phase::Vapor };
let z = mixture_ln_phi_alpha(&mix, &forms, &[0.4, 0.6], &cond, &mut
    work, &mut out).unwrap();
assert!(z > 0.0 && out.iter().all(|lp| lp.is_finite()));
```

## Numbers with an uncertainty (Rust)

The measured-value types are shared by the ricemath libraries (`ricemath_core::measured`); `Measured::new` gives the shared error, and `?` changes it into the `UncertainError` of this library.

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use this and what the standard deviation means.

Every function on this page that has no `_u` form takes plain numbers only. The list of functions that have a `_u` form is in [the scope table](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/uncertainty-scope.md).

Each plain function above keeps its form. These functions are for a caller who also knows the standard deviation of an input. Each `_u` function takes one measured number (value and standard deviation) for each real input, in the order of the plain function. Each `_propagate` function takes arrays of values and standard deviations, an optional correlation matrix, and also returns the full gradient. The value of the result has the same bits as the plain result. A warning `near_limit` means that the value plus or minus 2 standard deviations leaves the range of an input, or comes close to a place where the formula changes (corner). At a jump of the formula the output is unavailable: a function with one output gives an error. Functions of the groups roots, alpha, volume, wilson and fugacity follow in later rows.

**Sources:** this crate, kind derived. Method: [docs/methods/alpha.md#mixture_ln_phi_alpha](../methods/alpha.md#mixture_ln_phi_alpha).

### exact

**In plain words:** Makes a measured number with no uncertainty.

**More detail:** The standard deviation is 0, so the input counts as exact in the uncertain calls.

**How it fits:** Use it with the `_u` functions, for example [`m_factor_u`](#m_factor_u), for an input that you know exactly.

**Availability:** Rust only.

**Inputs:** `value`: the number.

**Result:** A measured number with standard deviation 0.

**It fails when:** It does not fail.

**Method:** Stores the value and a standard deviation of 0.

### std_dev

**In plain words:** Reads the standard deviation of a measured number.

**More detail:** The standard deviation has the unit of the value. For a temperature it is a temperature difference.

**How it fits:** Pair it with the method `value` of the same measured number.

**Availability:** Rust only.

**Inputs:** A measured number.

**Result:** Its standard deviation.

**It fails when:** It does not fail.

**Method:** Returns the stored field.

### m_factor_u

**In plain words:** Gives the temperature-rule factor m with its uncertainty, for an acentric factor with a standard deviation.

**More detail:** The derivative of the polynomial gives the standard deviation. For PR78 near omega = 0.491 the polynomial changes: a small step across this point is a corner (warning near_limit), a larger step is a jump and gives an error.

**How it fits:** Same inputs as [`m_factor`](#m_factor), with a measured omega.

**Availability:** Rust only.

**Inputs:** `family`; `omega`: measured acentric factor in [-1, 3].

**Result:** The value of `m_factor` with its standard deviation and an optional warning.

**It fails when:** The plain call fails, the standard deviation is bad, or the PR78 switch is a jump.

**Method:** Exact derivative of the polynomial, computed in f64.

**Sources:** Same method as `m_factor`.

### m_factor_propagate

**In plain words:** Gives the same as `m_factor_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`m_factor_u`](#m_factor_u).

**Availability:** Rust only.

**Inputs:** `family`; arrays of one value and one standard deviation; an optional correlation matrix.

**Result:** The result of `m_factor_u` and the gradient.

**It fails when:** As `m_factor_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

**Sources:** Same method as `m_factor`.

### alpha_u

**In plain words:** Gives the temperature multiplier alpha with its uncertainty, for a measured omega and a measured reduced temperature.

**More detail:** The derivatives with respect to omega and the reduced temperature are exact. The PR78 switch of omega is a corner or a jump as for `m_factor_u`.

**How it fits:** Same inputs as [`alpha`](#alpha), each as a measured number.

**Availability:** Rust only.

**Inputs:** `family`; `omega` and `tr`, each measured.

**Result:** The value of `alpha` with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or the PR78 switch is a jump.

**Method:** Exact partial derivatives of (1 + m (1 - sqrt(tr)))^2.

**Sources:** Same method as `alpha`.

### alpha_propagate

**In plain words:** Gives the same as `alpha_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[omega, tr]`.

**How it fits:** Lower-level form of [`alpha_u`](#alpha_u).

**Availability:** Rust only.

**Inputs:** `family`; arrays of two values and two standard deviations; an optional correlation matrix.

**Result:** The result of `alpha_u` and the gradient.

**It fails when:** As `alpha_u`, or the matrix is not valid.

**Method:** Variance with the full gradient and the matrix.

**Sources:** Same method as `alpha`.

### pure_a_u

**In plain words:** Gives the attraction parameter with its uncertainty, for a measured critical temperature, critical pressure, acentric factor and temperature.

**More detail:** The inputs are in the order of the fields of the component, then the temperature. The PR78 switch of omega is a corner or a jump.

**How it fits:** Same inputs as [`pure_a`](#pure_a).

**Availability:** Rust only.

**Inputs:** `family`; `tc`, `pc`, `omega`, `t`, each measured.

**Result:** The value of `pure_a` with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or the PR78 switch is a jump.

**Method:** Exact partial derivatives of ac (1 + m (1 - sqrt(t / tc)))^2.

**Sources:** Same method as `pure_a`.

### pure_a_propagate

**In plain words:** Gives the same as `pure_a_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, pc, omega, t]`.

**How it fits:** Lower-level form of [`pure_a_u`](#pure_a_u).

**Availability:** Rust only.

**Inputs:** `family`; arrays of four values and four standard deviations; an optional correlation matrix.

**Result:** The result of `pure_a_u` and the gradient.

**It fails when:** As `pure_a_u`, or the matrix is not valid.

**Method:** Variance with the full gradient and the matrix.

**Sources:** Same method as `pure_a`.

### pure_da_dt_u

**In plain words:** Gives the temperature derivative of the attraction parameter with its uncertainty.

**More detail:** The inputs are as for `pure_a_u`. The PR78 switch of omega is a corner or a jump.

**How it fits:** Same inputs as [`pure_da_dt`](#pure_da_dt).

**Availability:** Rust only.

**Inputs:** `family`; `tc`, `pc`, `omega`, `t`, each measured.

**Result:** The value of `pure_da_dt` with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or the PR78 switch is a jump.

**Method:** Exact partial derivatives of -(ac m s) / sqrt(tc t).

**Sources:** Same method as `pure_da_dt`.

### pure_da_dt_propagate

**In plain words:** Gives the same as `pure_da_dt_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, pc, omega, t]`.

**How it fits:** Lower-level form of [`pure_da_dt_u`](#pure_da_dt_u).

**Availability:** Rust only.

**Inputs:** `family`; arrays of four values and four standard deviations; an optional correlation matrix.

**Result:** The result of `pure_da_dt_u` and the gradient.

**It fails when:** As `pure_da_dt_u`, or the matrix is not valid.

**Method:** Variance with the full gradient and the matrix.

**Sources:** Same method as `pure_da_dt`.

### pure_b_u

**In plain words:** Gives the co-volume b with its uncertainty, for measured inputs.

**More detail:** The gradient with respect to omega is 0: omega is only checked.

**How it fits:** Same inputs as [`pure_b`](#pure_b), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** `family`; measured `tc`, `pc`, `omega`.

**Result:** The value of `pure_b` with its standard deviation and an optional warning.

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

**Sources:** Same method as `pure_b`.

### pure_b_propagate

**In plain words:** Gives the same as `pure_b_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, pc, omega]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`pure_b_u`](#pure_b_u).

**Availability:** Rust only.

**Inputs:** Arrays of 3 values and 3 standard deviations; an optional correlation matrix; plain arguments as for `pure_b_u`.

**Result:** The result of `pure_b_u` and the gradient.

**It fails when:** As `pure_b_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

**Sources:** Same method as `pure_b`.

### z_roots_u

**In plain words:** Gives the real roots of the cubic with their uncertainty, for a measured A and a measured B.

**More detail:** Each of the three result slots is available or has a reason. An unused slot is unavailable with the reason `no such root`. At a double root the slope is not finite: the slot is unavailable. When the number of roots changes within 2 standard deviations, a small step is a corner (warning near_limit) and a larger step is a jump, so the slot is unavailable. A or B within 2 standard deviations of its limit gives the warning near_limit.

**How it fits:** Same inputs as [`z_roots`](#z_roots), each as a measured number.

**Availability:** Rust only.

**Inputs:** `family`; `a`: measured A, at least 0; `b`: measured B, above 0.

**Result:** The count of roots and, for each slot, the root with its standard deviation and an optional warning.

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact slope of each root from the derivative of the cubic, computed in f64.

**Sources:** Same method as `z_roots`.

### z_roots_propagate

**In plain words:** Gives the same as `z_roots_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[a, b]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite. This form promises the full gradient, so a slot at a double root is unavailable also when the inputs are exact.

**How it fits:** Lower-level form of [`z_roots_u`](#z_roots_u).

**Availability:** Rust only.

**Inputs:** `family`; arrays of 2 values and 2 standard deviations; an optional correlation matrix.

**Result:** The result of `z_roots_u` and the gradient of each slot.

**It fails when:** As `z_roots_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

**Sources:** Same method as `z_roots`.

### z_phase_u

**In plain words:** Gives the chosen root of the cubic with its uncertainty, for a measured A and a measured B.

**More detail:** The root count changes at a fold, and the stable root switches where the Gibbs energies of two roots are equal. A change within 2 standard deviations is a corner (warning near_limit) when the step is small and a jump (an error) when it is larger. A or B within 2 standard deviations of its limit gives the warning near_limit.

**How it fits:** Same inputs as [`z_phase`](#z_phase); the phase stays a plain argument.

**Availability:** Rust only.

**Inputs:** `family`; `a` and `b`, each measured; `phase`.

**Result:** The value of `z_phase` with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or the change of root is a jump.

**Method:** Exact slope of the chosen root from the derivative of the cubic, computed in f64.

**Sources:** Same method as `z_phase`.

### z_phase_propagate

**In plain words:** Gives the same as `z_phase_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[a, b]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`z_phase_u`](#z_phase_u).

**Availability:** Rust only.

**Inputs:** `family`; arrays of 2 values and 2 standard deviations; an optional correlation matrix; `phase`.

**Result:** The result of `z_phase_u` and the gradient.

**It fails when:** As `z_phase_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

**Sources:** Same method as `z_phase`.

### saturation_pressure_u

**In plain words:** Gives the saturation pressure of a pure component with its uncertainty, for measured critical data, acentric factor and temperature.

**More detail:** The slope comes from the condition that the liquid and the vapor have equal fugacity, not from the loop of the solver. A temperature within 2 standard deviations of the critical temperature gives the warning near_limit. For PR78 near omega = 0.491 the polynomial of m changes: a small step is a corner and a larger step is a jump, which gives an error.

**How it fits:** Same inputs as [`saturation_pressure`](#saturation_pressure), each as a measured number.

**Availability:** Rust only.

**Inputs:** `family`; `tc`, `pc`, `omega` and `t`, each measured.

**Result:** The value of `saturation_pressure` with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or the PR78 switch is a jump.

**Method:** Exact implicit derivative of equal fugacity, computed in f64.

**Sources:** Same method as `saturation_pressure`.

### saturation_pressure_propagate

**In plain words:** Gives the same as `saturation_pressure_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs and the gradient are `[tc, pc, omega, t]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`saturation_pressure_u`](#saturation_pressure_u).

**Availability:** Rust only.

**Inputs:** `family`; arrays of 4 values and 4 standard deviations; an optional correlation matrix.

**Result:** The result of `saturation_pressure_u` and the gradient.

**It fails when:** As `saturation_pressure_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

**Sources:** Same method as `saturation_pressure`.

### saturation_z_u

**In plain words:** Gives the liquid and vapor compressibility at saturation with their uncertainty, for measured critical data, acentric factor and temperature.

**More detail:** Each of the two roots is available or has a reason. The slope includes the change of the saturation pressure. For PR78 near omega = 0.491 a root is a corner (warning near_limit) or a jump (unavailable), root by root.

**How it fits:** Same inputs as [`saturation_z`](#saturation_z), each as a measured number.

**Availability:** Rust only.

**Inputs:** `family`; `tc`, `pc`, `omega` and `t`, each measured.

**Result:** The liquid and the vapor root, each with its standard deviation and an optional warning.

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact implicit derivative of the root and of equal fugacity, computed in f64.

**Sources:** Same method as `saturation_z`.

### saturation_z_propagate

**In plain words:** Gives the same as `saturation_z_u` from arrays, with a correlation matrix, and the gradient of each root.

**More detail:** The inputs and each gradient are `[tc, pc, omega, t]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`saturation_z_u`](#saturation_z_u).

**Availability:** Rust only.

**Inputs:** `family`; arrays of 4 values and 4 standard deviations; an optional correlation matrix.

**Result:** The result of `saturation_z_u` and a gradient for each root.

**It fails when:** As `saturation_z_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

**Sources:** Same method as `saturation_z`.

### saturation_temperature_u

**In plain words:** Gives the saturation temperature of a pure component with its uncertainty, for measured critical data, acentric factor and pressure.

**More detail:** The slope comes from the condition of equal fugacity. A pressure within 2 standard deviations of the critical pressure gives the warning near_limit. For PR78 near omega = 0.491 the result is a corner or a jump, as for `saturation_pressure_u`.

**How it fits:** Same inputs as [`saturation_temperature`](#saturation_temperature), each as a measured number.

**Availability:** Rust only.

**Inputs:** `family`; `tc`, `pc`, `omega` and `p`, each measured.

**Result:** The value of `saturation_temperature` with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or the PR78 switch is a jump.

**Method:** Exact implicit derivative of equal fugacity, computed in f64.

**Sources:** Same method as `saturation_temperature`.

### saturation_temperature_propagate

**In plain words:** Gives the same as `saturation_temperature_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs and the gradient are `[tc, pc, omega, p]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`saturation_temperature_u`](#saturation_temperature_u).

**Availability:** Rust only.

**Inputs:** `family`; arrays of 4 values and 4 standard deviations; an optional correlation matrix.

**Result:** The result of `saturation_temperature_u` and the gradient.

**It fails when:** As `saturation_temperature_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

**Sources:** Same method as `saturation_temperature`.

### alpha_derivs_u

**In plain words:** Gives alpha and its first and second derivatives with respect to T with its uncertainty, for measured inputs.

**More detail:** Each of the three outputs has its own standard deviation. For the Mathias-Copeman form, within 2 standard deviations of T = Tc the value is a corner (warning near_limit) and a second derivative that steps is unavailable.

**How it fits:** Same inputs as [`alpha_derivs`](#alpha_derivs), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** `form` (plain); measured `tc`, `t`.

**Result:** `value`, `d1` and `d2`, each with its standard deviation (or the reason why it is unavailable).

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

**Sources:** Same method as `alpha_derivs`.

### alpha_derivs_propagate

**In plain words:** Gives the same as `alpha_derivs_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, t]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`alpha_derivs_u`](#alpha_derivs_u).

**Availability:** Rust only.

**Inputs:** Arrays of 2 values and 2 standard deviations; an optional correlation matrix; plain arguments as for `alpha_derivs_u`.

**Result:** The result of `alpha_derivs_u` and the gradient.

**It fails when:** As `alpha_derivs_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

**Sources:** Same method as `alpha_derivs`.

### pure_a_derivs_u

**In plain words:** Gives the attraction a and its first and second derivatives with respect to T with its uncertainty, for measured inputs.

**More detail:** Each of the three outputs has its own standard deviation. The Mathias-Copeman switch at T = Tc is a corner or, for an output that steps, unavailable.

**How it fits:** Same inputs as [`pure_a_derivs`](#pure_a_derivs), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** `family`, `form` (plain); measured `tc`, `pc`, `omega`, `t`.

**Result:** `value`, `d1` and `d2`, each with its standard deviation (or the reason why it is unavailable).

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

**Sources:** Same method as `pure_a_derivs`.

### pure_a_derivs_propagate

**In plain words:** Gives the same as `pure_a_derivs_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, pc, omega, t]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`pure_a_derivs_u`](#pure_a_derivs_u).

**Availability:** Rust only.

**Inputs:** Arrays of 4 values and 4 standard deviations; an optional correlation matrix; plain arguments as for `pure_a_derivs_u`.

**Result:** The result of `pure_a_derivs_u` and the gradient.

**It fails when:** As `pure_a_derivs_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

**Sources:** Same method as `pure_a_derivs`.

### pressure_alpha_u

**In plain words:** Gives the pressure from the volume with a caller alpha form with its uncertainty, for measured inputs.

**More detail:** The Mathias-Copeman switch at T = Tc is a corner and gives the warning near_limit.

**How it fits:** Same inputs as [`pressure_alpha`](#pressure_alpha), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** `family`, `form` (plain); measured `tc`, `pc`, `omega`, `t`, `v`.

**Result:** The value of `pressure_alpha` with its standard deviation and an optional warning.

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

**Sources:** Same method as `pressure_alpha`.

### pressure_alpha_propagate

**In plain words:** Gives the same as `pressure_alpha_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, pc, omega, t, v]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`pressure_alpha_u`](#pressure_alpha_u).

**Availability:** Rust only.

**Inputs:** Arrays of 5 values and 5 standard deviations; an optional correlation matrix; plain arguments as for `pressure_alpha_u`.

**Result:** The result of `pressure_alpha_u` and the gradient.

**It fails when:** As `pressure_alpha_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

**Sources:** Same method as `pressure_alpha`.

### z_alpha_u

**In plain words:** Gives the compressibility factor of a chosen root with a caller alpha form with its uncertainty, for measured inputs.

**More detail:** The slope of the root is the implicit derivative of the cubic. At a fold of the cubic it has no single slope and the call gives an error.

**How it fits:** Same inputs as [`z_alpha`](#z_alpha), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** `family`, `form`, `phase` (plain); measured `tc`, `pc`, `omega`, `t`, `p`.

**Result:** The value of `z_alpha` with its standard deviation and an optional warning.

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

**Sources:** Same method as `z_alpha`.

### z_alpha_propagate

**In plain words:** Gives the same as `z_alpha_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, pc, omega, t, p]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`z_alpha_u`](#z_alpha_u).

**Availability:** Rust only.

**Inputs:** Arrays of 5 values and 5 standard deviations; an optional correlation matrix; plain arguments as for `z_alpha_u`.

**Result:** The result of `z_alpha_u` and the gradient.

**It fails when:** As `z_alpha_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

**Sources:** Same method as `z_alpha`.

### ln_phi_alpha_u

**In plain words:** Gives the logarithm of the fugacity coefficient and Z with a caller alpha form with its uncertainty, for measured inputs.

**More detail:** Both outputs use the implicit derivative of the root Z. At a fold of the cubic the call gives an error.

**How it fits:** Same inputs as [`ln_phi_alpha`](#ln_phi_alpha), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** `family`, `form`, `phase` (plain); measured `tc`, `pc`, `omega`, `t`, `p`.

**Result:** `ln_phi` and `z`, each with its standard deviation (or the reason why it is unavailable).

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

**Sources:** Same method as `ln_phi_alpha`.

### ln_phi_alpha_propagate

**In plain words:** Gives the same as `ln_phi_alpha_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, pc, omega, t, p]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`ln_phi_alpha_u`](#ln_phi_alpha_u).

**Availability:** Rust only.

**Inputs:** Arrays of 5 values and 5 standard deviations; an optional correlation matrix; plain arguments as for `ln_phi_alpha_u`.

**Result:** The result of `ln_phi_alpha_u` and the gradient.

**It fails when:** As `ln_phi_alpha_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

**Sources:** Same method as `ln_phi_alpha`.

### ln_phi_shift_u

**In plain words:** Gives the volume-translation term of ln phi with its uncertainty, for measured inputs.

**More detail:** The function is smooth for `t` > 0 and `p` > 0.

**How it fits:** Same inputs as [`ln_phi_shift`](#ln_phi_shift), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** measured `c`, `t`, `p`.

**Result:** The value of `ln_phi_shift` with its standard deviation and an optional warning.

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

**Sources:** Same method as `ln_phi_shift`.

### pressure_u

**In plain words:** Gives the pressure from a measured temperature and molar volume with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`pressure`](#pressure), with a measured number for `t`, `v`; `mix` and `x` are exact.

**Availability:** Rust only.

**Inputs:** measured `t`, `v`; the other arguments as for `pressure`.

**Result:** The value of `pressure`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `pressure`.

### residual_enthalpy_u

**In plain words:** Gives the residual enthalpy with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`residual_enthalpy`](#residual_enthalpy), with a measured number for `t`, `p`, `z`; `mix` and `x` are exact.

**Availability:** Rust only.

**Inputs:** measured `t`, `p`, `z`; the other arguments as for `residual_enthalpy`.

**Result:** The value of `residual_enthalpy`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `residual_enthalpy`.

### residual_entropy_u

**In plain words:** Gives the residual entropy with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`residual_entropy`](#residual_entropy), with a measured number for `t`, `p`, `z`; `mix` and `x` are exact.

**Availability:** Rust only.

**Inputs:** measured `t`, `p`, `z`; the other arguments as for `residual_entropy`.

**Result:** The value of `residual_entropy`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `residual_entropy`.

### residual_gibbs_u

**In plain words:** Gives the residual Gibbs energy with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`residual_gibbs`](#residual_gibbs), with a measured number for `t`, `p`, `z`; `mix` and `x` are exact.

**Availability:** Rust only.

**Inputs:** measured `t`, `p`, `z`; the other arguments as for `residual_gibbs`.

**Result:** The value of `residual_gibbs`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `residual_gibbs`.

### mixture_d2a_dt2_u

**In plain words:** Gives the second temperature derivative of the mixture parameter a with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`mixture_d2a_dt2`](#mixture_d2a_dt2), with a measured number for `t`; `mix` and `x` are exact.

**Availability:** Rust only.

**Inputs:** measured `t`; the other arguments as for `mixture_d2a_dt2`.

**Result:** The value of `mixture_d2a_dt2`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `mixture_d2a_dt2`.

### wilson_bubble_pressure_u

**In plain words:** Gives the Wilson bubble pressure with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`wilson_bubble_pressure`](#wilson_bubble_pressure), with a measured number for `t`; the components and `x` are exact.

**Availability:** Rust only.

**Inputs:** measured `t`; the other arguments as for `wilson_bubble_pressure`.

**Result:** The value of `wilson_bubble_pressure`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `wilson_bubble_pressure`.

### wilson_dew_pressure_u

**In plain words:** Gives the Wilson dew pressure with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`wilson_dew_pressure`](#wilson_dew_pressure), with a measured number for `t`; the components and `y` are exact.

**Availability:** Rust only.

**Inputs:** measured `t`; the other arguments as for `wilson_dew_pressure`.

**Result:** The value of `wilson_dew_pressure`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `wilson_dew_pressure`.

### wilson_bubble_temperature_u

**In plain words:** Gives the Wilson bubble temperature with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`wilson_bubble_temperature`](#wilson_bubble_temperature), with a measured number for `p`; the components and `x` are exact.

**Availability:** Rust only.

**Inputs:** measured `p`; the other arguments as for `wilson_bubble_temperature`.

**Result:** The value of `wilson_bubble_temperature`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `wilson_bubble_temperature`.

### wilson_dew_temperature_u

**In plain words:** Gives the Wilson dew temperature with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`wilson_dew_temperature`](#wilson_dew_temperature), with a measured number for `p`; the components and `y` are exact.

**Availability:** Rust only.

**Inputs:** measured `p`; the other arguments as for `wilson_dew_temperature`.

**Result:** The value of `wilson_dew_temperature`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `wilson_dew_temperature`.

### bubble_pressure_u

**In plain words:** Gives the bubble pressure with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`bubble_pressure`](#bubble_pressure), with a measured number for `t`; `mix` and `x` are exact.

**Availability:** Rust only.

**Inputs:** measured `t`; the other arguments as for `bubble_pressure`.

**Result:** The value of `bubble_pressure`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `bubble_pressure`.

### dew_pressure_u

**In plain words:** Gives the dew pressure with its uncertainty, for measured inputs.

**More detail:** The standard deviation is first order for independent inputs, with slopes by central differences. Where a slope is not single and finite, the call gives an error and never a wrong number.

**How it fits:** Same inputs as [`dew_pressure`](#dew_pressure), with a measured number for `t`; `mix` and `y` are exact.

**Availability:** Rust only.

**Inputs:** measured `t`; the other arguments as for `dew_pressure`.

**Result:** The value of `dew_pressure`, bit for bit, with its standard deviation and an optional warning.

**It fails when:** The plain call fails, a standard deviation is bad, or a slope is not single and finite.

**Method:** First-order propagation; slopes by central differences.

**Sources:** Same method as `dew_pressure`.

### ln_phi_shift_propagate

**In plain words:** Gives the same as `ln_phi_shift_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[c, t, p]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`ln_phi_shift_u`](#ln_phi_shift_u).

**Availability:** Rust only.

**Inputs:** Arrays of 3 values and 3 standard deviations; an optional correlation matrix; plain arguments as for `ln_phi_shift_u`.

**Result:** The result of `ln_phi_shift_u` and the gradient.

**It fails when:** As `ln_phi_shift_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

**Sources:** Same method as `ln_phi_shift`.

### wilson_k_u

**In plain words:** Gives the Wilson K value with its uncertainty, for measured inputs.

**More detail:** The function is smooth for `t` > 0 and `p` > 0.

**How it fits:** Same inputs as [`wilson_k`](#wilson_k), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** measured `tc`, `pc`, `omega`, `t`, `p`.

**Result:** The value of `wilson_k` with its standard deviation and an optional warning.

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

**Sources:** Same method as `wilson_k`.

### wilson_k_propagate

**In plain words:** Gives the same as `wilson_k_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, pc, omega, t, p]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`wilson_k_u`](#wilson_k_u).

**Availability:** Rust only.

**Inputs:** Arrays of 5 values and 5 standard deviations; an optional correlation matrix; plain arguments as for `wilson_k_u`.

**Result:** The result of `wilson_k_u` and the gradient.

**It fails when:** As `wilson_k_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

**Sources:** Same method as `wilson_k`.

### wilson_ln_k_u

**In plain words:** Gives the natural logarithm of the Wilson K value with its uncertainty, for measured inputs.

**More detail:** The function is smooth for `t` > 0 and `p` > 0.

**How it fits:** Same inputs as [`wilson_ln_k`](#wilson_ln_k), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** measured `tc`, `pc`, `omega`, `t`, `p`.

**Result:** The value of `wilson_ln_k` with its standard deviation and an optional warning.

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

**Sources:** Same method as `wilson_ln_k`.

### wilson_ln_k_propagate

**In plain words:** Gives the same as `wilson_ln_k_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, pc, omega, t, p]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`wilson_ln_k_u`](#wilson_ln_k_u).

**Availability:** Rust only.

**Inputs:** Arrays of 5 values and 5 standard deviations; an optional correlation matrix; plain arguments as for `wilson_ln_k_u`.

**Result:** The result of `wilson_ln_k_u` and the gradient.

**It fails when:** As `wilson_ln_k_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

**Sources:** Same method as `wilson_ln_k`.

### wilson_pressure_u

**In plain words:** Gives the Wilson pressure estimate at which K is 1 with its uncertainty, for measured inputs.

**More detail:** The function is smooth for `t` > 0.

**How it fits:** Same inputs as [`wilson_pressure`](#wilson_pressure), with a measured number for each real input.

**Availability:** Rust only.

**Inputs:** measured `tc`, `pc`, `omega`, `t`.

**Result:** The value of `wilson_pressure` with its standard deviation and an optional warning.

**It fails when:** The plain call fails or a standard deviation is bad.

**Method:** Exact derivatives, computed in f64.

**Sources:** Same method as `wilson_pressure`.

### wilson_pressure_propagate

**In plain words:** Gives the same as `wilson_pressure_u` from arrays, with a correlation matrix, and the gradient.

**More detail:** The inputs are `[tc, pc, omega, t]`. The matrix must be symmetric, have a diagonal of 1 and be positive semidefinite.

**How it fits:** Lower-level form of [`wilson_pressure_u`](#wilson_pressure_u).

**Availability:** Rust only.

**Inputs:** Arrays of 4 values and 4 standard deviations; an optional correlation matrix; plain arguments as for `wilson_pressure_u`.

**Result:** The result of `wilson_pressure_u` and the gradient.

**It fails when:** As `wilson_pressure_u`, or the matrix is not valid.

**Method:** Variance = sum of g[i] g[j] u[i] u[j] r[i][j].

**Sources:** Same method as `wilson_pressure`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

