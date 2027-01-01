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
#include <float.h>
#include <math.h>
#include <stdio.h>
#include <string.h>

static unsigned seen[78];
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
        ++seen[i]; check(text_is(args[0], "test.xll")); check(text_is(args[2], strcmp(names[i], "version") == 0 ? "Q$" : types[i]));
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
/* Replay tests live here so the fixed gate still builds one translation unit. */
#include <stdlib.h>
#include <inttypes.h>
static const char *const replay_names[] = {
"omega_a", "omega_b", "m_factor", "alpha", "pure_a", "pure_da_dt", "pure_b", "mixture_params", "mixture_d2a_dt2", "rachford_rice", "phase_compositions", "residual_enthalpy", "residual_entropy", "residual_gibbs", "z_roots", "z_phase", "pressure", "translated_volume", "ln_phi_shift", "wilson_k", "wilson_ln_k", "wilson_pressure", "wilson_bubble_pressure", "wilson_dew_pressure", "wilson_bubble_temperature", "wilson_dew_temperature", "wilson_vapor_fraction", "wilson_flash", "ln_phi", "tangent_plane_distance", "stability_test", "saturation_pressure", "saturation_z", "saturation_temperature", "bubble_pressure", "dew_pressure", "pt_flash"};

static size_t unpack(char *text, double *values, size_t capacity) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t n = 0; char *end = text;
    while (*end != '\0' && n < capacity) {
        char *start = end; uint64_t bits = strtoull(start, &end, 16);
        if (end - start != 16 || (*end != ',' && *end != '\0')) { return capacity + 1; }
        memcpy(&values[n++], &bits, sizeof bits);
        if (*end == ',') { ++end; }
    }
    return *end == '\0' ? n : capacity + 1;
}

