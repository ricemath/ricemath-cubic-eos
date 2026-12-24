/* C99 test of the measured exports: layouts, shared guarded types, a call and a failure. */
#include <stddef.h>
#include <stdio.h>
#include <math.h>
/* A second header defines the same guarded types. */
#ifndef RM_MEASURED_TYPES_DEFINED
#define RM_MEASURED_TYPES_DEFINED
typedef struct rm_measured { double value; double std_dev; } rm_measured;
typedef struct rm_measured_f32 { float value; float std_dev; } rm_measured_f32;
typedef struct rm_measured_out { double value; double std_dev; int32_t note; } rm_measured_out;
typedef struct rm_measured_out_f32 { float value; float std_dev; int32_t note; } rm_measured_out_f32;
#endif
#include "ricemath_cubic_eos_uncertain.h"

#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); return 1; } } while (0)

static int check_layouts(void) {
  CHECK(sizeof(rm_measured) == 2 * sizeof(double));
  CHECK(offsetof(rm_measured, std_dev) == sizeof(double));
  CHECK(offsetof(rm_measured_out, note) == 2 * sizeof(double));
  CHECK(sizeof(rm_measured_out) == 3 * sizeof(double));
  CHECK(sizeof(rm_measured_f32) == 2 * sizeof(float));
  CHECK(offsetof(rm_measured_out_f32, note) == 2 * sizeof(float));
  CHECK(sizeof(rm_measured_out_f32) == 3 * sizeof(float));
  CHECK(offsetof(rm_cubiceos_component_u, omega) == 4 * sizeof(double));
  return 0;
}

static int check_f64_call(void) {
  rm_measured_out out = { 123.0, 123.0, 77 };
  rm_cubiceos_error_detail d;
  rm_measured omega = { 0.2, 0.01 };
  rm_measured tr = { 0.9, 0.02 };
  double plain = 0.0;
  CHECK(rm_cubiceos_alpha_u(RM_CUBICEOS_FAMILY_PR, omega, tr, &out, &d) == 0);
  CHECK(out.note == 0 && out.std_dev > 0.0);
  CHECK(rm_cubiceos_alpha(RM_CUBICEOS_FAMILY_PR, 0.2, 0.9, &plain, NULL) == 0);
  CHECK(plain == out.value);
  return 0;
}

static int check_f64_failure(void) {
  rm_measured_out out = { 123.0, 123.0, 77 };
  rm_cubiceos_error_detail d;
  rm_measured omega = { 0.2, -1.0 };
  rm_measured tr = { 0.9, 0.02 };
  CHECK((rm_cubiceos_alpha_u(RM_CUBICEOS_FAMILY_PR, omega, tr, &out, &d) & 255) == RM_CUBICEOS_BAD_STD_DEV);
  CHECK(out.value == 123.0 && out.std_dev == 123.0 && out.note == 77);
  return 0;
}

static int check_f32_call(void) {
  rm_measured_out_f32 o32 = { 1.0f, 1.0f, 77 };
  rm_measured_f32 omega = { 0.2f, 0.0f };
  rm_measured_f32 tr = { 0.9f, 0.0f };
  CHECK(rm_cubiceos_alpha_f32_u(RM_CUBICEOS_FAMILY_PR, omega, tr, &o32, NULL) == 0);
  CHECK(o32.std_dev == 0.0f && o32.note == 0);
  return 0;
}

int main(void) {
  if (check_layouts() != 0) { return 1; }
  if (check_f64_call() != 0) { return 1; }
  if (check_f64_failure() != 0) { return 1; }
  if (check_f32_call() != 0) { return 1; }
  puts("measured: ok");
  return 0;
}
