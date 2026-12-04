#include <stddef.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <errhandlingapi.h>
#include <stdint.h>
#include "xll_abi.h"
#include "ricemath_cubiceos.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

static unsigned seen[37];
static int failures;
static int callback_mode;
static unsigned frees;
static const char *const names[] = {
#define UDF(name, id, shape, help) #name,
#include "udf_list.h"
#undef UDF
};
static const char *const ids[] = {
#define UDF(name, id, shape, help) #id,
#include "udf_list.h"
#undef UDF
};
static const char *const types[] = {
#define UDF(name, id, shape, help) "Q" #shape "$",
#include "udf_list.h"
#undef UDF
};
static void check(int ok) { if (!ok) { ++failures; puts("FAIL"); } }
static int text_is(const XLOPER12 *value, const char *text) {
    size_t n = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; }
    }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {8, 't', 'e', 's', 't', '.', 'x', 'l', 'l'};
    if (fn == xlGetName && callback_mode == 1) { return 1; }
    if (fn == xlGetName) { result->xltype = xltypeStr; result->val.str = module; return xlretSuccess; }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce && count == 2) { *result = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count < 10) { ++failures; return 1; }
    if (callback_mode == 2) { return 1; }
    if (callback_mode == 3) { result->xltype = xltypeErr; return xlretSuccess; }
    for (size_t i = 0; i < sizeof names / sizeof *names; ++i) {
        char proc[64]; char id[64];
        (void)snprintf(proc, sizeof proc, "xll_%s", names[i]);
        (void)snprintf(id, sizeof id, "CUBICEOS.%s", ids[i]);
        if (!text_is(args[1], proc)) { continue; }
        ++seen[i]; check(text_is(args[0], "test.xll")); check(text_is(args[2], types[i]));
        check(text_is(args[3], id)); check(text_is(args[6], "ricemath cubiceos"));
        check(args[5]->xltype == xltypeNum && args[5]->val.num == 1.0);
        check(args[9]->xltype == xltypeStr && args[9]->val.str[0] > 0);
        result->xltype = xltypeNum; result->val.num = (double)(i + 1); return xlretSuccess;
    }
    ++failures; return 1;
}
typedef XLOPER12 *(WINAPI *Udf1)(double);
typedef XLOPER12 *(WINAPI *Udf2)(double, double);
typedef XLOPER12 *(WINAPI *Udf3)(double, double, double);
typedef int (WINAPI *Auto)(void);
typedef XLOPER12 *(WINAPI *Info)(XLOPER12 *);
static XLOPER12 *invoke(FARPROC proc, size_t i, double family, double omega, double tr) {
    if (i < 2) { return ((Udf1)(void (*)(void))proc)(family); }
    if (i == 2) { return ((Udf2)(void (*)(void))proc)(family, omega); }
    return ((Udf3)(void (*)(void))proc)(family, omega, tr);
}
static int same_bits(double a, double b) {
    uint64_t left = 0; uint64_t right = 0;
    memcpy(&left, &a, sizeof left); memcpy(&right, &b, sizeof right); return left == right;
}
static void valid_checks(FARPROC proc, size_t i) {
    for (int32_t family = 0; family < 4; ++family) {
            double expected = 0.0;
            int32_t code = 0;
            if (i == 0) { code = rm_cubiceos_omega_a(family, &expected, NULL); }
            if (i == 1) { code = rm_cubiceos_omega_b(family, &expected, NULL); }
            if (i == 2) { code = rm_cubiceos_m_factor(family, 0.717, &expected, NULL); }
            if (i == 3) { code = rm_cubiceos_alpha(family, 0.717, 0.8, &expected, NULL); }
            const XLOPER12 *out = invoke(proc, i, (double)family, 0.717, 0.8);
            check(code == 0 && out->xltype == xltypeNum && same_bits(out->val.num, expected));
        }
}
static void numeric_checks(HMODULE dll) {
    const double bad[] = {-1.0, 4.0, 0.5, NAN, INFINITY, 1e100};
    for (size_t i = 0; i < 4; ++i) {
        char procname[64]; (void)snprintf(procname, sizeof procname, "xll_%s", names[i]);
        FARPROC proc = GetProcAddress(dll, procname); check(proc != NULL);
        if (proc == NULL) { continue; }
        valid_checks(proc, i);
        for (size_t j = 0; j < sizeof bad / sizeof *bad; ++j) {
            const XLOPER12 *out = invoke(proc, i, bad[j], 0.717, 0.8);
            check(out->xltype == xltypeErr && out->val.err == xlerrNum);
        }
        if (i >= 2) { const XLOPER12 *out = invoke(proc, i, 2.0, NAN, 0.8); check(out->xltype == xltypeErr && out->val.err == xlerrNum); }
        if (i == 3) { const XLOPER12 *out = invoke(proc, i, 2.0, 0.717, -1.0); check(out->xltype == xltypeErr && out->val.err == xlerrNum); }
    }
}
#include "replay.c" // NOLINT(bugprone-suspicious-include): The gate builds the harness as one translation unit.
/* The fixed gate builds one translation unit; name the additional test unit here. */
#define XLL_DOCUMENT_TESTS "docs.c"
#include XLL_DOCUMENT_TESTS
int main(int argc, char **argv) {
    /* Independent host numbers catch a matching mistake in both callers. */
    check(xlFree == 0x4000 && xlCoerce == 0x4002 && xlGetName == 0x4009 && xlfRegister == 149);
    WCHAR path[1024];
    if (argc < 2 || MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { printf("LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    Auto open = (Auto)(void (*)(void))GetProcAddress(dll, "xlAutoOpen");
    Auto close = (Auto)(void (*)(void))GetProcAddress(dll, "xlAutoClose");
    Info info = (Info)(void (*)(void))GetProcAddress(dll, "xlAddInManagerInfo12");
    check(open != NULL && close != NULL && info != NULL);
    if (open != NULL) { check(open() == 1); }
    for (size_t i = 0; i < 37; ++i) { check(seen[i] == 1); }
    check(frees == 1);
    if (open != NULL) {
        for (callback_mode = 1; callback_mode <= 3; ++callback_mode) { check(open() == 0); }
        callback_mode = 0; check(frees == 3);
    }
    numeric_checks(dll);
    check(docs_check(dll) == 0);
    check(argc >= 3 && replay(dll, argv[2]) == 0);
    if (info != NULL) {
        XLOPER12 action = {.val.num = 1.0, .xltype = xltypeNum};
        check(text_is(info(&action), "ricemath cubiceos"));
        action.val.num = 2.0; check(info(&action)->xltype == xltypeErr);
    }
    if (close != NULL) { check(close() == 1); }
    check(FreeLibrary(dll) != 0);
    printf("XLL harness: 37 registrations, numeric bits and invalid inputs; %d failures\n", failures);
    return failures != 0;
}
