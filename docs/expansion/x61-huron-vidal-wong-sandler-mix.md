# X61: Huron-Vidal / Wong-Sandler mixing, asymmetric or T-dependent kij, volume-shift correlations

Status on 2026-12-16: **left out**. Nothing is built. No other file is changed.

## Search

- `src/mixing.rs` has the van der Waals one-fluid rule with a geometric mean and a symmetric constant `kij`
  (`Mixture::new` checks that `kij[i][j] == kij[j][i]`). A name search for `huron`, `vidal`, `wong`, `sandler`,
  `excess`, `activity`, `nrtl`, `uniquac` finds nothing in `src/`.
- `src/volume.rs` has `translated_volume`, which applies caller-supplied constant Peneloux shifts `c_i`. It has no
  correlation for `c_i` and no temperature-dependent shift.

## Function list

| Function | State | Reason |
|---|---|---|
| Huron-Vidal mixing (HV) | left out | Recorded decision (1); reasons (2), (3), (4). |
| Wong-Sandler mixing (WS) | left out | Recorded decision (1); reasons (2), (3), (4). |
| Asymmetric `kij` | left out | Recorded decision (1); reason (5). |
| Temperature-dependent `kij` | left out | Recorded decision (1); reason (5). |
| Volume-shift correlations | left out | Recorded decision (2 in PLAN, item 3); reasons (2), (3), (6). |

## Reasons

1. `PLAN.md`, "Scope cuts", item 4: "No asymmetric or temperature-dependent `kij`, no excess-Gibbs (Huron-Vidal,
   Wong-Sandler) rules: they need activity models (THERMO-7)." The crate has no activity model.
2. `PLAN.md`, "Scope cuts", item 3: "No correlation for `c_i` (that needs data, THERMO-5) and no temperature-dependent shift."
3. `AGENTS.md` section 2: a row may not change `tests/fixtures/`, `tools/` or `tests/common/`. `tools/oracle` has no
   case for these methods, so independent reference values cannot be made here. Hand-typed values break the fixture rule.
4. `AGENTS.md` section 4 and `PROVENANCE.md`: no paper was read, and the task is offline, so no equation can be cited as read.
5. `AGENTS.md` section 3: a row edits only its own module. Asymmetric or T-dependent `kij` changes the `Mixture`
   type and the fixed contract in `spec/mixing.yaml`. That needs an owner decision.
6. `AGENTS.md` section 1, item 3: a volume-shift correlation needs component data tables, which the crate must not hold.

## What the owner must decide to start the work

- Lift scope cuts 3 and 4 in `PLAN.md` and add an activity-model row (THERMO-7).
- Allow `tools/oracle` to make reference cases for each method, and supply the source papers with a `PROVENANCE.md` row.
- Choose between new functions with a method abbreviation in the name (`_hv`, `_ws`) and a change of `Mixture`.

C ABI (`capi/`) and wasm/JavaScript/TypeScript (`wasm/`) exports, checked 2026-12-16: nothing is listed as built, so no export is added.

Go port (`go/`), checked 2026-12-16: nothing is listed as built in the function list above, so no Go function is added.
Python (ctypes and pyo3) support, checked 2026-12-16: nothing is listed as built, so no Python binding is added.
Ada and Perl support, checked 2026-12-16: nothing is listed as built in the function list above, so no Ada function and no Perl binding is added.
MATLAB/Octave and Excel (Office.js and XLL) support, checked 2026-12-16: nothing is listed as built in the function list above, so no MATLAB, Octave or Excel function is added.

## Update 2026-12-22: built in Rust (`src/mixing_ge.rs`, spec `spec/mixing_ge.yaml`)

The owner lifted scope cuts 3 and 4 for this item. New names only; `Mixture` is unchanged. Signatures (for later language tasks):

- `KijModel::new(n: usize, a: &[T], b: &[T], c: &[T]) -> Result<KijModel<T>, Error>`; `KijModel::value(&self, i: usize, j: usize, t: T) -> T` (k_ij = A + B t + C / t)
- `MixtureGe::new(family: Family, comps: &[Component<T>], kij: KijModel<T>) -> Result<MixtureGe<T>, Error>`; `count`, `family`
- `vdw_asym_params(mix, x, t, work) -> Result<GeParams<T>, Error>`
- `huron_vidal_params(mix, x, t, ge, ln_gamma, work) -> Result<GeParams<T>, Error>`
- `wong_sandler_params(mix, x, t, ge, ln_gamma, work) -> Result<GeParams<T>, Error>`
- `ln_phi_ge(mix, params, t, p, z, work, out) -> Result<(), Error>`; `GE_WORK = 4`; `GeParams { a, b }` with `reduced(t, p)`

Left out: the volume-shift correlation (its constants need a document, and the crate holds no data table); activity models themselves (the caller gives gE and ln gamma); the C ABI, wasm and other language ports (later tasks). Derivations are in the module doc; the citation is `read: none`, `locator: missing`.

## Native ports update

Go now provides all alpha and mixing functions listed for this item, with
float32 and float64 reference replay and checked user examples. Ada, WebAssembly
and the Excel add-in remain pending in the native-ports task.
