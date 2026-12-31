<!-- C number form coverage: generated -->
| Function | Forms absent in C | Reason |
| --- | --- | --- |
| `pure_a_derivs` | ratio, i64 | The present binding uses input arrays or structures; their storage keeps its native type without library allocation. |
| `pressure_alpha` | ratio, i64 | The present binding uses input arrays or structures; their storage keeps its native type without library allocation. |
| `z_alpha` | ratio, i64 | The present binding uses input arrays or structures; their storage keeps its native type without library allocation. |
| `ln_phi_alpha` | ratio, i64 | The present binding uses input arrays or structures; their storage keeps its native type without library allocation. |
| `mixture_pressure_alpha` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `mixture_z_alpha` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `mixture_ln_phi_alpha` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `m_factor_batch` | f32, ratio, i64 | The present C binding has no plain entry point for this Rust function. |
| `alpha_batch` | f32, ratio, i64 | The present C binding has no plain entry point for this Rust function. |
| `ln_phi_shift_batch` | f32, ratio, i64 | The present C binding has no plain entry point for this Rust function. |
| `phase_envelope` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `phase_envelope_with_options` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `critical_point` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `critical_point_from` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `full_phase_envelope` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `omega_a` | ratio, i64 | ratio: no real parameter; uncertain: family selects a fixed model constant |
| `omega_b` | ratio, i64 | ratio: no real parameter; uncertain: family selects a fixed model constant |
| `pure_a` | ratio, i64 | The present binding uses input arrays or structures; their storage keeps its native type without library allocation. |
| `pure_da_dt` | ratio, i64 | The present binding uses input arrays or structures; their storage keeps its native type without library allocation. |
| `pure_b` | ratio, i64 | ratio: no scalar real parameter; component data keep their native type |
| `pt_flash` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `ph_flash` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `ps_flash` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `pt_flash_stable` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `ln_phi` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `tangent_plane_distance` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `stability_test` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `saturation_pressure` | ratio, i64 | ratio: generated module imports Component and Family from unavailable parent names |
| `saturation_z` | ratio, i64 | ratio: generated module imports Component and Family from unavailable parent names |
| `saturation_temperature` | ratio, i64 | ratio: generated module imports Component and Family from unavailable parent names |
| `bubble_pressure` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `dew_pressure` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `mixture_params` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `mixture_d2a_dt2` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `vdw_asym_params` | f32, ratio, i64 | The present C binding has no plain entry point for this Rust function. |
| `huron_vidal_params` | f32, ratio, i64 | The present C binding has no plain entry point for this Rust function. |
| `wong_sandler_params` | f32, ratio, i64 | The present C binding has no plain entry point for this Rust function. |
| `ln_phi_ge` | f32, ratio, i64 | The present C binding has no plain entry point for this Rust function. |
| `rachford_rice` | ratio, i64 | The present binding uses input arrays or structures; their storage keeps its native type without library allocation. |
| `phase_compositions` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `residual_enthalpy` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `residual_entropy` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `residual_gibbs` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `z_phase` | ratio, i64 | ratio: generated signature uses Phase without importing it |
| `pressure` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `translated_volume` | ratio, i64 | The present binding uses input arrays or structures; their storage keeps its native type without library allocation. |
| `wilson_k` | ratio, i64 | The present binding uses input arrays or structures; their storage keeps its native type without library allocation. |
| `wilson_ln_k` | ratio, i64 | The present binding uses input arrays or structures; their storage keeps its native type without library allocation. |
| `wilson_pressure` | ratio, i64 | The present binding uses input arrays or structures; their storage keeps its native type without library allocation. |
| `wilson_bubble_pressure` | ratio, i64 | The present binding uses input arrays or structures; their storage keeps its native type without library allocation. |
| `wilson_dew_pressure` | ratio, i64 | The present binding uses input arrays or structures; their storage keeps its native type without library allocation. |
| `wilson_bubble_temperature` | ratio, i64 | The present binding uses input arrays or structures; their storage keeps its native type without library allocation. |
| `wilson_dew_temperature` | ratio, i64 | The present binding uses input arrays or structures; their storage keeps its native type without library allocation. |
| `wilson_vapor_fraction` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
| `wilson_flash` | ratio, i64 | uncertain: to do; ratio: generated tests leave unused mutable f32 scratch arrays and fail warnings-as-errors |
