/* Uncertainty propagation exports. Includes the unchanged plain header. */
#ifndef RICEMATH_CUBIC_EOS_UNCERTAIN_H
#define RICEMATH_CUBIC_EOS_UNCERTAIN_H
#include "ricemath_cubiceos.h"
#ifdef __cplusplus
extern "C" {
#endif
/*
 * Each _propagate call takes the non-real arguments of the plain call first (family, form, f1, f2, f3, phase, in plain order),
 * then value and std_dev (all real inputs in plain order), corr (row-major n*n, or NULL),
 * out_value and out_std_dev (one per output), out_grad (row-major, outputs * inputs, or
 * NULL), out_note and detail (may be NULL). Outputs are written only on code 0.
 * Extra error kinds: 7 bad_std_dev, 8 bad_correlation, 9 unavailable.
 * Notes: 0 normal, else kind + 256 * (zero-based input position + 1);
 * kind 1 near_limit, kind 2 unavailable.
 * Outputs per call: 3 for z_roots (NaN and kind 2 beyond the root count), alpha_derivs and
 * pure_a_derivs; 2 for z_roots-free pairs ln_phi_alpha (ln_phi, z) and saturation_z (liquid,
 * vapor); else 1. An unavailable output has NaN value and std_dev; code 0 if any is valid.
 */
#define RM_CUBICEOS_BAD_STD_DEV 7
#define RM_CUBICEOS_BAD_CORRELATION 8
#define RM_CUBICEOS_UNAVAILABLE 9
#define RM_CUBICEOS_NOTE_NEAR_LIMIT 1
#define RM_CUBICEOS_NOTE_UNAVAILABLE 2
int32_t rm_cubiceos_m_factor_propagate(int32_t family, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_m_factor_propagate_f32(int32_t family, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_alpha_propagate(int32_t family, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_alpha_propagate_f32(int32_t family, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_pure_a_propagate(int32_t family, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_pure_a_propagate_f32(int32_t family, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_pure_da_dt_propagate(int32_t family, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_pure_da_dt_propagate_f32(int32_t family, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_pure_b_propagate(int32_t family, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_pure_b_propagate_f32(int32_t family, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_wilson_k_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_wilson_k_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_wilson_ln_k_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_wilson_ln_k_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_wilson_pressure_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_wilson_pressure_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_ln_phi_shift_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_ln_phi_shift_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_z_roots_propagate(int32_t family, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_z_roots_propagate_f32(int32_t family, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_z_phase_propagate(int32_t family, int32_t phase, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_z_phase_propagate_f32(int32_t family, int32_t phase, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_alpha_derivs_propagate(int32_t form, double f1, double f2, double f3, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_alpha_derivs_propagate_f32(int32_t form, float f1, float f2, float f3, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_pure_a_derivs_propagate(int32_t family, int32_t form, double f1, double f2, double f3, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_pure_a_derivs_propagate_f32(int32_t family, int32_t form, float f1, float f2, float f3, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_pressure_alpha_propagate(int32_t family, int32_t form, double f1, double f2, double f3, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_pressure_alpha_propagate_f32(int32_t family, int32_t form, float f1, float f2, float f3, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_z_alpha_propagate(int32_t family, int32_t form, double f1, double f2, double f3, int32_t phase, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_z_alpha_propagate_f32(int32_t family, int32_t form, float f1, float f2, float f3, int32_t phase, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_ln_phi_alpha_propagate(int32_t family, int32_t form, double f1, double f2, double f3, int32_t phase, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_ln_phi_alpha_propagate_f32(int32_t family, int32_t form, float f1, float f2, float f3, int32_t phase, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_saturation_pressure_propagate(int32_t family, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_saturation_pressure_propagate_f32(int32_t family, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_saturation_z_propagate(int32_t family, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_saturation_z_propagate_f32(int32_t family, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_saturation_temperature_propagate(int32_t family, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, double *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
int32_t rm_cubiceos_saturation_temperature_propagate_f32(int32_t family, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, float *out_grad, int32_t *out_note, rm_cubiceos_error_detail *detail);
const char *rm_cubiceos_note_text(int32_t note);
#ifdef __cplusplus
}
#endif
#endif