static XLOPER12 operand(const double *v, size_t n, XLOPER12 *cells) {
    for (size_t i = 0; i < n; ++i) { cells[i] = (XLOPER12){.val.num=v[i], .xltype=xltypeNum}; }
    XLOPER12 out = {.xltype=xltypeMulti}; out.val.array.lparray=cells;
    out.val.array.rows=1; out.val.array.columns=(int32_t)n; return out;
}
/* The independent layout table follows native fixture function IDs. */
static const unsigned layout[37]={0,0,0,0,1,1,1,3,3,5,5,3,3,3,0,0,3,5,0,2,2,2,6,6,6,6,6,6,3,4,3,1,1,1,3,3,3};
static size_t decode_mix(const double *v, size_t count, XLOPER12 *q, XLOPER12 *cells, unsigned kind) {
    if (count<3 || !(v[1]>=1 && v[1]<=64)) { return SIZE_MAX; }
    size_t n=(size_t)v[1]; size_t offset=3+3*n;
    if (offset>count || !(v[offset-1]>=0 && v[offset-1]<=4096)) { return SIZE_MAX; }
    offset+=(size_t)v[offset-1]; size_t feeds=kind==4 ? 2*n : n;
    if (offset+feeds>count) { return SIZE_MAX; }
    q[0]=operand(v,offset,cells); q[1]=operand(v+offset,n,cells+offset);
    if (kind==4) { q[2]=operand(v+offset+n,n,cells+offset+n); }
    return offset+feeds;
}
static size_t decode_pair(const double *v, size_t count, XLOPER12 *q, XLOPER12 *cells, unsigned kind) {
    if (count<1 || !(v[0]>=1 && v[0]<=64)) { return SIZE_MAX; }
    size_t n=(size_t)v[0]; size_t first=kind==6 ? 3*n : n;
    if (1+first+n>count) { return SIZE_MAX; }
    q[0]=operand(v+1,first,cells); q[1]=operand(v+1+first,n,cells+first);
    return 1+first+n;
}
static XLOPER12 *replay_call(FARPROC proc, size_t id, const double *v, size_t count) {
    XLOPER12 cells[4355]; XLOPER12 q[3]={0}; double b[4]={0};
    size_t offset=0; size_t nb=0; unsigned kind=layout[id];
    if (kind==1) { if (count<1) { return NULL; } b[nb++]=v[offset++]; }
    if (kind==1 || kind==2) {
        if (offset+3>count) { return NULL; }
        q[0]=operand(v+offset,3,cells); offset+=3;
    }
    if (kind==3 || kind==4) { offset=decode_mix(v,count,q,cells,kind); }
    if (kind==5 || kind==6) { offset=decode_pair(v,count,q,cells,kind); }
    while (offset<count && nb<4) { b[nb++]=v[offset++]; }
    if (offset!=count) { return NULL; }
    switch (id) {
    case 0: case 1: return ((XLOPER12 *(WINAPI *)(double))(void (*)(void))proc)(b[0]);
    case 2: return ((XLOPER12 *(WINAPI *)(double, double))(void (*)(void))proc)(b[0], b[1]);
    case 3: case 14: case 18: return ((XLOPER12 *(WINAPI *)(double, double, double))(void (*)(void))proc)(b[0], b[1], b[2]);
    case 15: return ((XLOPER12 *(WINAPI *)(double, double, double, double))(void (*)(void))proc)(b[0], b[1], b[2], b[3]);
    case 6: return ((XLOPER12 *(WINAPI *)(double, const XLOPER12 *))(void (*)(void))proc)(b[0], &q[0]);
    case 4: case 5: case 31: case 32: case 33: return ((XLOPER12 *(WINAPI *)(double, const XLOPER12 *, double))(void (*)(void))proc)(b[0], &q[0], b[1]);
    case 21: return ((XLOPER12 *(WINAPI *)(const XLOPER12 *, double))(void (*)(void))proc)(&q[0], b[0]);
    case 19: case 20: return ((XLOPER12 *(WINAPI *)(const XLOPER12 *, double, double))(void (*)(void))proc)(&q[0], b[0], b[1]);
    case 9: return ((XLOPER12 *(WINAPI *)(const XLOPER12 *, const XLOPER12 *))(void (*)(void))proc)(&q[0], &q[1]);
    case 7: case 8: case 10: case 17: case 22: case 23: case 24: case 25: case 34: case 35: return ((XLOPER12 *(WINAPI *)(const XLOPER12 *, const XLOPER12 *, double))(void (*)(void))proc)(&q[0], &q[1], b[0]);
    case 16: case 26: case 27: case 30: case 36: return ((XLOPER12 *(WINAPI *)(const XLOPER12 *, const XLOPER12 *, double, double))(void (*)(void))proc)(&q[0], &q[1], b[0], b[1]);
    case 11: case 12: case 13: case 28: return ((XLOPER12 *(WINAPI *)(const XLOPER12 *, const XLOPER12 *, double, double, double))(void (*)(void))proc)(&q[0], &q[1], b[0], b[1], b[2]);
    case 29: return ((XLOPER12 *(WINAPI *)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, double, double))(void (*)(void))proc)(&q[0], &q[1], &q[2], b[0], b[1]);
    default: return NULL;
    }
}
static int different(const XLOPER12 *got, const double *want, size_t nw) {
    if (nw==1) { if (got->xltype!=xltypeNum || !same_bits(got->val.num,want[0])) { return 1; } }
    else {
        if (got->xltype!=xltypeMulti || got->val.array.rows!=1 || got->val.array.columns!=(int32_t)nw) { return 1; }
        for (size_t i=0;i<nw;++i) { const XLOPER12 *cell=&got->val.array.lparray[i]; if (cell->xltype!=xltypeNum || !same_bits(cell->val.num,want[i])) { return 1; } }
    }
    return 0;
}
static int replay_row(HMODULE dll, char **f, unsigned *valid) {
    char *end=NULL; unsigned long id=strtoul(f[2],&end,10);
    if (*end!='\0' || id>=37) { return 1; }
    char procname[80]; (void)snprintf(procname,sizeof procname,"xll_%s",replay_names[id]);
    FARPROC proc=GetProcAddress(dll,procname);
    if (proc==NULL) { return 1; }
    double args[4355]; double want[197];
    size_t na=unpack(f[4],args,4355); size_t nw=unpack(f[5],want,197);
    if (na>4355 || nw>197) { return 1; }
    const XLOPER12 *got=replay_call(proc,id,args,na);
    if (got==NULL) { return 1; }
    long status=strtol(f[6],&end,10);
    if (*end!='\0') { return 1; }
    if (status!=0) {
        int32_t kind=rm_cubiceos_error_kind((int32_t)status);
        return got->xltype!=xltypeErr || got->val.err!=(kind==1 || kind==2 ? xlerrNum : xlerrValue);
    }
    if (different(got,want,nw)) { return 1; }
    ++valid[id]; return 0;
}
static int fields(char *line, char **f) {
    char *cursor=line;
    for (size_t i=0;i<8;++i) { f[i]=cursor; char *sep=strchr(cursor,i==7 ? '\n' : '\t'); if (sep==NULL) { return 0; } *sep='\0'; cursor=sep+1; }
    return strcmp(f[0],"R")==0;
}
static unsigned coverage(const unsigned *valid) {
    unsigned missing=0;
    for (size_t i=0;i<37;++i) {
        int registered=0;
        for (size_t j=0;j<sizeof names/sizeof *names;++j) { if (strcmp(replay_names[i],names[j])==0) { registered=1; } }
        if (!registered || valid[i]==0) { printf("missing UDF coverage rm_cubiceos_%s\n",replay_names[i]); ++missing; }
    }
    return missing;
}
static int replay_extra(FILE *file) {
    if (ferror(file) != 0 || feof(file) != 0) { return EOF; }
    return fgetc(file);
}
static int replay(HMODULE dll, const char *path) {
    FILE *file=fopen(path,"r"); if (file==NULL) { puts("missing results file"); return 1; }
    char line[100000]; unsigned rows=0; unsigned skipped=0; unsigned differences=0; unsigned total=0;
    unsigned valid[37]={0}; unsigned end_count=0; int ended=0;
    while (fgets(line,sizeof line,file)!=NULL) {
        if (strncmp(line,"END ",4)==0) { char *end=NULL; unsigned long parsed=strtoul(line+4,&end,10); ended=(*end=='\n'); end_count=(unsigned)parsed; break; }
        ++total; char *f[8];
        if (!fields(line,f)) { ++differences; break; }
        if (strcmp(f[1],"f64")!=0) { ++skipped; continue; }
        ++rows; int bad=replay_row(dll,f,valid);
        if (bad && differences++<10) { printf("replay difference %s function %s\n",f[3],f[2]); }
    }
    int extra=replay_extra(file); int io_error=ferror(file); (void)fclose(file);
    if (!ended || total!=end_count || extra!=EOF || io_error) { ++differences; }
    differences+=coverage(valid);
    printf("XLL replay: %u f64 rows, %u f32 skipped, %u differences\n",rows,skipped,differences);
    return differences!=0;
}

