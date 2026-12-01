# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm) and `Error` with the input checks.
- `eos`: the families (van der Waals, SRK, PR, PR78), `Component`, `Phase`, `Reduced` with the stable
  logarithm terms, `omega_a`, `omega_b`, `m_factor`, `alpha`, `pure_a`, `pure_da_dt`, `pure_b`.
- `mixing`: `Mixture` (checked components and `kij`), `MixParams`, `mixture_params`.
- Unit tests and the replay of every fixture row of the seed functions (f64 and f32).
- Stub modules and specs for the other 15 functions; fixtures for all of them with an mpmath oracle, a
  second mpmath route and numpy/scipy values; fixture and spec checks in the gate.
