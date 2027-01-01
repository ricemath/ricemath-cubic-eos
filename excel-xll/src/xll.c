#include <stddef.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdint.h>
#include "xll_abi.h"
#include "ricemath_cubiceos.h"
#include "ricemath_cubic_eos_uncertain.h"
#include <float.h>
#include <math.h>
#include <stdio.h>
#include <string.h>

static MdCallBack12Fn callback;
static int excel12v(int fn, XLOPER12 *out, int count, XLOPER12 **args) {
    return callback(fn, count, args, out);
}
static _Thread_local XLOPER12 result;
static XLOPER12 *finish(int32_t code, double value) {
    int32_t kind = rm_cubiceos_error_kind(code);
    result.xltype = code == 0 ? xltypeNum : xltypeErr;
    if (code == 0) { result.val.num = value; }
    else if (kind == RM_CUBICEOS_UNAVAILABLE) { result.val.err = xlerrNA; }
    else {
        int bad = kind == RM_CUBICEOS_INVALID_INPUT || kind == RM_CUBICEOS_NO_VALUE || kind == RM_CUBICEOS_BAD_STD_DEV || kind == RM_CUBICEOS_BAD_CORRELATION;
        result.val.err = bad ? xlerrNum : xlerrValue;
    }
    return &result;
}

#define CAP 4355
/* A component is [Tc, Pc, omega]. Mixture ranges contain family, count,
 * component triples, interaction count, then interactions. Component-list
 * ranges contain triples only. All ranges are flattened in row order. */
typedef struct { double v[CAP]; size_t n; } Range;
/* lenient: an empty cell (missing, nil or empty text) reads as 0; used for standard deviations. */
static int blank(const XLOPER12 *cell) {
    unsigned type = cell->xltype & 0xfffU;
    return type == xltypeMissing || type == xltypeNil || (type == xltypeStr && cell->val.str != NULL && cell->val.str[0] == 0);
}
static int fetch(const XLOPER12 *input, double *out, size_t cap, size_t *count, int lenient) {
    if (input == NULL) { return 0; }
    if (lenient && blank(input)) { out[0] = 0.0; *count = 1; return 1; }
    if (lenient && (input->xltype & 0xfffU) == xltypeNum) { out[0] = input->val.num; *count = 1; return 1; }
    XLOPER12 coerced = {0}; XLOPER12 target = {.val.num = xltypeMulti, .xltype = xltypeNum};
    XLOPER12 copy = *input; XLOPER12 *args[] = {&copy, &target};
    if (excel12v(xlCoerce, &coerced, 2, args) != xlretSuccess) { return 0; }
    int ok = coerced.xltype == xltypeMulti && coerced.val.array.rows > 0 && coerced.val.array.columns > 0;
    size_t n = ok ? (size_t)coerced.val.array.rows * (size_t)coerced.val.array.columns : 0;
    ok = ok && n <= cap && coerced.val.array.lparray != NULL;
    for (size_t i = 0; ok && i < n; ++i) {
        const XLOPER12 *cell = &coerced.val.array.lparray[i];
        ok = cell->xltype == xltypeNum || (lenient && blank(cell));
        if (ok) { out[i] = cell->xltype == xltypeNum ? cell->val.num : 0.0; }
    }
    *count = n; XLOPER12 *ptr = &coerced;
    if (excel12v(xlFree, NULL, 1, &ptr) != xlretSuccess) { ok = 0; }
    return ok;
}
static int range(const XLOPER12 *input, Range *out) { return fetch(input, out->v, CAP, &out->n, 0); }
static int integer(double value, int32_t max, int32_t *out) {
    if (!(value >= 0.0 && value <= (double)max) || floor(value) != value) { return 0; }
    *out = (int32_t)value; return 1;
}
static int components(const double *v, size_t n, rm_cubiceos_component *out) {
    if (n == 0 || n % 3 != 0 || n / 3 > RM_CUBICEOS_MAX_COMPONENTS) { return 0; }
    for (size_t i = 0; i < n / 3; ++i) { out[i] = (rm_cubiceos_component){v[3*i], v[3*i+1], v[3*i+2]}; }
    return 1;
}
static int mixture(const Range *q, rm_cubiceos_mixture *mix, rm_cubiceos_component *comps) {
    int32_t n = 0; int32_t k = 0;
    if (q->n < 3 || !integer(q->v[0], 3, &mix->family) || !integer(q->v[1], 64, &n)) { return 0; }
    size_t offset = 2 + 3 * (size_t)n;
    if (offset >= q->n || !integer(q->v[offset], 4096, &k) || q->n != offset + 1 + (size_t)k) { return 0; }
    if (!components(q->v + 2, 3 * (size_t)n, comps)) { return 0; }
    mix->comps = comps; mix->comps_len = (size_t)n;
    mix->kij = q->v + offset + 1; mix->kij_len = (size_t)k; return 1;
}
static XLOPER12 *output(int32_t code, const double *v, size_t n) {
    static _Thread_local XLOPER12 cells[197];
    if (code != 0 || n == 1) { return finish(code, v[0]); }
    for (size_t i = 0; i < n; ++i) { cells[i] = (XLOPER12){.val.num = v[i], .xltype = xltypeNum}; }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)n; return &result;
}
static int mixed_id(unsigned id) { return id == 7 || id == 8 || (id >= 11 && id <= 13) || id == 16 || (id >= 28 && id <= 30) || id >= 34; }
static int component_id(unsigned id) { return (id >= 4 && id <= 6) || (id >= 19 && id <= 27) || (id >= 31 && id <= 33); }
static int family_id(unsigned id) { return id <= 6 || id == 14 || id == 15 || (id >= 31 && id <= 33); }
static int optional_range(const XLOPER12 *input, Range *out) { return input == NULL || range(input, out); }
static int prepare(unsigned id, const Range *q, rm_cubiceos_mixture *mix, rm_cubiceos_component *comps) {
    if (mixed_id(id)) { return mixture(q,mix,comps); }
    if (component_id(id)) { return components(q->v,q->n,comps) && ((id >= 22 && id <= 27) || q->n == 3); }
    return q->n <= 64;
}
/* Alpha-form, excess-Gibbs and kij functions. A form range is [form, f1, f2, f3]; a pure
 * range is [family, form, f1, f2, f3]. Mixture forms use four values per component. */
