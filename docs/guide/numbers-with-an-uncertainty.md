# Numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-cubic-eos/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cubic-eos/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cubic-eos/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cubic-eos/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cubic-eos/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cubic-eos/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-cubic-eos/blob/main/cobol/README.md)

Use this page when your inputs are measured numbers and you want to know how much the result can change because of them. If you only need a result, you do not need this page. The other guides cover every function with plain numbers.

## Without uncertainty nothing changes

The plain call keeps its signature, its type hints, its error messages and its return type. A plain call gives the same result bits as before and is not slower. It takes no new argument. You install nothing more. You can use the whole library and never read this page.

## When to use an uncertain call

The measured-value types are shared by the ricemath libraries (`ricemath_core::measured`). `Measured::new` gives the shared error; `?` changes it into the `UncertainError` of this library. `Measured::from_fraction` makes an input with no uncertainty from an exact fraction.

Use it when each input has a known spread, for example a temperature that a sensor reads to within 0.5 K. The uncertain call gives the result and the spread of the result.

## What std_dev means

You give each input as a measured number: a value and a standard deviation, `std_dev`. The standard deviation has the unit of the input. For a temperature it is a temperature difference. A `std_dev` of 0 means that the input is exact. If all inputs are exact, the result has `std_dev` 0.

To change a plain call, write one measured number for each input, in the order of the plain function. The value of the uncertain result has the same bits as the plain result. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

## One example in each language

The function is `pure_a`, the attraction parameter of a pure substance. The plain call is first. The uncertain call is below it. The inputs are example numbers, not a property database.

### Rust

Plain call:

```rust
let comp = eos::Component { tc: 190.564, pc: 4.5992e6, omega: 0.011_42 };
let a = eos::pure_a(eos::Family::Pr, &comp, 300.0)?;
println!("a = {a}");
```

Uncertain call, with one measured number for each input:

```rust
let tc = Measured::new(190.564, 0.05)?;
let pc = Measured::new(4.5992e6, 5.0e3)?;
let omega = Measured::new(0.011_42, 0.002)?;
let t = Measured::new(300.0, 0.5)?;
let a = eos::eos::pure_a_u(eos::Family::Pr, tc, pc, omega, t)?;
println!("a = {} +/- {}", a.value, a.std_dev);
```

Output of the two calls:

```text
a = 0.20220463615294132
a = 0.20220463615294132 +/- 0.00047342161137126364
```

### JavaScript and TypeScript

The inputs count as independent. The call has no correlation matrix.

Plain call, then uncertain call (`tc` and `t` are records, `pc` and `omega` stay exact):

```js
// Plain call: a number
console.log(m.f64.pureA(2, methane, 250));

// Measured call: same name and argument order; tc and t are records, pc and omega stay exact
const r = m.f64.pureA(2, { tc: { value: 190.564, stdDev: 0.5 }, pc: 4.5992e6, omega: 0.01142 },
  { value: 250, stdDev: 2 });
console.log(r.value, r.stdDev);
```

```text
0.22192806471008755
0.22192806471008755 0.0016717491796528804
```

### Go

Plain call, then uncertain call with the suffix `U`:

```go
k, err := cubiceos.WilsonK(&c, 150, 1e6)
```

```go
r := cubiceos.WilsonKU(
	cubiceos.Exact(190.6), cubiceos.Exact(4.6e6), cubiceos.Exact(0.011),
	cubiceos.Measured[float64]{Value: 150, StdDev: 0.5}, cubiceos.Exact(1e6))
```

### Java

Plain call, then uncertain call with the same method name:

```java
double plain = Cubiceos.pureA(Family.PR, methane, 250.0);
UncertainResult measured = Cubiceos.pureA(Family.PR, new Measured(190.56, 0.05), new Measured(4.599e6, 5.0e3),
        new Measured(0.011, 0.002), new Measured(250.0, 0.1));
```

```text
plain a: 0.22197
measured a: 0.22197 +- 0.00035
```

### Other languages

Python, R, Perl, MATLAB, Ada, Fortran, COBOL, C and Excel have the same idea. Read the page of your language: [Python](https://github.com/ricemath/ricemath-cubic-eos/blob/main/python/README.md), [Perl](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/perl.md), [MATLAB](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/matlab.md), [Ada](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/ada.md), [Fortran](https://github.com/ricemath/ricemath-cubic-eos/blob/main/fortran/README.md), [C](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/c-api.md) and [Excel](https://github.com/ricemath/ricemath-cubic-eos/blob/main/docs/excel.md). In Perl and MATLAB the inputs count as independent.

### C#

Plain call, then uncertain call with the same method name (`Component<Measured>` holds the three component numbers):

```csharp
double plain = CubicEos.PureA(Family.Pr, methane, 150.0);
UncertainResult measured = CubicEos.PureA(Family.Pr,
    new Component<Measured>(new Measured(190.56, 0.05), new Measured(4.599e6, 5.0e3), new Measured(0.0115, 0.002)),
    new Measured(150.0, 0.5));
```

```text
plain a: 0.272155
measured a: 0.272155 +/- 0.00049
```

## A warning

The warning is `near_limit`. It means that the nominal value plus or minus 2 standard deviations of an input leaves the range of that input. You get the full result and a warning that names the input. It is not a failure. A nominal value outside the range is an error, as in the plain call.

In Rust the warning is a field of the result, and it prints like this:

```rust
let tc = Measured::exact(190.564);
let pc = Measured::exact(4.5992e6);
let omega = Measured::new(2.95, 0.1)?;
let t = Measured::exact(300.0);
let a = eos::eos::pure_a_u(eos::Family::Pr, tc, pc, omega, t)?;
println!("{a}");
```

```text
0.02954475396533594 +/- 0.00021988524725102227 (warning: near_limit: omega)
```

In JavaScript, Go and Java the result has a warning field or list. In Python it is a `NearLimitWarning`.

## Near a corner

A corner is a place where the formula changes. When the nominal point is within 2 standard deviations of a corner, and the output value changes only a little across it, you get the result with a `near_limit` warning. The larger `+/-` of the two sides is given, plus the size of the step. The result is never smaller than the spread of either side.

## An output that is unavailable

When the output value jumps across a corner, no `+/-` is correct. That output is unavailable, and the call gives the reason. The other outputs of the same call are normal. In Rust an unavailable output is an `Err(Unavailable)` in its field. If a function has one output, or no output is left, the call gives an error.

What to do then: move the nominal point away from the corner, or give a smaller `std_dev`, or use the plain call and treat the number as exact.

## Inputs that are linked

When two inputs share an error, for example two temperatures from one sensor, give the correlation matrix. The result then uses the linked variance. Without a matrix, the inputs count as independent. In Rust the `_propagate` functions take the matrix and also return the full gradient.

## The method is first order

The spread of the result comes from the first derivatives of the function at the nominal point. The method is first order. For a large `std_dev`, or a function that bends strongly, the real spread can differ. The warnings above mark the cases that the library can detect.

## Release notes

This page is new. The newest release notes are in the [CHANGELOG](https://github.com/ricemath/ricemath-cubic-eos/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
