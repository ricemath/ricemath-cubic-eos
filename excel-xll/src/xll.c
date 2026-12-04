#include <windows.h> // NOLINT(misc-include-cleaner): MinGW API headers require the umbrella definitions.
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
static int family_code(double value, int32_t *out) {
    if (!(value >= 0.0 && value <= 3.0) || floor(value) != value) { return 0; }
    *out = (int32_t)value; return 1;
}
typedef int32_t (*One)(int32_t, double *, rm_cubiceos_error_detail *);
typedef int32_t (*Two)(int32_t, double, double *, rm_cubiceos_error_detail *);
typedef int32_t (*Three)(int32_t, double, double, double *, rm_cubiceos_error_detail *);
static XLOPER12 *one(One fn, double family) {
    int32_t code = 0; double value = 0.0;
    if (!family_code(family, &code)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    int32_t status = fn(code, &value, NULL); return finish(status, value);
}
static XLOPER12 *two(Two fn, double family, double omega) {
    int32_t code = 0; double value = 0.0;
    if (!family_code(family, &code)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    int32_t status = fn(code, omega, &value, NULL); return finish(status, value);
}
static XLOPER12 *three(Three fn, double family, double omega, double tr) {
    int32_t code = 0; double value = 0.0;
    if (!family_code(family, &code)) { return finish(RM_CUBICEOS_INVALID_INPUT, 0.0); }
    int32_t status = fn(code, omega, tr, &value, NULL); return finish(status, value);
}
#define ONE(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double family); \
    XLOPER12 *WINAPI xll_##name(double family) { return one(rm_cubiceos_##name, family); }
#define TWO(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double family, double omega); \
    XLOPER12 *WINAPI xll_##name(double family, double omega) { return two(rm_cubiceos_##name, family, omega); }
#define THREE(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double family, double omega, double tr); \
    XLOPER12 *WINAPI xll_##name(double family, double omega, double tr) { return three(rm_cubiceos_##name, family, omega, tr); }
#define UDF(name, id, shape, help) shape(name)
#include "udf_list.h"
#undef UDF
#define ONE_TYPE "QB$"
#define TWO_TYPE "QBB$"
#define THREE_TYPE "QBBB$"
#define ONE_ARGS "family"
#define TWO_ARGS "family,omega"
#define THREE_ARGS "family,omega,tr"
static const struct { const char *proc; const char *type; const char *name; const char *args; const char *help; } rows[] = {
#define UDF(name, id, shape, help) {"xll_" #name, shape##_TYPE, "CUBICEOS." #id, shape##_ARGS, help},
#include "udf_list.h"
#undef UDF
};
static int string(XLOPER12 *out, XCHAR *storage, size_t capacity, const char *text) { // NOLINT(misc-include-cleaner): stddef.h is included; clang misattributes MinGW size_t.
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
