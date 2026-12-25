/* Helpers of the R wrappers: copy R values into C arrays and turn a C status into a result. */
#ifndef CUBICEOS_R_SUPPORT_H
#define CUBICEOS_R_SUPPORT_H
#include <math.h>
#include <string.h>
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include "ricemath_cubiceos.h"

typedef struct {
  rm_cubiceos_mixture m;
} mixture_t;

static SEXP list_item(SEXP list, const char *name) {
  SEXP names;
  R_xlen_t i;
  if (TYPEOF(list) != VECSXP) {
    Rf_error("a list with the item '%s' is needed", name);
  }
  names = getAttrib(list, R_NamesSymbol);
  if (names == R_NilValue) {
    Rf_error("the list has no names; the item '%s' is needed", name);
  }
  for (i = 0; i < XLENGTH(list); i++) {
    if (strcmp(CHAR(STRING_ELT(names, i)), name) == 0) {
      return VECTOR_ELT(list, i);
    }
  }
  return R_NilValue;
}

static int is_number(SEXP x) {
  return TYPEOF(x) == REALSXP || TYPEOF(x) == INTSXP || TYPEOF(x) == LGLSXP;
}

static double *copy_numbers(SEXP x, const char *name, size_t *len) {
  size_t n, i;
  double *out;
  if (!is_number(x)) {
    Rf_error("'%s' must be a numeric vector", name);
  }
  n = (size_t)XLENGTH(x);
  out = (double *)R_alloc(n + 1, sizeof(double));
  for (i = 0; i < n; i++) {
    if (TYPEOF(x) == REALSXP) {
      out[i] = REAL(x)[i];
    } else {
      int v = TYPEOF(x) == INTSXP ? INTEGER(x)[i] : LOGICAL(x)[i];
      out[i] = v == NA_INTEGER ? NA_REAL : (double)v;
    }
  }
  *len = n;
  return out;
}

static const double *get_vec(SEXP x, const char *name, size_t *len) {
  return copy_numbers(x, name, len);
}

static double get_real(SEXP x, const char *name) {
  size_t n;
  const double *v = copy_numbers(x, name, &n);
  if (n != 1) {
    Rf_error("'%s' must be one number", name);
  }
  return v[0];
}

static int32_t get_int(SEXP x, const char *name) {
  double v = get_real(x, name);
  if (!(v >= -2147483648.0 && v <= 2147483647.0) || v != floor(v)) {
    Rf_error("'%s' must be a whole number that fits 32 bits", name);
  }
  return (int32_t)v;
}

static size_t get_size(SEXP x, const char *name) {
  double v = get_real(x, name);
  if (!(v >= 0.0 && v <= 2147483647.0) || v != floor(v)) {
    Rf_error("'%s' must be a whole number from 0", name);
  }
  return (size_t)v;
}

/* comps: a list with the vectors tc, pc and omega of one length. */
static const rm_cubiceos_component *get_comps(SEXP x, size_t *len) {
  size_t n, np, no, i;
  const double *tc = copy_numbers(list_item(x, "tc"), "tc", &n);
  const double *pc = copy_numbers(list_item(x, "pc"), "pc", &np);
  const double *om = copy_numbers(list_item(x, "omega"), "omega", &no);
  rm_cubiceos_component *out;
  if (np != n || no != n) {
    Rf_error("tc, pc and omega must have the same length");
  }
  out = (rm_cubiceos_component *)R_alloc(n + 1, sizeof(rm_cubiceos_component));
  for (i = 0; i < n; i++) {
    out[i].tc = tc[i];
    out[i].pc = pc[i];
    out[i].omega = om[i];
  }
  *len = n;
  return out;
}

/* mixture: a list with family, tc, pc, omega and kij (a row-major vector, or NULL). */
static mixture_t get_mixture(SEXP x) {
  mixture_t out;
  SEXP kij = list_item(x, "kij");
  size_t kn = 0;
  out.m.comps = get_comps(x, &out.m.comps_len);
  out.m.family = get_int(list_item(x, "family"), "family");
  out.m.kij = NULL;
  if (kij != R_NilValue) {
    out.m.kij = copy_numbers(kij, "kij", &kn);
    if (kn == 0) {
      out.m.kij = NULL;
    }
  }
  out.m.kij_len = kn;
  return out;
}

static rm_cubiceos_mix_params get_params(SEXP x) {
  rm_cubiceos_mix_params p;
  p.a = get_real(list_item(x, "a"), "a");
  p.b = get_real(list_item(x, "b"), "b");
  p.da_dt = get_real(list_item(x, "da_dt"), "da_dt");
  return p;
}

static SEXP vec_out(const double *v, size_t n) {
  SEXP out = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
  if (n > 0) {
    memcpy(REAL(out), v, n * sizeof(double));
  }
  UNPROTECT(1);
  return out;
}

/* An integer result is a failure: the status, with the field and the reason as attributes. */
static SEXP failure(int32_t rc, const rm_cubiceos_error_detail *d) {
  SEXP out = PROTECT(ScalarInteger(rc));
  char field[sizeof d->field + 1];
  char reason[sizeof d->reason + 1];
  memcpy(field, d->field, sizeof d->field);
  memcpy(reason, d->reason, sizeof d->reason);
  field[sizeof d->field] = '\0';
  reason[sizeof d->reason] = '\0';
  setAttrib(out, install("field"), mkString(field));
  setAttrib(out, install("reason"), mkString(reason));
  UNPROTECT(1);
  return out;
}
#endif
