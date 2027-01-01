# Excel XLL

The main page, with a section for every function, is [Excel](excel.md). This page keeps the XLL install and technical text.

## Install

The native add-in supports **64-bit Excel for Windows only**.
It is not published. The XLL is never code-signed.
Build it with the commands in [Technical notes](#build), then load it in Excel.

### Unblock and load

Do these steps by hand on your Windows computer:

1. Copy the XLL to a trusted folder that you control for add-ins. Load only a file
   whose origin you trust; keep it at a stable path.
2. The add-in is never signed. Right-click the downloaded `.xll` file, select
   **Properties**, tick **Unblock**, then select **Apply** and **OK** before adding it.
   If Unblock is absent, Windows may not have marked that copy as downloaded.
3. Windows SmartScreen or Excel may warn about an unsigned add-in. Follow your
   organization's policy; a managed installation may need administrator approval.
4. In 64-bit Excel for Windows, select **File > Options > Add-ins**. At **Manage**,
   choose **Excel Add-ins**, select **Go**, then **Browse** to the XLL. Enable its
   checkbox and select **OK**. Unload the Office.js route first if it is active.
5. Enter `=CUBICEOS.OMEGA_A(2)` to check the installation.

## Which route

Use the [Office.js add-in](excel.md) on web, Mac and Windows where custom functions and
the shared runtime are supported. The XLL runs in Windows desktop Excel, needs no web
server and avoids the JavaScript/WebAssembly bridge, making it the faster route for
large sheets; no performance ratio is promised. Both routes register the same names,
`CUBICEOS.<ID>`, so **load only one**. Their mixture range encodings differ.

## Functions

| Function | Inputs | Result |
| --- | --- | --- |
| `CUBICEOS.MIXTURE_CHECK` | mixture range | 0 on success; cell error on invalid mixture |
| `CUBICEOS.VERSION` | none | native library version text |

All calculations use double precision. Arguments in the table are positional. The
[C header](../capi/include/ricemath_cubiceos.h) describes the underlying C functions;
every C name below has prefix `rm_cubiceos_`. There is no component database.

Units and range formats:

- `family`: integer 0 van der Waals, 1 SRK, 2 PR, 3 PR78. `phase`: integer 0 liquid,
  1 vapor, 2 stable (least residual Gibbs energy).
- `comp`: exactly three numeric cells, flattened row-major: tc (K), pc (Pa), omega
  (dimensionless). `comps`: consecutive component triples, at most 64 components.
- `mix`: numeric cells flattened row-major: family, component count n, then n triples
  tc/pc/omega, then interaction count, then interactions. Interaction count is 0 or
  n²; interactions are a row-major symmetric n by n matrix, diagonal zero, entries
  finite and less than 1. For one PR component with no interactions, a row could be
  `{2,1,190.564,4599200,0.01142,0}`. This is not the Office.js mixture format.
- `x`, `y`, `z`, `w`: dimensionless component amounts, finite and nonnegative with
  positive finite sum, normalized internally. `k`: positive finite dimensionless K
  ratios. Vectors have one entry per component. `shifts` and `c`: m³/mol.
- `t`: K; `p`: Pa; `v`: m³/mol; `tr`: T/Tc; `A`, `B`, `Z`, `V`, omega: dimensionless.
  Temperatures, pressures, tc and pc must be finite and positive; omega lies in [-1,3].
  Other scalar inputs must be finite. The alpha root factor must be positive.
  Fugacity/residual inputs need Z > B; pressure needs v > mixture b.

| Excel name | Arguments (units defined above) | C function | Result |
|---|---|---|---|
| `CUBICEOS.OMEGA_A` | family | `omega_a` | Dimensionless Ωa |
| `CUBICEOS.OMEGA_B` | family | `omega_b` | Dimensionless Ωb |
| `CUBICEOS.M_FACTOR` | family, omega | `m_factor` | Dimensionless m |
| `CUBICEOS.ALPHA` | family, omega, tr | `alpha` | Dimensionless alpha |
| `CUBICEOS.PURE_A` | family, comp, t | `pure_a` | a (Pa m⁶/mol²) |
| `CUBICEOS.PURE_DA_DT` | family, comp, t | `pure_da_dt` | da/dT (Pa m⁶/(mol² K)) |
| `CUBICEOS.PURE_B` | family, comp | `pure_b` | b (m³/mol) |
| `CUBICEOS.MIXTURE_PARAMS` | mix, x, t | `mixture_params` | a, b, da/dT (same units as pure parameters) |
| `CUBICEOS.MIXTURE_D2A_DT2` | mix, x, t | `mixture_d2a_dt2` | d²a/dT² (Pa m⁶/(mol² K²)) |
| `CUBICEOS.RACHFORD_RICE` | z, k | `rachford_rice` | Dimensionless V |
| `CUBICEOS.PHASE_COMPOSITIONS` | z, k, V | `phase_compositions` | All x, then all y |
| `CUBICEOS.RESIDUAL_ENTHALPY` | mix, x, t, p, Z | `residual_enthalpy` | J/mol |
| `CUBICEOS.RESIDUAL_ENTROPY` | mix, x, t, p, Z | `residual_entropy` | J/(mol K) |
| `CUBICEOS.RESIDUAL_GIBBS` | mix, x, t, p, Z | `residual_gibbs` | J/mol |
| `CUBICEOS.Z_ROOTS` | family, A, B | `z_roots` | Count, Z0, Z1, Z2 |
| `CUBICEOS.Z_PHASE` | family, A, B, phase | `z_phase` | Dimensionless Z |
| `CUBICEOS.PRESSURE` | mix, x, t, v | `pressure` | Pa |
| `CUBICEOS.TRANSLATED_VOLUME` | x, shifts, v | `translated_volume` | m³/mol |
| `CUBICEOS.LN_PHI_SHIFT` | c, t, p | `ln_phi_shift` | Dimensionless correction to ln φ |
| `CUBICEOS.WILSON_K` | comp, t, p | `wilson_k` | Dimensionless K |
| `CUBICEOS.WILSON_LN_K` | comp, t, p | `wilson_ln_k` | Dimensionless ln K |
| `CUBICEOS.WILSON_PRESSURE` | comp, t | `wilson_pressure` | Pa |
| `CUBICEOS.WILSON_BUBBLE_PRESSURE` | comps, x, t | `wilson_bubble_pressure` | Pa |
| `CUBICEOS.WILSON_DEW_PRESSURE` | comps, y, t | `wilson_dew_pressure` | Pa |
| `CUBICEOS.WILSON_BUBBLE_TEMPERATURE` | comps, x, p | `wilson_bubble_temperature` | K |
| `CUBICEOS.WILSON_DEW_TEMPERATURE` | comps, y, p | `wilson_dew_temperature` | K |
| `CUBICEOS.WILSON_VAPOR_FRACTION` | comps, z, t, p | `wilson_vapor_fraction` | Dimensionless V |
| `CUBICEOS.WILSON_FLASH` | comps, z, t, p | `wilson_flash` | V, all x, all y |
| `CUBICEOS.LN_PHI` | mix, x, t, p, Z | `ln_phi` | All dimensionless ln φᵢ |
| `CUBICEOS.TANGENT_PLANE_DISTANCE` | mix, z, w, t, p | `tangent_plane_distance` | Dimensionless distance |
| `CUBICEOS.STABILITY_TEST` | mix, z, t, p | `stability_test` | Distance tm, then trial w |
| `CUBICEOS.SATURATION_PRESSURE` | family, comp, t | `saturation_pressure` | Pa; t < tc |
| `CUBICEOS.SATURATION_Z` | family, comp, t | `saturation_z` | Liquid Z, vapor Z; t < tc |
| `CUBICEOS.SATURATION_TEMPERATURE` | family, comp, p | `saturation_temperature` | K; p < pc |
| `CUBICEOS.BUBBLE_PRESSURE` | mix, x, t | `bubble_pressure` | Pressure (Pa), then vapor y |
| `CUBICEOS.DEW_PRESSURE` | mix, y, t | `dew_pressure` | Pressure (Pa), then liquid x |
| `CUBICEOS.PT_FLASH` | mix, z, t, p | `pt_flash` | Phase, V, liquid Z, vapor Z, iterations, all x, all y |
| `CUBICEOS.ALPHA_DERIVS` | form, tc, t | `alpha_derivs` | alpha, d alpha/dT, d2 alpha/dT2 |
| `CUBICEOS.PURE_A_DERIVS` | pure, comp, t | `pure_a_derivs` | a, da/dT, d2a/dT2 |
| `CUBICEOS.PRESSURE_ALPHA` | pure, comp, t, v | `pressure_alpha` | Pressure in Pa |
| `CUBICEOS.Z_ALPHA` | pure, comp, t, p, phase | `z_alpha` | Z |
| `CUBICEOS.LN_PHI_ALPHA` | pure, comp, t, p, phase | `ln_phi_alpha` | ln phi, then Z |
| `CUBICEOS.MIXTURE_PRESSURE_ALPHA` | mix, forms, x, t, v | `mixture_pressure_alpha` | Pressure in Pa |
| `CUBICEOS.MIXTURE_Z_ALPHA` | mix, forms, x, t, p, phase | `mixture_z_alpha` | Z |
| `CUBICEOS.MIXTURE_LN_PHI_ALPHA` | mix, forms, x, t, p, phase | `mixture_ln_phi_alpha` | ln phi of each component, then Z |
| `CUBICEOS.GE_PARAMS` | head, k, xg, t, ge | `ge_params` | a, b |
| `CUBICEOS.GE_LN_PHI` | head, k, xg, t, p, phase, ge | `ge_ln_phi` | ln phi of each component |
| `CUBICEOS.KIJ_VALUE` | k, n, i, j, t | `kij_value` | kij = A + B t + C / t |
| `CUBICEOS.PT_FLASH_STABLE` | mix, z, t, p | `pt_flash_stable` | Same cells as PT_FLASH |
| `CUBICEOS.REDUCED` | a, b, t, p | `reduced` | A and B, dimensionless; a in Pa m^6/mol^2, b in m^3/mol |
| `CUBICEOS.PH_FLASH` | mix, z, cp, ref, p, h, t_min, t_max | `ph_flash` | T in K, phase, V, Z liquid, Z vapor, iterations, then x and y |
| `CUBICEOS.PS_FLASH` | mix, z, cp, ref, p, s, t_min, t_max | `ps_flash` | T in K, phase, V, Z liquid, Z vapor, iterations, then x and y |
| `CUBICEOS.CRITICAL_POINT` | mix, z | `critical_point` | T in K, P in Pa, V in m^3/mol |
| `CUBICEOS.CRITICAL_POINT_FROM` | mix, z, t_guess, v_guess | `critical_point_from` | T in K, P in Pa, V in m^3/mol |
| `CUBICEOS.PHASE_ENVELOPE` | mix, z, t | `phase_envelope` | 8 rows: T, P, Z liquid, Z vapor, then the incipient fractions |
| `CUBICEOS.PHASE_ENVELOPE_WITH_OPTIONS` | mix, z, t, branch, step, points | `phase_envelope_with_options` | One row for each point, as PHASE_ENVELOPE; branch 0 is bubble, 1 is dew |
| `CUBICEOS.FULL_PHASE_ENVELOPE` | mix, z, t, step, points | `full_phase_envelope` | Rows of both branches, then one last row with the eleven values (the others are #N/A) |

The seven energy and envelope functions use the same `mix` and `z` ranges as PT_FLASH. For PH_FLASH and
PS_FLASH, `cp` holds three ideal-gas Cp coefficients for each component and `ref` holds four reference
values for each component: T, P, enthalpy and entropy. They search T from `t_min` to `t_max`. The first
rows of an envelope are the start of the curve. An error is the usual Excel error: #NUM! for a bad
input, #VALUE! for another failure. The result of these functions is a block of cells: keep the cells below
and to the right of the formula empty.

Every multi-cell result is **one horizontal row**, including LN_PHI and SATURATION_Z.
Keep its destination cells empty; dynamic-array Excel spills these results. Z_ROOTS
returns ascending real roots > B, with zero in unused slots. PT_FLASH phase numbers
are 0 liquid, 1 vapor, 2 two-phase and 3 single (trivial); the C unknown sentinel is -1.
A trivial solution can have NaN V. Rachford-Rice and Wilson fractions are unconstrained
and may lie outside [0,1]. PT flash uses successive substitution without a stability
test and can fail near critical points. A negative stability distance means unstable.
Translation does not enforce positive translated volume. Model validity ranges are
not checked; see the [C guide](c-api.md) for the shared input rules.

## Errors

| Cell | Meaning |
|---|---|
| `#NUM!` | Invalid input or no finite/admissible value; also malformed, nonnumeric or oversized ranges and invalid enum numbers. |
| `#VALUE!` | No convergence or another C boundary error (including panic or unknown error). |

These are native Excel error values. The XLL does not attach the C error detail
struct or an Office.js hover message to the cell. Supply numeric cells in ranges;
text, blank and error cells are rejected rather than silently converted to numbers.

## Alpha, excess-Gibbs and kij functions

Each range is one row of numbers. All ranges hold plain numbers; a text cell gives `#VALUE!`.
An input that the library refuses gives `#NUM!`.

- `form` is `[code, f1, f2, f3]`. Code 0 is Redlich-Kwong 1949 (f1 to f3 unused), 1 is Twu (l, m, n) and 2 is Mathias-Copeman (c1, c2, c3).
- `pure` is `[family, code, f1, f2, f3]`; `comp` is `[Tc, Pc, omega]`. Family 0 to 3 is as for the other functions.
- `phase` is 0 liquid, 1 vapor or 2 stable. T is in K, P in Pa, V in m^3/mol.
- `forms` holds four numbers per component: `[code, f1, f2, f3]`. `x` holds the mole fractions.
- `head` is `[method, family, Tc, Pc, omega, ...]` with method 0, 1 or 2. `k` is ka, kb and kc joined; each is the n by n matrix of kij = A + B t + C / t. `xg` is x, then ln gamma.
- KIJ_VALUE: `k` is ka, kb and kc joined; n is the component count; i and j are the zero-based pair.
- The example outputs of these twelve functions are not available on this page yet.

## Uncertainty

Existing formulas do not change. A function with a name that ends in `_U` is a separate function
for a measured input. The same name cannot do both, because a cell holds one number.

Plain formula and `_U` formula, side by side. Here `comp` is the row `{190.564,4599200,0.01142}`
and `comp_sd` is a row of three standard deviations (tc in K, pc in Pa, omega):

```text
=CUBICEOS.SATURATION_PRESSURE(2, comp, 150)
=CUBICEOS.SATURATION_PRESSURE_U(2, comp, 150, comp_sd, 0.5)
```

The `_U` arguments are the inputs in the plain order, then one standard deviation for each real
input in the same order. A component has three standard deviations in one range. Choices
(`family`, `form`, `phase`) are exact and have no standard deviation. An empty standard deviation
cell counts as 0. The result has one row for each output, and each row has three cells: value,
std_dev and note. The note cell is empty, or it has the near_limit warning as text. An output that
is unavailable has `#N/A` in the first two cells and the reason in the note cell. A refused call
(bad input, a standard deviation that is negative, infinite or NaN) gives `#NUM!`; the XLL cannot
carry the reason text in an error cell, so see the [C header](../capi/include/ricemath_cubic_eos_uncertain.h)
for the reason. A single output that is unavailable gives `#N/A`. The value cell has the same bits
as the plain call. The tests compare the functions with `tests/data/uncertain_reference.tsv`.

| Excel name | Arguments | Result rows |
|---|---|---|
| `CUBICEOS.M_FACTOR_U` | family, omega, omega_sd | value, std_dev, note |
| `CUBICEOS.ALPHA_U` | family, omega, tr, omega_sd, tr_sd | value, std_dev, note |
| `CUBICEOS.PURE_A_U` | family, comp, t, comp_sd, t_sd | value, std_dev, note |
| `CUBICEOS.PURE_DA_DT_U` | family, comp, t, comp_sd, t_sd | value, std_dev, note |
| `CUBICEOS.PURE_B_U` | family, comp, comp_sd | value, std_dev, note |
| `CUBICEOS.WILSON_K_U` | comp, t, p, comp_sd, t_sd, p_sd | value, std_dev, note |
| `CUBICEOS.WILSON_LN_K_U` | comp, t, p, comp_sd, t_sd, p_sd | value, std_dev, note |
| `CUBICEOS.WILSON_PRESSURE_U` | comp, t, comp_sd, t_sd | value, std_dev, note |
| `CUBICEOS.LN_PHI_SHIFT_U` | c, t, p, c_sd, t_sd, p_sd | value, std_dev, note |
| `CUBICEOS.Z_ROOTS_U` | family, A, B, A_sd, B_sd | one row for each root |
| `CUBICEOS.Z_PHASE_U` | family, A, B, phase, A_sd, B_sd | value, std_dev, note |
| `CUBICEOS.ALPHA_DERIVS_U` | form, tc, t, tc_sd, t_sd | three rows: alpha, d/dT, d2/dT2 |
| `CUBICEOS.PURE_A_DERIVS_U` | family, form, comp, t, comp_sd, t_sd | three rows: a, da/dT, d2a/dT2 |
| `CUBICEOS.PRESSURE_ALPHA_U` | family, form, comp, t, v, comp_sd, t_sd, v_sd | value, std_dev, note |
| `CUBICEOS.Z_ALPHA_U` | family, form, comp, t, p, phase, comp_sd, t_sd, p_sd | value, std_dev, note |
| `CUBICEOS.LN_PHI_ALPHA_U` | family, form, comp, t, p, phase, comp_sd, t_sd, p_sd | two rows: ln phi, Z |
| `CUBICEOS.SATURATION_PRESSURE_U` | family, comp, t, comp_sd, t_sd | value, std_dev, note |
| `CUBICEOS.SATURATION_Z_U` | family, comp, t, comp_sd, t_sd | two rows: liquid, vapor |
| `CUBICEOS.SATURATION_TEMPERATURE_U` | family, comp, p, comp_sd, p_sd | value, std_dev (K), note |

A function that Excel does not have today has no `_U` function. The functions that take mixtures,
arrays or callbacks are not in scope; [docs/excel.md](excel.md) lists them.

## Example

The harness prints these results through exported UDFs from eos, volume and wilson,
plus an invalid alpha temperature ratio. Numbers use 12 significant digits (`%.12g`);
Excel formatting may show fewer. Here `comp` is the row `{190.564,4599200,0.01142}`,
illustrative component inputs, not a property database. Worksheet formulas use the
`CUBICEOS.` prefix, for example `=CUBICEOS.LN_PHI_SHIFT(1e-6,300,1e5)`; separators
depend on Excel locale.

<!-- expected output of the XLL harness example -->
```text
OMEGA_A(2) 0.457235528921
LN_PHI_SHIFT(1e-6,300,1e5) -4.00907850142e-05
WILSON_K(comp,300,1e6) 33.3902626872
ALPHA(2,0.01142,-1) #NUM!
```

## Validation and version

`=CUBICEOS.MIXTURE_CHECK(mix)` validates the same mixture range used by the calculation functions. It calls `rm_cubiceos_mixture_check`, returns numeric 0 on success, and returns a cell error for invalid ranges, component fields or interactions.

`=CUBICEOS.VERSION()` returns the native library version as text. It takes no arguments.

## Technical notes

### The declarations

[excel-xll/src/xll_abi.h](../excel-xll/src/xll_abi.h) contains our own interoperability
text based on facts from the public Excel C API reference, as recorded in
[PROVENANCE.md](../PROVENANCE.md). No Microsoft SDK file is in the tree or fetched by
the build. The declarations use the repository's MIT OR Apache-2.0 licence, not an
SDK licence or a copied SDK header. Compile-time size checks pin the x64 layout:
8-byte pointers, 2-byte XCHAR, 32-byte XLOPER12 and xltype at offset 24. The harness
also checks callback numbers and registrations against its host simulation.

The local build and
Wine harness are present; the harness simulates Excel callbacks and does not certify
installation in an actual Excel host.

The harness replays `tests/data/alpha.tsv` at 1e-9 and compares the other four with the C export bit for bit.

### Build

Run from the repository root. Prerequisites are mingw-w64 (`x86_64-w64-mingw32-gcc`),
the Rust `x86_64-pc-windows-gnu` target and Wine for the harness. Install tools outside
the checkout. The project command is:

```sh
nice -n 10 tools/gate.sh
```

The XLL steps build the static C library and link the add-in and harness. Output is
`target/xll/ricemath_cubiceos.xll`; the test executable is `target/xll/harness.exe`.
The gate obtains native libraries from Rust rather than hard-coding a platform list:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-cubic-eos-capi
NATIVE=$(nice -n 10 cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-cubic-eos-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/^note: native-static-libs: //p')
XLL_LIB=target/x86_64-pc-windows-gnu/release/libricemath_cubic_eos_capi.a
XLL_FLAGS='-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Werror -Icapi/include -Iexcel-xll/src'
mkdir -p target/xll
nice -n 10 x86_64-w64-mingw32-gcc $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_cubiceos.xll
nice -n 10 x86_64-w64-mingw32-gcc $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
```

There is no signing step or certificate placeholder in the build.

### Lint and tests

The gate's four XLL steps are `XLL: capi static library (windows-gnu)`, `XLL: cross build
with -Werror`, `XLL: clang-tidy and cppcheck`, and `XLL: UDF harness under wine`.
GCC uses the flags above. clang-tidy uses `excel-xll/.clang-tidy`, the mingw system
headers, `--target=x86_64-w64-mingw32 -std=c11` and both project include directories.
cppcheck uses `--platform=win64 --enable=warning,style,performance,portability
--error-exitcode=1 --inline-suppr --std=c11` and the same include directories.
Both inspect xll.c and harness.c, including the inline fixture replay and docs.h test code.
Exceptions use only `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`.

Run the harness after building, from the repository root:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-cubic-eos-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" \
  nice -n 10 wine target/xll/harness.exe target/xll/ricemath_cubiceos.xll target/xll/fixture_results.tsv tests/fixtures
```

The isolated Wine prefix is `target/xll/wine`; DLL overrides disable mscoree and mshtml.
The harness checks 76 registrations, numeric bits and invalid inputs, replays the f64
fixture results through exported UDFs, and checks this document's table and example.
It skips f32 fixture rows because the XLL uses f64. docs.h is included in the single
harness translation unit. A missing document, missing/duplicate function row or altered
example causes failure; the first differing example line is printed. Missing optional
tools print SKIPPED in the gate; full validation needs the prerequisites above.
A successful project gate ends with `GATE GREEN`.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cubic-eos/blob/main/LICENSE-APACHE), at your option.