static int pure_inputs(const Range *q, const Range *r, int32_t *family, int32_t *form, rm_cubiceos_component *comps) {
    return q->n == 5 && r->n == 3 && integer(q->v[0], 3, family) && integer(q->v[1], 2, form) && components(r->v, r->n, comps);
}
static XLOPER12 *pure_alpha(unsigned id, const double *a4, const Range *q, const Range *r) {
    rm_cubiceos_component comps[64] = {{0}}; int32_t family = 0; int32_t form = 0; int32_t phase = 0;
    double v[4] = {0}; size_t n = 1; int32_t code = RM_CUBICEOS_UNKNOWN_ERROR;
    if (!pure_inputs(q, r, &family, &form, comps)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    const double *f = q->v + 2;
    if ((id == 40 || id == 41) && !integer(a4[2], 2, &phase)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    if (id == 38) { code = rm_cubiceos_pure_a_derivs(family, form, f[0], f[1], f[2], comps, a4[0], v, NULL); n = 3; }
    if (id == 39) { code = rm_cubiceos_pressure_alpha(family, form, f[0], f[1], f[2], comps, a4[0], a4[1], v, NULL); }
    if (id == 40) { code = rm_cubiceos_z_alpha(family, form, f[0], f[1], f[2], comps, a4[0], a4[1], phase, v, NULL); }
    if (id == 41) { code = rm_cubiceos_ln_phi_alpha(family, form, f[0], f[1], f[2], comps, a4[0], a4[1], phase, v, NULL); n = 2; }
    return output(code, v, n);
}
static XLOPER12 *mixture_alpha(unsigned id, const double *a4, const Range *q, const Range *r, const Range *s) {
    rm_cubiceos_component comps[64] = {{0}}; rm_cubiceos_mixture mix = {0}; int32_t phase = 0;
    double v[65] = {0}; size_t n = 1; int32_t code = RM_CUBICEOS_UNKNOWN_ERROR;
    if (!mixture(q, &mix, comps) || s->n > 64) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    if (id != 42 && !integer(a4[2], 2, &phase)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    if (id == 42) { code = rm_cubiceos_mixture_pressure_alpha(&mix, r->v, r->n, s->v, s->n, a4[0], a4[1], v, NULL); }
    if (id == 43) { code = rm_cubiceos_mixture_z_alpha(&mix, r->v, r->n, s->v, s->n, a4[0], a4[1], phase, v, NULL); }
    if (id == 44) { code = rm_cubiceos_mixture_ln_phi_alpha(&mix, r->v, r->n, s->v, s->n, a4[0], a4[1], phase, v, s->n + 1, NULL); n = s->n + 1; }
    return output(code, v, n);
}
/* q: [method, family, components]; r: ka, kb, kc joined; s: x then ln gamma. */
static XLOPER12 *ge_alpha(unsigned id, const double *a4, const Range *q, const Range *r, const Range *s) {
    rm_cubiceos_component comps[64] = {{0}}; int32_t method = 0; int32_t family = 0; int32_t phase = 0;
    double v[65] = {0}; size_t n = 2; int32_t code = RM_CUBICEOS_UNKNOWN_ERROR;
    if (q->n < 5 || !integer(q->v[0], 64, &method) || !integer(q->v[1], 3, &family) || !components(q->v + 2, q->n - 2, comps)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    size_t nc = (q->n - 2) / 3; size_t k = r->n / 3;
    if (r->n == 0 || r->n % 3 != 0 || s->n < nc || s->n > 2 * nc) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    const double *ln_gamma = s->v + nc; size_t nlg = s->n - nc;
    if (id == 45) { code = rm_cubiceos_ge_params(method, family, comps, nc, r->v, r->v + k, r->v + 2 * k, k, s->v, nc, a4[0], a4[1], ln_gamma, nlg, v, NULL); }
    if (id == 46) {
        if (!integer(a4[2], 2, &phase)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
        code = rm_cubiceos_ge_ln_phi(method, family, comps, nc, r->v, r->v + k, r->v + 2 * k, k, s->v, nc, a4[0], a4[1], phase, a4[3], ln_gamma, nlg, v, nc, NULL); n = nc;
    }
    return output(code, v, n);
}
static XLOPER12 *extended(unsigned id, const double *a4, const Range *q, const Range *r, const Range *s) {
    double v[3] = {0}; int32_t code = RM_CUBICEOS_UNKNOWN_ERROR; int32_t form = 0;
    if (id == 37) {
        if (q->n != 4 || !integer(q->v[0], 2, &form)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
        code = rm_cubiceos_alpha_derivs(form, q->v[1], q->v[2], q->v[3], a4[0], a4[1], v, NULL); return output(code, v, 3);
    }
    if (id >= 38 && id <= 41) { return pure_alpha(id, a4, q, r); }
    if (id >= 42 && id <= 44) { return mixture_alpha(id, a4, q, r, s); }
    if (id == 45 || id == 46) { return ge_alpha(id, a4, q, r, s); }
    /* id 47: q joins ka, kb and kc; a4 is n, i, j, t. */
    int32_t n = 0; int32_t i = 0; int32_t j = 0; size_t k = q->n / 3;
    if (q->n == 0 || q->n % 3 != 0 || !integer(a4[0], 64, &n) || !integer(a4[1], 64, &i) || !integer(a4[2], 64, &j)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    code = rm_cubiceos_kij_value((size_t)n, q->v, q->v + k, q->v + 2 * k, k, (size_t)i, (size_t)j, a4[3], v, NULL);
    return output(code, v, 1);
}
/* Uncertain (_U) functions. Every argument is an XLOPER12: the inputs in plain order, then one
 * standard deviation for each real input in the same order (an empty cell reads as 0). The result
 * is one row for each output: value, std_dev, note. An unavailable output has #N/A in the first
 * two cells and the reason in the note cell. */
#define U_BASE 50U
#define U_MAX_ARGS 9U
#define U_CELLS 8U
typedef struct { double v[U_CELLS]; size_t n; } Arg;
/* Argument shapes in order: 1 one number, 3 a component, 4 an alpha form, a one-number std_dev
 * (empty reads as 0), b a component std_dev (three cells; empty reads as 0). */
static const char *const u_shapes[] = {
    "11a", "111aa", "131ba", "131ba", "13b", "311baa", "311baa", "31ba", "111aaa", "111aa", "1111aa",
    "411aa", "1431ba", "14311baa", "143111baa", "143111baa", "131ba", "131ba", "131ba"
};
/* Names of the real inputs in plain order, for the near_limit note. */
static const char *const u_inputs[] = {
    "omega", "omega,tr", "tc,pc,omega,t", "tc,pc,omega,t", "tc,pc,omega", "tc,pc,omega,t,p", "tc,pc,omega,t,p",
    "tc,pc,omega,t", "c,t,p", "a,b", "a,b", "tc,t", "tc,pc,omega,t", "tc,pc,omega,t,v", "tc,pc,omega,t,p",
    "tc,pc,omega,t,p", "tc,pc,omega,t", "tc,pc,omega,t", "tc,pc,omega,p"
};
static size_t u_width(char shape) {
    if (shape == '3' || shape == 'b') { return 3U; }
    return shape == '4' ? 4U : 1U;
}
static int u_args(unsigned index, const XLOPER12 *const *in, size_t count, Arg *out) {
    const char *shape = u_shapes[index];
    if (strlen(shape) != count) { return 0; }
    for (size_t i = 0; i < count; ++i) {
        int lenient = shape[i] == 'a' || shape[i] == 'b';
        size_t want = u_width(shape[i]);
        if (shape[i] == '1' && (in[i]->xltype & 0xfffU) == xltypeNum) { out[i].v[0] = in[i]->val.num; out[i].n = 1U; continue; }
        if (!fetch(in[i], out[i].v, U_CELLS, &out[i].n, lenient) || out[i].n != want) {
            if (!(lenient && want == 3U && out[i].n == 1U && out[i].v[0] == 0.0 && blank(in[i]))) { return 0; }
            out[i].v[1] = 0.0; out[i].v[2] = 0.0; out[i].n = 3U;
        }
    }
    return 1;
}
static rm_measured measured(const Arg *value, const Arg *std_dev) { return (rm_measured){value->v[0], std_dev->v[0]}; }
static rm_cubiceos_component_u measured_component(const Arg *value, const Arg *std_dev) {
    return (rm_cubiceos_component_u){{value->v[0], std_dev->v[0]}, {value->v[1], std_dev->v[1]}, {value->v[2], std_dev->v[2]}};
}
static void u_text(XLOPER12 *cell, XCHAR *storage, const char *text) {
    size_t n = strlen(text);
    if (n > 255U) { n = 255U; }
    for (size_t i = 0; i < n; ++i) { storage[i + 1] = (unsigned char)text[i]; }
    storage[0] = (XCHAR)n; cell->xltype = xltypeStr; cell->val.str = storage;
}
static void u_note(unsigned index, int32_t note, char *text, size_t capacity) {
    text[0] = '\0';
    if ((note & 255) == RM_CUBICEOS_NOTE_UNAVAILABLE) { (void)snprintf(text, capacity, "%s", rm_cubiceos_note_text(note)); }
    if ((note & 255) != RM_CUBICEOS_NOTE_NEAR_LIMIT) { return; }
    const char *name = u_inputs[index]; int32_t position = (note >> 8) - 1;
    while (position > 0 && *name != '\0') { if (*name == ',') { --position; } ++name; }
    size_t length = strcspn(name, ",");
    (void)snprintf(text, capacity, "near_limit: %.*s is within two standard deviations of a limit or corner", (int)length, name);
}
static XLOPER12 *u_output(unsigned index, int32_t code, const rm_measured_out *out, size_t n) {
    static _Thread_local XLOPER12 cells[9]; static _Thread_local XCHAR notes[3][256];
    if (code != 0) { return finish(code, 0.0); }
    for (size_t i = 0; i < n; ++i) {
        char text[256]; u_note(index, out[i].note, text, sizeof text);
        int unavailable = (out[i].note & 255) == RM_CUBICEOS_NOTE_UNAVAILABLE;
        for (size_t j = 0; j < 2U; ++j) {
            double number = j == 0U ? out[i].value : out[i].std_dev;
            cells[3U * i + j] = unavailable ? (XLOPER12){.val.err = xlerrNA, .xltype = xltypeErr}
                                            : (XLOPER12){.val.num = number, .xltype = xltypeNum};
        }
        u_text(&cells[3U * i + 2U], notes[i], text);
    }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = (int32_t)n; result.val.array.columns = 3; return &result;
}
static int32_t u_z(unsigned index, int32_t family, int32_t phase, const Arg *a, rm_measured_out *out, size_t *n) {
    if (index == 10U) { return rm_cubiceos_z_phase_u(family, measured(&a[1], &a[4]), measured(&a[2], &a[5]), phase, out, NULL); }
    rm_cubiceos_roots roots = {0};
    int32_t code = rm_cubiceos_z_roots_u(family, measured(&a[1], &a[3]), measured(&a[2], &a[4]), out, NULL);
    if (code == 0) { code = rm_cubiceos_z_roots(family, a[1].v[0], a[2].v[0], &roots, NULL); *n = code == 0 ? roots.count : 0U; }
    return code == 0 && *n == 0U ? RM_CUBICEOS_NO_VALUE : code;
}
/* The exact arguments: family (the first number, or the second after a form), form and phase. */
static int u_exact(unsigned index, const Arg *a, size_t form_at, int32_t *family, int32_t *form, int32_t *phase) {
    int has_family = index != 8U && index != 11U && index != 5U && index != 6U && index != 7U;
    int has_form = index == 11U || (index >= 12U && index <= 15U);
    if (has_family && !integer(a[0].v[0], 3, family)) { return 0; }
    if (has_form && !integer(a[form_at].v[0], 2, form)) { return 0; }
    if (index == 10U && !integer(a[3].v[0], 2, phase)) { return 0; }
    return !(index == 14U || index == 15U) || integer(a[5].v[0], 2, phase);
}
static XLOPER12 *uncertain(unsigned index, const XLOPER12 *const *in, size_t count) {
    Arg a[U_MAX_ARGS] = {{{0}, 0}}; rm_measured_out out[3] = {{0}}; size_t n = 1; int32_t code = RM_CUBICEOS_UNKNOWN_ERROR;
    if (!u_args(index, in, count, a)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    int32_t family = 0; int32_t form = 0; int32_t phase = 0; const double *f = a[0].v;
    size_t form_at = index == 11U ? 0U : 1U;
    if (!u_exact(index, a, form_at, &family, &form, &phase)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    if (index == 11U || (index >= 12U && index <= 15U)) { f = a[form_at].v; }
    rm_cubiceos_component_u comp = {{0.0, 0.0}, {0.0, 0.0}, {0.0, 0.0}};
    switch (index) {
    case 0: code = rm_cubiceos_m_factor_u(family, measured(&a[1], &a[2]), out, NULL); break;
    case 1: code = rm_cubiceos_alpha_u(family, measured(&a[1], &a[3]), measured(&a[2], &a[4]), out, NULL); break;
    case 2: comp = measured_component(&a[1], &a[3]); code = rm_cubiceos_pure_a_u(family, &comp, measured(&a[2], &a[4]), out, NULL); break;
    case 3: comp = measured_component(&a[1], &a[3]); code = rm_cubiceos_pure_da_dt_u(family, &comp, measured(&a[2], &a[4]), out, NULL); break;
    case 4: comp = measured_component(&a[1], &a[2]); code = rm_cubiceos_pure_b_u(family, &comp, out, NULL); break;
    case 5: comp = measured_component(&a[0], &a[3]); code = rm_cubiceos_wilson_k_u(&comp, measured(&a[1], &a[4]), measured(&a[2], &a[5]), out, NULL); break;
    case 6: comp = measured_component(&a[0], &a[3]); code = rm_cubiceos_wilson_ln_k_u(&comp, measured(&a[1], &a[4]), measured(&a[2], &a[5]), out, NULL); break;
    case 7: comp = measured_component(&a[0], &a[2]); code = rm_cubiceos_wilson_pressure_u(&comp, measured(&a[1], &a[3]), out, NULL); break;
    case 8: code = rm_cubiceos_ln_phi_shift_u(measured(&a[0], &a[3]), measured(&a[1], &a[4]), measured(&a[2], &a[5]), out, NULL); break;
    case 9: case 10: code = u_z(index, family, phase, a, out, &n); break;
    case 11: code = rm_cubiceos_alpha_derivs_u(form, f[1], f[2], f[3], measured(&a[1], &a[3]), measured(&a[2], &a[4]), out, NULL); n = 3; break;
    case 12: comp = measured_component(&a[2], &a[4]); code = rm_cubiceos_pure_a_derivs_u(family, form, f[1], f[2], f[3], &comp, measured(&a[3], &a[5]), out, NULL); n = 3; break;
    case 13: comp = measured_component(&a[2], &a[5]); code = rm_cubiceos_pressure_alpha_u(family, form, f[1], f[2], f[3], &comp, measured(&a[3], &a[6]), measured(&a[4], &a[7]), out, NULL); break;
    case 14: comp = measured_component(&a[2], &a[6]); code = rm_cubiceos_z_alpha_u(family, form, f[1], f[2], f[3], &comp, measured(&a[3], &a[7]), measured(&a[4], &a[8]), phase, out, NULL); break;
    case 15: comp = measured_component(&a[2], &a[6]); code = rm_cubiceos_ln_phi_alpha_u(family, form, f[1], f[2], f[3], &comp, measured(&a[3], &a[7]), measured(&a[4], &a[8]), phase, out, NULL); n = 2; break;
    case 16: comp = measured_component(&a[1], &a[3]); code = rm_cubiceos_saturation_pressure_u(family, &comp, measured(&a[2], &a[4]), out, NULL); break;
    case 17: comp = measured_component(&a[1], &a[3]); code = rm_cubiceos_saturation_z_u(family, &comp, measured(&a[2], &a[4]), out, NULL); n = 2; break;
    default: comp = measured_component(&a[1], &a[3]); code = rm_cubiceos_saturation_temperature_u(family, &comp, measured(&a[2], &a[4]), out, NULL); break;
    }
    return u_output(index, code, out, n);
}
/* Energy flash, critical point and phase envelope. Mixture range: family, count, component triples,
 * interaction count, interactions. A flash returns one row: T, phase, V, Z liquid, Z vapor, iterations, x, y.
 * An envelope returns one row for each point: T, P, Z liquid, Z vapor, then n incipient fractions.
 * full_phase_envelope adds a last row: the eleven values, then #N/A in the other cells. */
#define E_BASE 69U
#define E_POINTS 12800U
static XLOPER12 *e_matrix(const double *v, size_t rows, size_t cols) {
    static _Thread_local XLOPER12 cells[E_POINTS];
    if (rows * cols > E_POINTS) { return finish(RM_CUBICEOS_UNKNOWN_ERROR, 0.0); }
    for (size_t i = 0; i < rows * cols; ++i) {
        cells[i] = isnan(v[i]) ? (XLOPER12){.val.err = xlerrNA, .xltype = xltypeErr} : (XLOPER12){.val.num = v[i], .xltype = xltypeNum};
    }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = (int32_t)rows; result.val.array.columns = (int32_t)cols; return &result;
}
static int e_mixture(const XLOPER12 *qm, const XLOPER12 *qz, Range *m, Range *z, rm_cubiceos_mixture *mix, rm_cubiceos_component *comps) {
    return range(qm, m) && range(qz, z) && mixture(m, mix, comps) && z->n == mix->comps_len;
}
/* in: mixture, z, coefficients, reference; b: p, target, t_min, t_max. */
static XLOPER12 *e_flash(unsigned which, const XLOPER12 *const *in, const double *b) {
    static _Thread_local Range m; static _Thread_local Range z; static _Thread_local Range c; static _Thread_local Range ref;
    rm_cubiceos_component comps[64] = {{0}}; rm_cubiceos_mixture mix = {0}; rm_cubiceos_flash fl = {0};
    double v[6 + 2 * 64] = {0}; double t = 0.0;
    if (!e_mixture(in[0], in[1], &m, &z, &mix, comps) || !range(in[2], &c) || !range(in[3], &ref)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    size_t n = mix.comps_len; double *x = v + 6; double *y = v + 6 + n;
    int32_t code = which == 0U
        ? rm_cubiceos_ph_flash(&mix, z.v, z.n, c.v, c.n, ref.v, ref.n, b[0], b[1], b[2], b[3], x, y, n, &t, &fl, NULL)
        : rm_cubiceos_ps_flash(&mix, z.v, z.n, c.v, c.n, ref.v, ref.n, b[0], b[1], b[2], b[3], x, y, n, &t, &fl, NULL);
    v[0] = t; v[1] = (double)fl.phase; v[2] = fl.v; v[3] = fl.z_liquid; v[4] = fl.z_vapor; v[5] = (double)fl.iterations;
    return output(code, v, 6 + 2 * n);
}
/* Read the integer inputs of an envelope call: branch (with options only) and the point count. */
static int e_envelope_ints(unsigned which, const double *b, int32_t *branch, int32_t *np) {
    if (which == 1U) { return integer(b[1], 1, branch) && integer(b[3], RM_CUBICEOS_ENVELOPE_MAX_POINTS, np); }
    if (which == 2U) { return integer(b[2], RM_CUBICEOS_ENVELOPE_MAX_POINTS, np); }
    return 1;
}
/* Copy the points and the compositions into a grid with one row for each point. */
static void e_envelope_grid(double *grid, const double *pts, const double *inc, size_t n, size_t rows, size_t cols) {
    for (size_t i = 0; i < (rows + 1U) * cols; ++i) { grid[i] = NAN; }
    for (size_t r = 0; r < rows; ++r) {
        for (size_t j = 0; j < 4U; ++j) { grid[r * cols + j] = pts[4U * r + j]; }
        for (size_t j = 0; j < n; ++j) { grid[r * cols + 4U + j] = inc[n * r + j]; }
    }
}
/* which: 0 phase_envelope (b: t), 1 with options (b: t, branch, step, npoints), 2 full (b: t, step, npoints). */
static XLOPER12 *e_envelope(unsigned which, const XLOPER12 *qm, const XLOPER12 *qz, const double *b) {
    static _Thread_local Range m; static _Thread_local Range z;
    static _Thread_local double pts[4096]; static _Thread_local double inc[8192]; static _Thread_local double grid[E_POINTS];
    rm_cubiceos_component comps[64] = {{0}}; rm_cubiceos_mixture mix = {0};
    size_t sizes[3] = {0}; size_t lens[2] = {0}; double values[11] = {0}; int32_t branch = 0; int32_t np = 8;
    if (!e_mixture(qm, qz, &m, &z, &mix, comps) || !e_envelope_ints(which, b, &branch, &np)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    size_t n = mix.comps_len; size_t want = which == 2U ? 2U * (size_t)np + 1U : (size_t)np;
    int32_t code = rm_cubiceos_phase_envelope_size(n, want, lens, NULL);
    if (code == 0 && which == 0U) { code = rm_cubiceos_phase_envelope(&mix, z.v, z.n, b[0], pts, lens[0], inc, lens[1], sizes, NULL); }
    if (code == 0 && which == 1U) { code = rm_cubiceos_phase_envelope_with_options(&mix, z.v, z.n, b[0], branch, b[2], (size_t)np, pts, lens[0], inc, lens[1], sizes, NULL); }
    if (code == 0 && which == 2U) { code = rm_cubiceos_full_phase_envelope(&mix, z.v, z.n, b[0], b[1], (size_t)np, pts, lens[0], inc, lens[1], sizes, values, NULL); }
    if (code != 0) { return finish(code, 0.0); }
    const int full = which == 2U; size_t cols = full ? 11U : 4U + n; size_t npt = sizes[0];
    if (full && cols < 4U + n) { cols = 4U + n; }
    if (npt == 0U || npt > want || (npt + 1U) * cols > E_POINTS) { return finish(RM_CUBICEOS_UNKNOWN_ERROR, 0.0); }
    e_envelope_grid(grid, pts, inc, n, npt, cols);
    if (full) { for (size_t j = 0; j < 11U; ++j) { grid[npt * cols + j] = values[j]; } }
    return e_matrix(grid, full ? npt + 1U : npt, cols);
}
static XLOPER12 *energy(unsigned which, const double *b, const XLOPER12 *q0, const XLOPER12 *q1) {
    static _Thread_local Range m; static _Thread_local Range z;
    rm_cubiceos_component comps[64] = {{0}}; rm_cubiceos_mixture mix = {0}; double v[3] = {0};
    if (which >= 4U) { return e_envelope(which - 4U, q0, q1, b); }
    if (!e_mixture(q0, q1, &m, &z, &mix, comps)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    int32_t code = which == 2U ? rm_cubiceos_critical_point(&mix, z.v, z.n, v, NULL)
                               : rm_cubiceos_critical_point_from(&mix, z.v, z.n, b[0], b[1], v, NULL);
    return output(code, v, 3);
}
static XLOPER12 *dispatch(unsigned id, double a, double b, double c, double d,
                         const XLOPER12 *q0, const XLOPER12 *r0, const XLOPER12 *s0) {
    if (id >= E_BASE) { const double eb[4] = {a, b, c, d}; return energy(id - E_BASE, eb, q0, r0); }
    Range q = {0}; Range r = {0}; Range s = {0};
    if (!optional_range(q0,&q) || !optional_range(r0,&r) || !optional_range(s0,&s)) { return finish(RM_CUBICEOS_INVALID_INPUT,0.0); }
    if (id == 49) {
        /* The C export does no validation, so the XLL checks that each input is finite and positive. */
        if (!(a > 0.0 && a <= DBL_MAX && b > 0.0 && b <= DBL_MAX && c > 0.0 && c <= DBL_MAX && d > 0.0 && d <= DBL_MAX)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
        const rm_cubiceos_mix_params mp = {a, b, 0.0}; rm_cubiceos_reduced_values rv = {0}; double w[2] = {0};
        const int32_t rc = rm_cubiceos_reduced(&mp, c, d, &rv, NULL); w[0] = rv.a; w[1] = rv.b;
        return output(rc, w, 2);
    }
    if (id >= 37 && id <= 47) { const double a4[4] = {a, b, c, d}; return extended(id, a4, &q, &r, &s); }
    rm_cubiceos_component comps[64] = {{0}}; rm_cubiceos_mixture mix = {0};
    if (!prepare(id,&q,&mix,comps)) { return finish(RM_CUBICEOS_INVALID_INPUT,0.0); }
    int32_t family = 0; int32_t phase = 0;
    if (family_id(id) && !integer(a, 3, &family)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    if (id == 15 && !integer(d, 2, &phase)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    double v[197] = {0}; double work[192] = {0}; double k[64] = {0}; size_t n = 1;
    int32_t code = RM_CUBICEOS_UNKNOWN_ERROR; size_t nc = q.n / 3;
    rm_cubiceos_mix_params params = {0}; rm_cubiceos_roots roots = {0}; rm_cubiceos_flash flash = {0};
    if (r.n > 64 || s.n > 64) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    switch (id) {
    case 0: code=rm_cubiceos_omega_a(family,v,NULL);  break;
    case 1: code=rm_cubiceos_omega_b(family,v,NULL);  break;
    case 2: code=rm_cubiceos_m_factor(family,b,v,NULL);  break;
    case 3: code=rm_cubiceos_alpha(family,b,c,v,NULL);  break;
    case 4: code=rm_cubiceos_pure_a(family,comps,b,v,NULL);  break;
    case 5: code=rm_cubiceos_pure_da_dt(family,comps,b,v,NULL);  break;
    case 6: code=rm_cubiceos_pure_b(family,comps,v,NULL);  break;
    case 7: code=rm_cubiceos_mixture_params(&mix,r.v,r.n,a,work,192,&params,NULL); n=3; v[0]=params.a; v[1]=params.b; v[2]=params.da_dt; break;
    case 8: code=rm_cubiceos_mixture_d2a_dt2(&mix,r.v,r.n,a,work,192,v,NULL);  break;
    case 9: code=rm_cubiceos_rachford_rice(q.v,q.n,r.v,r.n,v,NULL);  break;
    case 10: code=rm_cubiceos_phase_compositions(q.v,q.n,r.v,r.n,a,v,v+q.n,q.n,NULL); n=2*q.n; break;
    case 11: code=rm_cubiceos_residual_enthalpy(&mix,r.v,r.n,a,b,c,v,NULL);  break;
    case 12: code=rm_cubiceos_residual_entropy(&mix,r.v,r.n,a,b,c,v,NULL);  break;
    case 13: code=rm_cubiceos_residual_gibbs(&mix,r.v,r.n,a,b,c,v,NULL);  break;
    case 14: code=rm_cubiceos_z_roots(family,b,c,&roots,NULL); n=4; v[0]=(double)roots.count; memcpy(v+1,roots.z,sizeof roots.z); break;
    case 15: code=rm_cubiceos_z_phase(family,b,c,phase,v,NULL);  break;
    case 16: code=rm_cubiceos_pressure(&mix,r.v,r.n,a,b,v,NULL);  break;
    case 17: code=rm_cubiceos_translated_volume(q.v,q.n,r.v,r.n,a,v,NULL);  break;
    case 18: code=rm_cubiceos_ln_phi_shift(a,b,c,v,NULL);  break;
    case 19: code=rm_cubiceos_wilson_k(comps,a,b,v,NULL);  break;
    case 20: code=rm_cubiceos_wilson_ln_k(comps,a,b,v,NULL);  break;
    case 21: code=rm_cubiceos_wilson_pressure(comps,a,v,NULL);  break;
    case 22: code=rm_cubiceos_wilson_bubble_pressure(comps,nc,r.v,r.n,a,v,NULL);  break;
    case 23: code=rm_cubiceos_wilson_dew_pressure(comps,nc,r.v,r.n,a,v,NULL);  break;
    case 24: code=rm_cubiceos_wilson_bubble_temperature(comps,nc,r.v,r.n,a,v,NULL);  break;
    case 25: code=rm_cubiceos_wilson_dew_temperature(comps,nc,r.v,r.n,a,v,NULL);  break;
    case 26: code=rm_cubiceos_wilson_vapor_fraction(comps,nc,r.v,r.n,a,b,k,r.n,v,NULL);  break;
    case 27: code=rm_cubiceos_wilson_flash(comps,nc,r.v,r.n,a,b,k,v+1,v+1+r.n,r.n,v,NULL); n=1+2*r.n; break;
    case 28: code=rm_cubiceos_ln_phi(&mix,r.v,r.n,a,b,c,v,r.n,NULL); n=r.n; break;
    case 29: code=rm_cubiceos_tangent_plane_distance(&mix,r.v,r.n,s.v,s.n,a,b,v,NULL);  break;
    case 30: code=rm_cubiceos_stability_test(&mix,r.v,r.n,a,b,v+1,r.n,v,NULL); n=1+r.n; break;
    case 31: code=rm_cubiceos_saturation_pressure(family,comps,b,v,NULL);  break;
    case 32: code=rm_cubiceos_saturation_z(family,comps,b,v,NULL); n=2; break;
    case 33: code=rm_cubiceos_saturation_temperature(family,comps,b,v,NULL);  break;
    case 34: code=rm_cubiceos_bubble_pressure(&mix,r.v,r.n,a,v+1,r.n,v,NULL); n=1+r.n; break;
    case 35: code=rm_cubiceos_dew_pressure(&mix,r.v,r.n,a,v+1,r.n,v,NULL); n=1+r.n; break;
    case 36: code=rm_cubiceos_pt_flash(&mix,r.v,r.n,a,b,v+5,v+5+r.n,r.n,&flash,NULL); n=5+2*r.n; v[0]=(double)flash.phase; v[1]=flash.v; v[2]=flash.z_liquid; v[3]=flash.z_vapor; v[4]=(double)flash.iterations; break;
    case 48: code=rm_cubiceos_pt_flash_stable(&mix,r.v,r.n,a,b,v+5,v+5+r.n,r.n,&flash,NULL); n=5+2*r.n; v[0]=(double)flash.phase; v[1]=flash.v; v[2]=flash.z_liquid; v[3]=flash.z_vapor; v[4]=(double)flash.iterations; break;
    default: break;
    }
    return output(code,v,n);
}
#define B(name, index) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double b0); \
    XLOPER12 *WINAPI xll_##name(double b0) { return dispatch(index, b0, 0.0, 0.0, 0.0, NULL, NULL, NULL); }
#define BB(name, index) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double b0, double b1); \
    XLOPER12 *WINAPI xll_##name(double b0, double b1) { return dispatch(index, b0, b1, 0.0, 0.0, NULL, NULL, NULL); }
#define BBB(name, index) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double b0, double b1, double b2); \
    XLOPER12 *WINAPI xll_##name(double b0, double b1, double b2) { return dispatch(index, b0, b1, b2, 0.0, NULL, NULL, NULL); }
#define BBBB(name, index) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double b0, double b1, double b2, double b3); \
    XLOPER12 *WINAPI xll_##name(double b0, double b1, double b2, double b3) { return dispatch(index, b0, b1, b2, b3, NULL, NULL, NULL); }
#define BQ(name, index) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double b0, const XLOPER12 *q0); \
    XLOPER12 *WINAPI xll_##name(double b0, const XLOPER12 *q0) { return dispatch(index, b0, 0.0, 0.0, 0.0, q0, NULL, NULL); }
#define BQB(name, index) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double b0, const XLOPER12 *q0, double b1); \
    XLOPER12 *WINAPI xll_##name(double b0, const XLOPER12 *q0, double b1) { return dispatch(index, b0, b1, 0.0, 0.0, q0, NULL, NULL); }
#define QB(name, index) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, double b0); \
    XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, double b0) { return dispatch(index, b0, 0.0, 0.0, 0.0, q0, NULL, NULL); }
#define QBB(name, index) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, double b0, double b1); \
    XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, double b0, double b1) { return dispatch(index, b0, b1, 0.0, 0.0, q0, NULL, NULL); }
#define QQ(name, index) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, const XLOPER12 *q1); \
    XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, const XLOPER12 *q1) { return dispatch(index, 0.0, 0.0, 0.0, 0.0, q0, q1, NULL); }
#define QQB(name, index) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, const XLOPER12 *q1, double b0); \
    XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, const XLOPER12 *q1, double b0) { return dispatch(index, b0, 0.0, 0.0, 0.0, q0, q1, NULL); }
#define QQBB(name, index) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, const XLOPER12 *q1, double b0, double b1); \
    XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, const XLOPER12 *q1, double b0, double b1) { return dispatch(index, b0, b1, 0.0, 0.0, q0, q1, NULL); }
#define QQBBB(name, index) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, const XLOPER12 *q1, double b0, double b1, double b2); \
    XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, const XLOPER12 *q1, double b0, double b1, double b2) { return dispatch(index, b0, b1, b2, 0.0, q0, q1, NULL); }
#define QQQBB(name, index) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, const XLOPER12 *q1, const XLOPER12 *q2, double b0, double b1); \
    XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, const XLOPER12 *q1, const XLOPER12 *q2, double b0, double b1) { return dispatch(index, b0, b1, 0.0, 0.0, q0, q1, q2); }
#define QQQBBB(name, index) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, const XLOPER12 *q1, const XLOPER12 *q2, double b0, double b1, double b2); \
    XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, const XLOPER12 *q1, const XLOPER12 *q2, double b0, double b1, double b2) { return dispatch(index, b0, b1, b2, 0.0, q0, q1, q2); }
#define QQQBBBB(name, index) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, const XLOPER12 *q1, const XLOPER12 *q2, double b0, double b1, double b2, double b3); \
    XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, const XLOPER12 *q1, const XLOPER12 *q2, double b0, double b1, double b2, double b3) { return dispatch(index, b0, b1, b2, b3, q0, q1, q2); }
#define QBBBB(name, index) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, double b0, double b1, double b2, double b3); \
    XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, double b0, double b1, double b2, double b3) { return dispatch(index, b0, b1, b2, b3, q0, NULL, NULL); }
#define QQBBBB(name, index) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, const XLOPER12 *q1, double b0, double b1, double b2, double b3); \
    XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, const XLOPER12 *q1, double b0, double b1, double b2, double b3) { return dispatch(index, b0, b1, b2, b3, q0, q1, NULL); }
#define QQQQBBBB(name, index) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, const XLOPER12 *q1, const XLOPER12 *q2, const XLOPER12 *q3, double b0, double b1, double b2, double b3); \
    XLOPER12 *WINAPI xll_##name(const XLOPER12 *q0, const XLOPER12 *q1, const XLOPER12 *q2, const XLOPER12 *q3, double b0, double b1, double b2, double b3) { \
        const XLOPER12 *in[] = {q0, q1, q2, q3}; const double b[] = {b0, b1, b2, b3}; return e_flash((unsigned)(index) - E_BASE, in, b); }
/* The _U functions take every argument as XLOPER12, so the shape is a count of Q arguments. */
#define U_PARAMS3 const XLOPER12 *a0, const XLOPER12 *a1, const XLOPER12 *a2
#define U_PARAMS4 U_PARAMS3, const XLOPER12 *a3
#define U_PARAMS5 U_PARAMS4, const XLOPER12 *a4
#define U_PARAMS6 U_PARAMS5, const XLOPER12 *a5
#define U_PARAMS8 U_PARAMS6, const XLOPER12 *a6, const XLOPER12 *a7
#define U_PARAMS9 U_PARAMS8, const XLOPER12 *a8
#define U_UDF(name, index, count, ...) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(U_PARAMS##count); \
    XLOPER12 *WINAPI xll_##name(U_PARAMS##count) { const XLOPER12 *in[] = {__VA_ARGS__}; return uncertain((unsigned)(index) - U_BASE, in, count); }
#define QQQ(name, index) U_UDF(name, index, 3, a0, a1, a2)
#define QQQQ(name, index) U_UDF(name, index, 4, a0, a1, a2, a3)
#define QQQQQ(name, index) U_UDF(name, index, 5, a0, a1, a2, a3, a4)
#define QQQQQQ(name, index) U_UDF(name, index, 6, a0, a1, a2, a3, a4, a5)
#define QQQQQQQQ(name, index) U_UDF(name, index, 8, a0, a1, a2, a3, a4, a5, a6, a7)
#define QQQQQQQQQ(name, index) U_UDF(name, index, 9, a0, a1, a2, a3, a4, a5, a6, a7, a8)
/* These helpers use the native library directly and have no numeric dispatch id. */
#define Q(name, index)
#define N(name, index)
__declspec(dllexport) XLOPER12 *WINAPI xll_mixture_check(const XLOPER12 *input);
XLOPER12 *WINAPI xll_mixture_check(const XLOPER12 *input) {
    Range q = {0}; rm_cubiceos_component comps[64] = {{0}}; rm_cubiceos_mixture mix = {0};
    if (!range(input, &q) || !mixture(&q, &mix, comps)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    return finish(rm_cubiceos_mixture_check(&mix, NULL), 0.0);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_version(void);
XLOPER12 *WINAPI xll_version(void) {
    static _Thread_local XCHAR text[256];
    const char *version = rm_cubiceos_version();
    size_t n = strlen(version);
    if (n > 255U) { return finish(RM_CUBICEOS_NO_VALUE, 0.0); }
    text[0] = (XCHAR)n;
    for (size_t i = 0; i < n; ++i) { text[i + 1] = (unsigned char)version[i]; }
    result.xltype = xltypeStr; result.val.str = text; return &result;
}
#define Q_TYPE "QQ$"
#define Q_ARGS "mix"
#define N_TYPE "Q$"
#define N_ARGS ""
#define UDF(name, id, shape, help) shape(name, INDEX_##name)
enum {
#undef UDF
#define UDF(name, id, shape, help) INDEX_##name,
#include "udf_list.h"
#undef UDF
};
_Static_assert(INDEX_ph_flash == (int)E_BASE, "the energy functions follow the _U functions");
_Static_assert(INDEX_m_factor_u == (int)U_BASE, "the first _U function follows pt_flash_stable");
#define UDF(name, id, shape, help) shape(name, INDEX_##name)
#include "udf_list.h"
#undef UDF
#define QQQ_TYPE "QQQQ$"
#define QQQ_ARGS "arg1,arg2,arg3"
#define QQQQ_TYPE "QQQQQ$"
#define QQQQ_ARGS "arg1,arg2,arg3,arg4"
#define QQQQQ_TYPE "QQQQQQ$"
#define QQQQQ_ARGS "arg1,arg2,arg3,arg4,arg5"
#define QQQQQQ_TYPE "QQQQQQQ$"
#define QQQQQQ_ARGS "arg1,arg2,arg3,arg4,arg5,arg6"
#define QQQQQQQQ_TYPE "QQQQQQQQQ$"
#define QQQQQQQQ_ARGS "arg1,arg2,arg3,arg4,arg5,arg6,arg7,arg8"
#define QQQQQQQQQ_TYPE "QQQQQQQQQQ$"
#define QQQQQQQQQ_ARGS "arg1,arg2,arg3,arg4,arg5,arg6,arg7,arg8,arg9"
#define QQBBBB_TYPE "QQQBBBB$"
#define QQBBBB_ARGS "arg1,arg2,arg3,arg4,arg5,arg6"
#define QQQQBBBB_TYPE "QQQQQBBBB$"
#define QQQQBBBB_ARGS "arg1,arg2,arg3,arg4,arg5,arg6,arg7,arg8"
#define B_TYPE "QB$"
#define B_ARGS "arg1"
#define BB_TYPE "QBB$"
#define BB_ARGS "arg1,arg2"
#define BBB_TYPE "QBBB$"
#define BBB_ARGS "arg1,arg2,arg3"
#define BBBB_TYPE "QBBBB$"
#define BBBB_ARGS "arg1,arg2,arg3,arg4"
#define BQ_TYPE "QBQ$"
#define BQ_ARGS "arg1,arg2"
#define BQB_TYPE "QBQB$"
#define BQB_ARGS "arg1,arg2,arg3"
#define QB_TYPE "QQB$"
#define QB_ARGS "arg1,arg2"
#define QBB_TYPE "QQBB$"
#define QBB_ARGS "arg1,arg2,arg3"
#define QQ_TYPE "QQQ$"
#define QQ_ARGS "arg1,arg2"
#define QQB_TYPE "QQQB$"
#define QQB_ARGS "arg1,arg2,arg3"
#define QQBB_TYPE "QQQBB$"
#define QQBB_ARGS "arg1,arg2,arg3,arg4"
#define QQBBB_TYPE "QQQBBB$"
#define QQBBB_ARGS "arg1,arg2,arg3,arg4,arg5"
#define QQQBB_TYPE "QQQQBB$"
#define QQQBB_ARGS "arg1,arg2,arg3,arg4,arg5"
#define QQQBBB_TYPE "QQQQBBB$"
#define QQQBBB_ARGS "arg1,arg2,arg3,arg4,arg5,arg6"
#define QQQBBBB_TYPE "QQQQBBBB$"
#define QQQBBBB_ARGS "arg1,arg2,arg3,arg4,arg5,arg6,arg7"
#define QBBBB_TYPE "QQBBBB$"
#define QBBBB_ARGS "arg1,arg2,arg3,arg4,arg5"
static const struct { const char *proc; const char *type; const char *name; const char *args; const char *help; } rows[] = {
#define UDF(name, id, shape, help) {"xll_" #name, shape##_TYPE, "CUBICEOS." #id, shape##_ARGS, help},
#include "udf_list.h"
#undef UDF
};
static int string(XLOPER12 *out, XCHAR *storage, size_t capacity, const char *text) {
    size_t n = strlen(text);
    if (n >= capacity || n > 255) { return 0; }
    for (size_t i = 0; i < n; ++i) { storage[i + 1] = (unsigned char)text[i]; }
    storage[0] = (XCHAR)n; out->xltype = xltypeStr; out->val.str = storage; return 1;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    callback = (MdCallBack12Fn)(void (*)(void))GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t row = 0; row < sizeof rows / sizeof *rows; ++row) {
        XLOPER12 args[10] = {0}; XCHAR storage[10][256] = {{0}}; XLOPER12 *ptrs[10];
        const char *texts[] = {"", rows[row].proc, rows[row].type, rows[row].name, rows[row].args,
                               "", "ricemath cubiceos", "", "", rows[row].help};
        for (size_t i = 0; i < 10; ++i) { ok = string(&args[i], storage[i], 256, texts[i]) && ok; }
        args[0] = module; args[5] = (XLOPER12){.val.num = 1.0, .xltype = xltypeNum};
        for (size_t i = 0; i < 10; ++i) { ptrs[i] = &args[i]; }
        XLOPER12 registration = {0};
        if (!ok || excel12v(xlfRegister, &registration, 10, ptrs) != xlretSuccess || registration.xltype != xltypeNum) { ok = 0; break; }
    }
    XLOPER12 *ptr = &module;
    if (excel12v(xlFree, NULL, 1, &ptr) != xlretSuccess) { ok = 0; }
    return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR title[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1.0) { return finish(RM_CUBICEOS_UNKNOWN_ERROR, 0.0); }
    (void)string(&result, title, 256, "ricemath cubiceos"); return &result;
}
