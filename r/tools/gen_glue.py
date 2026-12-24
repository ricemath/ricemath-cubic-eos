"""Text of the measured-path glue that r/tools/gen_wrappers.py writes into r/src/wrappers.c."""

PRELUDE = r"""#include "support.h"
#include "ricemath_cubic_eos_uncertain.h"

typedef int32_t (*prop_fn)(const double *, const double *, const double *, const double *,
                           double *, double *, double *, int32_t *, rm_cubiceos_error_detail *);
typedef struct {
  const char *name;
  int exact;
  prop_fn fn;
} prop_entry;
"""

GLUE = r"""static const prop_entry *find_entry(const char *name) {
  const prop_entry *e;
  for (e = prop_table; e->name != NULL; e++) {
    if (strcmp(e->name, name) == 0) {
      return e;
    }
  }
  Rf_error("no uncertain form for '%s'", name);
  return NULL;
}

/* The measured path: call the C _propagate form; return list(value, grad, note) or a failure. */
SEXP rm_r_propagate(SEXP a_name, SEXP a_exact, SEXP a_value, SEXP a_std, SEXP a_corr,
                    SEXP a_nout) {
  const prop_entry *e = find_entry(CHAR(STRING_ELT(a_name, 0)));
  size_t n, m, ne, k, ln;
  const double *value = get_vec(a_value, "value", &n);
  const double *std = get_vec(a_std, "std_dev", &ln);
  const double *corr = NULL;
  const double *ex = get_vec(a_exact, "exact", &ne);
  int32_t rc;
  double *ov, *os, *og;
  int32_t *note;
  rm_cubiceos_error_detail detail;
  SEXP res, sv, sg, sn;
  if (ln != n || ne != (size_t)e->exact) {
    Rf_error("internal: argument counts differ");
  }
  if (a_corr != R_NilValue) {
    size_t cn;
    corr = get_vec(a_corr, "corr", &cn);
    if (cn != n * n) {
      Rf_error("internal: correlation size");
    }
  }
  m = (size_t)asInteger(a_nout);
  ov = (double *)R_alloc(m + 1, sizeof(double));
  os = (double *)R_alloc(m + 1, sizeof(double));
  og = (double *)R_alloc(m * n + 1, sizeof(double));
  note = (int32_t *)R_alloc(m + 1, sizeof(int32_t));
  memset(&detail, 0, sizeof detail);
  rc = e->fn(ex, value, std, corr, ov, os, og, note, &detail);
  if (rc != 0) {
    return failure(rc, &detail);
  }
  res = PROTECT(allocVector(VECSXP, 3));
  sv = PROTECT(vec_out(ov, m));
  sg = PROTECT(vec_out(og, m * n));
  sn = PROTECT(allocVector(INTSXP, (R_xlen_t)m));
  for (k = 0; k < m; k++) {
    INTEGER(sn)[k] = note[k];
  }
  SET_VECTOR_ELT(res, 0, sv);
  SET_VECTOR_ELT(res, 1, sg);
  SET_VECTOR_ELT(res, 2, sn);
  UNPROTECT(4);
  return res;
}

SEXP rm_r_note_text(SEXP a_note) {
  const char *text = rm_cubiceos_note_text(asInteger(a_note));
  return mkString(text == NULL ? "unavailable" : text);
}
"""