#include "docs.h"
#include "alpha_checks.h"
#include "uncertain_checks.h"
#include "energy_checks.h"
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
    for (size_t i = 0; i < sizeof names / sizeof *names; ++i) { check(seen[i] == 1); }
    check(sizeof names / sizeof *names == 78);
    check(frees == 1);
    if (open != NULL) {
        for (callback_mode = 1; callback_mode <= 3; ++callback_mode) { check(open() == 0); }
        callback_mode = 0; check(frees == 3);
    }
    numeric_checks(dll);
    check(docs_check(dll) == 0);
    alpha_checks(dll);
    uncertain_checks(dll);
    energy_checks(dll);
    /* Given replay components, when validating a mixture, then status and version match native calls. */
    typedef XLOPER12 *(WINAPI *Validate)(const XLOPER12 *);
    typedef XLOPER12 *(WINAPI *Version)(void);
    Validate validate = (Validate)(void (*)(void))GetProcAddress(dll, "xll_mixture_check");
    Version version = (Version)(void (*)(void))GetProcAddress(dll, "xll_version");
    check(validate != NULL && version != NULL);
    if (version != NULL) { check(text_is(version(), rm_cubiceos_version())); }
    if (validate != NULL) {
        EnergyCase c = {0}; double values[40]; XLOPER12 cells[40];
        check(e_load_case(2, &c));
        size_t n = e_mix(&c, RM_CUBICEOS_FAMILY_PR, values);
        XLOPER12 input = operand(values, n, cells);
        const XLOPER12 *valid = validate(&input);
        check(valid->xltype == xltypeNum && valid->val.num == 0.0);
        cells[0].val.num = 9.0;
        check(validate(&input)->xltype == xltypeErr);
        check(validate(NULL)->xltype == xltypeErr);
    }
    check(argc >= 3 && replay(dll, argv[2]) == 0);
    if (info != NULL) {
        XLOPER12 action = {.val.num = 1.0, .xltype = xltypeNum};
        check(text_is(info(&action), "ricemath cubiceos"));
        action.val.num = 2.0; check(info(&action)->xltype == xltypeErr);
    }
    if (close != NULL) { check(close() == 1); }
    check(FreeLibrary(dll) != 0);
    printf("XLL harness: 78 registrations, numeric bits and invalid inputs; %d failures\n", failures);
    return failures != 0;
}
