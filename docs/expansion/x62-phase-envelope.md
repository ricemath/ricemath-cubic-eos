# Phase envelope: Rust regular branch segments

Implemented: a caller-buffer Newton continuation solver for a finite segment of
one bubble or dew branch at fixed feed composition. It chooses the largest
log-coordinate tangent component as the continuation variable. No allocation,
new dependency, physical fit, external text, or language binding is used.

```rust
pub fn phase_envelope<T: Float>(
    mix: &Mixture<'_, T>, z: &[T], t: T, work: &mut [T],
    out: &mut [EnvelopePoint<T>], incipient: &mut [T],
) -> Result<EnvelopeSummary, EnvelopeError>
pub fn phase_envelope_with_options<T: Float>(
    mix: &Mixture<'_, T>, z: &[T], t: T, options: EnvelopeOptions<T>,
    work: &mut [T], out: &mut [EnvelopePoint<T>], incipient: &mut [T],
) -> Result<EnvelopeSummary, EnvelopeError>
```

Both functions are in `ricemath_cubic_eos::envelope`. Plain form requests
`out.len()` bubble points with positive log-coordinate step 1/32. Options select
`branch: EnvelopeBranch::{Bubble,Dew}`, signed `step` (nonzero, absolute value
at most one), and positive `points`. Positive step initially raises T; negative
step initially lowers T. Subsequent orientation follows the preceding tangent.
The continuation step is halved when correction fails and stays at that size.

T is K and P is Pa. Feed amounts are normalized. Scratch length is
`(n+2)^2 + 8*(n+2) + 7*n`. `EnvelopePoint<T>` has fields `t`, `p`, `z_liquid`,
`z_vapor`. Normalized incipient compositions occupy n consecutive entries per
point in `incipient`; the fixed phase is the normalized feed. Buffer tails are
untouched. `EnvelopeSummary` gives `written`, `max_temperature`, `max_pressure`;
the latter two are indices of maxima among the returned samples, first on ties.
`EnvelopeError { error: Error, written: usize }` preserves the number of fully
written points and compositions on capacity or numerical failure. An empty
buffer returns capacity failure before attempting a seed.

Left out of this implementation:

- Locating and marking the mixture critical point, crossing it, and joining the
  two branches. Equal-composition fugacity equality has a trivial solution and
  a singular Jacobian at criticality; merely observing K near one cannot prove
  a critical point. A separate critical-condition solver and independent
  high-precision validation are needed. A collapsed equal-phase solution fails.
- Locating and marking the global highest T and P of a complete envelope.
  Sampled maxima are provided, but a finite segment does not establish global
  extrema. Completion requires joining the branches and solving the stationary
  tangent conditions rather than labeling an endpoint or sample as a global maximum.
- Automatic domain endpoints and stability certification. The caller supplies
  a seed temperature and count; phase boundaries that defeat regular Newton
  continuation report an error and the valid prefix.

These omissions keep this bounded implementation independently testable; no
critical or global-maximum claim is made by the API. Other-language tasks must
retain those limits when wrapping these signatures. Existing APIs and reference
files are unchanged. The new independent generator is
`tools/oracle/gen_envelope.py`, using mpmath equations and scipy checks without
calling Rust. Citation: local parameter Newton continuation, `read: none`,
`locator: missing`; derivation and numerical controls are in the module doc.
