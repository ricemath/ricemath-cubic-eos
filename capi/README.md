# C library

See the [C API page](../docs/c-api.md) for building and calling the library.

## Number types

The plain functions use `double`; `_f32` uses `float`.

`_ratio` accepts `rm_ratio { int64_t num; int64_t den; }` for each scalar real input.
A zero denominator is an error. Rounded forms return the same `double` (or result
structure) as the plain call. A ratio that reduces to an integer which `double`
cannot represent, including 2^53 + 1, is an error. Other ratios round once on input.
The exact `ln_phi_shift_ratio` result is an `rm_ratio`; an exact numerator or
denominator that does not fit in `int64_t` is an error. Outputs change only on success.

`_i64` accepts `int64_t` instead of each scalar real input and returns what `_ratio`
returns. It is needed because C silently converts an `int64_t` to `double`, including
integers above 2^53 that lose digits. An `int32_t` can enter `_i64` without loss.
The library allocates no memory for these calls.

For example, these calls print the shown results (0 means success):

```c
float single = 0;
double rounded = 0, integer = 0;
rm_ratio exact = {0, 1};
int32_t code = rm_cubiceos_alpha_f32(2, 0.2f, 1.0f, &single, NULL);
printf("float: %d %.0f\n", (int)code, (double)single);
code = rm_cubiceos_alpha_ratio(2, (rm_ratio){1, 5}, (rm_ratio){1, 1}, &rounded, NULL);
printf("ratio: %d %.0f\n", (int)code, rounded);
code = rm_cubiceos_alpha_i64(2, 0, 1, &integer, NULL);
printf("integer: %d %.0f\n", (int)code, integer);
code = rm_cubiceos_ln_phi_shift_ratio((rm_ratio){0, 1}, (rm_ratio){300, 1},
                                     (rm_ratio){100000, 1}, &exact, NULL);
printf("exact: %d %lld/%lld\n", (int)code, (long long)exact.num, (long long)exact.den);
```

```text
float: 0 1
ratio: 0 1
integer: 0 1
exact: 0 0/1
```

The [number form exceptions](../docs/c-number-form-coverage.md) name each indexed function
without these forms and its reason. Input arrays and structures retain the types
of the present binding; the ratio and integer forms for those inputs are absent.
A `-` in [the shared index](../docs/number-forms.tsv) never adds a new C form.

