# cubiceos for R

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

## Measured inputs

Plain calls do not change. A plain call gives the same type and the same result bits as before, and the package imports no uncertainty package.

A measured input is an S3 object of class `uncertain` with the fields `nominal` and `std_dev`. You give it in the same place as the plain number, under the same function name and in the same argument order. Give one value and one standard deviation for each measured input. The result is built with the operators of your class.

These functions take measured inputs: `m_factor`, `alpha`, `pure_a`, `pure_da_dt`, `pure_b`, `wilson_k`, `wilson_ln_k`, `wilson_pressure`, `ln_phi_shift`, `z_roots`, `z_phase`, `alpha_derivs`, `pure_a_derivs`, `pressure_alpha`, `z_alpha`, `ln_phi_alpha`, `saturation_pressure`, `saturation_z` and `saturation_temperature`.

| Plain call | Measured call |
| --- | --- |
| `pure_a(2L, methane, 250)` | `pure_a(2L, methane, t)` with `t$nominal == 250` and `t$std_dev == 0.5` |

The measured call supports the operators `+`, `-` and `*` of your class. The nominal result of the measured call has the same bits as the plain result. If one measured input is used in two calls, the difference of the results has the standard deviation of the combined slope, not that of two independent values. When an input has a function `covariance(other)`, the call uses it; without it the inputs are independent. A point where the plain call fails raises the same error, with the name of the input or output. A result near a corner or an input limit comes with a warning of the kind `near_limit`.

For the test doubles that check these calls, read `r/tests/testthat/test-uncertain.R`.
