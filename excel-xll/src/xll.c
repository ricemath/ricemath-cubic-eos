#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include "xll_abi.h"
#include "ricemath_cubiceos.h"
#include <math.h>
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
    else { result.val.err = kind == RM_CUBICEOS_INVALID_INPUT || kind == RM_CUBICEOS_NO_VALUE ? xlerrNum : xlerrValue; }
    return &result;
}

#define CAP 4355
/* A component is [Tc, Pc, omega]. Mixture ranges contain family, count,
 * component triples, interaction count, then interactions. Component-list
 * ranges contain triples only. All ranges are flattened in row order. */
typedef struct { double v[CAP]; size_t n; } Range;
static int range(const XLOPER12 *input, Range *out) {
    if (input == NULL) { return 0; }
    XLOPER12 coerced = {0}; XLOPER12 target = {.val.num = xltypeMulti, .xltype = xltypeNum};
    XLOPER12 copy = *input; XLOPER12 *args[] = {&copy, &target};
    if (excel12v(xlCoerce, &coerced, 2, args) != xlretSuccess) { return 0; }
    int ok = coerced.xltype == xltypeMulti && coerced.val.array.rows > 0 && coerced.val.array.columns > 0;
    size_t n = ok ? (size_t)coerced.val.array.rows * (size_t)coerced.val.array.columns : 0;
    ok = ok && n <= CAP && coerced.val.array.lparray != NULL;
    for (size_t i = 0; ok && i < n; ++i) {
        ok = coerced.val.array.lparray[i].xltype == xltypeNum;
        if (ok) { out->v[i] = coerced.val.array.lparray[i].val.num; }
    }
    out->n = n; XLOPER12 *ptr = &coerced;
    if (excel12v(xlFree, NULL, 1, &ptr) != xlretSuccess) { ok = 0; }
    return ok;
}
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
static XLOPER12 *dispatch(unsigned id, double a, double b, double c, double d,
                         const XLOPER12 *q0, const XLOPER12 *r0, const XLOPER12 *s0) {
    Range q = {0}; Range r = {0}; Range s = {0};
    if ((q0 != NULL && !range(q0, &q)) || (r0 != NULL && !range(r0, &r)) || (s0 != NULL && !range(s0, &s))) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    rm_cubiceos_component comps[64] = {{0}}; rm_cubiceos_mixture mix = {0};
    int is_mix = id == 7 || id == 8 || (id >= 11 && id <= 13) || id == 16 || (id >= 28 && id <= 30) || id >= 34;
    if (is_mix && !mixture(&q, &mix, comps)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    int is_comp = (id >= 4 && id <= 6) || (id >= 19 && id <= 27) || (id >= 31 && id <= 33);
    if (is_comp && (!components(q.v, q.n, comps) || ((id < 22 || id > 27) && q.n != 3))) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    int32_t family = 0; int32_t phase = 0;
    if ((id <= 6 || id == 14 || id == 15 || (id >= 31 && id <= 33)) && !integer(a, 3, &family)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    if (id == 15 && !integer(d, 2, &phase)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    double v[197] = {0}; double work[192] = {0}; double k[64] = {0}; size_t n = 1;
    int32_t code = RM_CUBICEOS_UNKNOWN_ERROR; size_t nc = q.n / 3;
    rm_cubiceos_mix_params params = {0}; rm_cubiceos_roots roots = {0}; rm_cubiceos_flash flash = {0};
    if ((!is_mix && q.n > 192 && !is_comp) || r.n > 64 || s.n > 64 || (id == 10 && q.n > 64)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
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
#define UDF(name, id, shape, help) shape(name, INDEX_##name)
#define INDEX_omega_a 0
#define INDEX_omega_b 1
#define INDEX_m_factor 2
#define INDEX_alpha 3
#define INDEX_pure_a 4
#define INDEX_pure_da_dt 5
#define INDEX_pure_b 6
#define INDEX_mixture_params 7
#define INDEX_mixture_d2a_dt2 8
#define INDEX_rachford_rice 9
#define INDEX_phase_compositions 10
#define INDEX_residual_enthalpy 11
#define INDEX_residual_entropy 12
#define INDEX_residual_gibbs 13
#define INDEX_z_roots 14
#define INDEX_z_phase 15
#define INDEX_pressure 16
#define INDEX_translated_volume 17
#define INDEX_ln_phi_shift 18
#define INDEX_wilson_k 19
#define INDEX_wilson_ln_k 20
#define INDEX_wilson_pressure 21
#define INDEX_wilson_bubble_pressure 22
#define INDEX_wilson_dew_pressure 23
#define INDEX_wilson_bubble_temperature 24
#define INDEX_wilson_dew_temperature 25
#define INDEX_wilson_vapor_fraction 26
#define INDEX_wilson_flash 27
#define INDEX_ln_phi 28
#define INDEX_tangent_plane_distance 29
#define INDEX_stability_test 30
#define INDEX_saturation_pressure 31
#define INDEX_saturation_z 32
#define INDEX_saturation_temperature 33
#define INDEX_bubble_pressure 34
#define INDEX_dew_pressure 35
#define INDEX_pt_flash 36
#include "udf_list.h"
#undef UDF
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
