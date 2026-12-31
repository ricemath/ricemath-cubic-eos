# Exact numbers in the Rust source

An exact number has no measurement in it: an integer, a fraction of two integers in a formula
(1/2, 4/405), a number that a standard defines, a mathematical constant. It is rounded to the
float type one time only.

## The rule

- a. A fraction is two integers and one division in the float type (`1.0 / 3.0`), never `0.3333333333333333`.
- b. Combine exact factors before the rounding: (2/3) * (9/4) is the one fraction 3/2.
- c. Fewest roundings: for 1/q divide by the integer (`x / 3.0`); else multiply by one constant.
- d. An integer exponent is a product or `powi`; 1/2 is `sqrt`, 1/3 is `cbrt`; another fixed p/q is `pow` with one constant.
- e. A mathematical constant comes from `core::f64::consts` (or `f32`), or it is one constant with 17 significant digits and its exact formula in a comment. A number that a standard defines has all its digits.
- f. A power of ten is `1eN` with N of 0 or more; never a negative power of ten: divide (`x / 1e7`).
- g. A measured, fitted or chosen number is not exact: it is written as the source prints it, with the mark `cited`.

## The check

`python3 -I tools/check_exact_numbers.py` reads the files of `tools/exact_scope.txt` (code up to the
line `#[cfg(test)]`; no comments, strings or character literals). A decimal literal passes when its
value is an integer or has a power of two as denominator, or when a mark covers it. A mark starts a
`//` comment and has text after the colon:

- `// cited: <source>` and `// cited-begin: <source>` ... `// cited-end` (rule g)
- `// exact-ok: <reason>`: only a tolerance or a limit of an algorithm
- `// exact-ok-begin: <reason>` ... `// exact-ok-end`: only a table of constants of rule e

`--self-test` checks text in memory. The gate step is `tools/gate.d/15-exact-numbers.sh`.

## Scope

The scope holds 16 hand-written files. These 8 files are not in the scope; each has refused
literals (67 in all) for a later task:

| File | Refused literals |
| --- | --- |
| src/eos.rs | 37 |
| src/simd/aarch64.rs | 14 |
| src/fugacity.rs | 6 |
| src/envelope.rs | 3 |
| src/uncertain.rs | 3 |
| src/wilson.rs | 2 |
| src/flash.rs | 1 |
| src/roots.rs | 1 |

Files in a folder `generated` are made by a tool and stay out.
