/* Included by the harness: the gate links one test translation unit. */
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
    if (proc==NULL) { printf("missing rm_cubiceos_%s\n",replay_names[id]); return 1; }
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
static int replay(HMODULE dll, const char *path) {
    FILE *file=fopen(path,"r"); if (file==NULL) { puts("missing results file"); return 1; }
    char line[100000]; unsigned rows=0; unsigned skipped=0; unsigned differences=0; unsigned total=0;
    unsigned valid[37]={0}; unsigned end_count=0; int ended=0;
    while (fgets(line,sizeof line,file)!=NULL) {
        if (strncmp(line,"END ",4)==0) { char *end=NULL; unsigned long parsed=strtoul(line+4,&end,10); ended=(*end=='\n' && parsed<=UINT32_MAX); end_count=(unsigned)parsed; break; }
        ++total; char *f[8];
        if (!fields(line,f)) { ++differences; break; }
        if (strcmp(f[1],"f64")!=0) { ++skipped; continue; }
        ++rows; int bad=replay_row(dll,f,valid);
        if (bad && differences++<10) { printf("replay difference %s function %s\n",f[3],f[2]); }
    }
    int extra=fgetc(file); int io_error=ferror(file); (void)fclose(file);
    if (!ended || total!=end_count || extra!=EOF || io_error) { ++differences; }
    differences+=coverage(valid);
    printf("XLL replay: %u f64 rows, %u f32 skipped, %u differences\n",rows,skipped,differences);
    return differences!=0;
}
