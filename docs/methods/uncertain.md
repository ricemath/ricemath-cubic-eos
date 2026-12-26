# Methods of `src/uncertain.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## Measured::new

Builds a `Measured` from a value and a standard deviation, in the units of the input. It checks the standard deviation only: it must be finite and `>= 0`, else `UncertainError::BadStdDev` with an empty input name. The value is stored as given; the range of the value is checked later by the function that uses it. It calculates nothing else.

## Measured::exact

Builds a `Measured` with the given value and standard deviation `0`. It cannot fail and calculates nothing.

## Measured accessors

`value` and `std_dev` return the stored value and the stored standard deviation. They calculate nothing.
