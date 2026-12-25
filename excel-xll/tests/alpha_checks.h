/* Included by the harness, which the gate builds as one translation unit.
 * Checks the twelve alpha, excess-Gibbs, kij and stable-flash UDFs.
 * The alpha rows come from tests/data/alpha.tsv (read in place) at the tolerance of tests/alpha.rs (1e-9). */
typedef XLOPER12 *(WINAPI *Fn_QBB)(const XLOPER12 *, double, double);
typedef XLOPER12 *(WINAPI *Fn_QQB)(const XLOPER12 *, const XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Fn_QQBB)(const XLOPER12 *, const XLOPER12 *, double, double);
typedef XLOPER12 *(WINAPI *Fn_QQBBB)(const XLOPER12 *, const XLOPER12 *, double, double, double);
typedef XLOPER12 *(WINAPI *Fn_QQQBB)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, double, double);
typedef XLOPER12 *(WINAPI *Fn_QQQBBB)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, double, double, double);
typedef XLOPER12 *(WINAPI *Fn_QQQBBBB)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, double, double, double, double);
typedef XLOPER12 *(WINAPI *Fn_BBBB)(double, double, double, double);
typedef XLOPER12 *(WINAPI *Fn_QBBBB)(const XLOPER12 *, double, double, double, double);
#define ALPHA_CAP 64
typedef struct {
    double form[4]; double comps[3 * 3]; double x[3]; double kij; size_t n;
    double t; double arg; double phase; size_t idx; double want; int family;
} AlphaRow;
static size_t split_numbers(const char *text, char sep, char inner, double *out, size_t cap) {
    size_t n = 0; const char *cursor = text;
    while (*cursor != '\0' && n < cap) {
        char *end = NULL; out[n++] = strtod(cursor, &end);
        if (end == cursor) { return cap + 1; }
        cursor = end; if (*cursor == sep || *cursor == inner) { ++cursor; }
    }
    return n;
}
static double form_code(const char *text) {
    if (strcmp(text, "rk") == 0) { return 0.0; }
    return strcmp(text, "twu") == 0 ? 1.0 : 2.0;
}
static int alpha_row(char *line, AlphaRow *row, char *name, size_t name_cap) {
    char *f[14]; char *cursor = line;
    for (size_t i = 0; i < 14; ++i) {
        f[i] = cursor; char *sep = strchr(cursor, i == 13 ? '\n' : '\t');
        if (sep == NULL) { if (i != 13) { return 0; } } else { *sep = '\0'; cursor = sep + 1; }
    }
    (void)snprintf(name, name_cap, "%s", f[0]);
    row->family = strcmp(f[1], "Srk") == 0 ? 1 : 2;
    row->form[0] = form_code(f[2]); row->form[1] = strtod(f[3], NULL); row->form[2] = strtod(f[4], NULL); row->form[3] = strtod(f[5], NULL);
    size_t nc = split_numbers(f[6], ';', ':', row->comps, 9);
    size_t nx = split_numbers(f[7], ';', ';', row->x, 3);
    row->n = nc / 3; row->kij = strtod(f[8], NULL); row->t = strtod(f[9], NULL);
    row->arg = strcmp(f[10], "-") == 0 ? 0.0 : strtod(f[10], NULL);
    row->phase = strcmp(f[11], "Liquid") == 0 ? 0.0 : 1.0;
    row->idx = (size_t)strtoul(f[12], NULL, 10); row->want = strtod(f[13], NULL);
    return nc % 3 == 0 && nc >= 3 && nx == row->n;
}
static int close_to(double got, double want, double tol) {
    double scale = fabs(want) > 1e-3 ? fabs(want) : 1e-3;
    return fabs(got - want) <= tol * scale;
}
static double cell_at(const XLOPER12 *out, size_t idx, int *ok) {
    if (out->xltype == xltypeNum && idx == 0) { return out->val.num; }
    if (out->xltype == xltypeMulti && idx < (size_t)out->val.array.columns && out->val.array.lparray[idx].xltype == xltypeNum) { return out->val.array.lparray[idx].val.num; }
    *ok = 0; return 0.0;
}
static FARPROC need(HMODULE dll, const char *name) {
    char procname[80]; (void)snprintf(procname, sizeof procname, "xll_%s", name);
    FARPROC proc = GetProcAddress(dll, procname);
    if (proc == NULL) { printf("missing export %s\n", procname); ++failures; }
    return proc;
}
static XLOPER12 *alpha_call(HMODULE dll, const char *name, const AlphaRow *row) {
    XLOPER12 c0[32]; XLOPER12 c1[32]; XLOPER12 c2[32]; XLOPER12 c3[32]; XLOPER12 c4[32]; XLOPER12 c5[32];
    const double pure_form[5] = {(double)row->family, row->form[0], row->form[1], row->form[2], row->form[3]};
    double mix[2 + 9 + 1 + 9] = {(double)row->family, (double)row->n};
    memcpy(mix + 2, row->comps, 3 * row->n * sizeof(double));
    size_t at = 2 + 3 * row->n; mix[at++] = (double)(row->n * row->n);
    for (size_t i = 0; i < row->n; ++i) { for (size_t j = 0; j < row->n; ++j) { mix[at++] = i == j ? 0.0 : row->kij; } }
    double forms[12]; for (size_t i = 0; i < row->n; ++i) { memcpy(forms + 4 * i, row->form, sizeof row->form); }
    FARPROC proc = need(dll, name); if (proc == NULL) { return NULL; }
    XLOPER12 form = operand(row->form, 4, c0); XLOPER12 pure = operand(pure_form, 5, c1); XLOPER12 comp = operand(row->comps, 3, c2);
    XLOPER12 mixq = operand(mix, at, c3); XLOPER12 formsq = operand(forms, 4 * row->n, c4);
    XLOPER12 xq = operand(row->x, row->n, c5);
    void (*p)(void) = (void (*)(void))proc;
    if (strcmp(name, "alpha_derivs") == 0) { return ((Fn_QBB)p)(&form, row->comps[0], row->t); }
    if (strcmp(name, "pure_a_derivs") == 0) { return ((Fn_QQB)p)(&pure, &comp, row->t); }
    if (strcmp(name, "pressure_alpha") == 0) { return ((Fn_QQBB)p)(&pure, &comp, row->t, row->arg); }
    if (strcmp(name, "z_alpha") == 0 || strcmp(name, "ln_phi_alpha") == 0) { return ((Fn_QQBBB)p)(&pure, &comp, row->t, row->arg, row->phase); }
    if (strcmp(name, "mixture_pressure_alpha") == 0) { return ((Fn_QQQBB)p)(&mixq, &formsq, &xq, row->t, row->arg); }
    return ((Fn_QQQBBB)p)(&mixq, &formsq, &xq, row->t, row->arg, row->phase);
}
static const char *const alpha_functions[] = {"alpha_derivs", "pure_a_derivs", "pressure_alpha", "z_alpha", "ln_phi_alpha", "mixture_pressure_alpha", "mixture_z_alpha", "mixture_ln_phi_alpha"};
/* Returns the function index of a row name, or 8 when the name is not one of the eight. */
static size_t alpha_index(const char *name) {
    size_t k = 0;
    while (k < 8 && strcmp(name, alpha_functions[k]) != 0) { ++k; }
    return k;
}
/* Returns 1 when the row matches the reference value. */
static int alpha_row_ok(HMODULE dll, const char *name, const AlphaRow *row) {
    const XLOPER12 *out = alpha_call(dll, name, row); int ok = out != NULL;
    double got = ok ? cell_at(out, row->idx, &ok) : 0.0;
    if (ok && close_to(got, row->want, 1e-9)) { return 1; }
    printf("alpha row differs: %s idx %u got %.17g want %.17g\n", name, (unsigned)row->idx, got, row->want);
    return 0;
}
static unsigned alpha_missing(const unsigned *rows) {
    unsigned bad = 0;
    for (size_t k = 0; k < 8; ++k) {
        if (rows[k] == 0) { printf("no rows for %s\n", alpha_functions[k]); ++bad; }
    }
    return bad;
}
static void alpha_replay(HMODULE dll) {
    unsigned rows[8] = {0}; unsigned bad = 0;
    FILE *file = fopen("tests/data/alpha.tsv", "r");
    if (file == NULL) { puts("cannot open tests/data/alpha.tsv"); ++failures; return; }
    static char line[4096]; AlphaRow row; char name[64];
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || strncmp(line, "function", 8) == 0) { continue; }
        if (!alpha_row(line, &row, name, sizeof name)) { ++bad; continue; }
        size_t k = alpha_index(name);
        if (k == 8) { continue; }
        if (!alpha_row_ok(dll, name, &row)) { ++bad; }
        ++rows[k];
    }
    (void)fclose(file);
    bad += alpha_missing(rows);
    printf("XLL alpha rows: %u %u %u %u %u %u %u %u, %u differences\n", rows[0], rows[1], rows[2], rows[3], rows[4], rows[5], rows[6], rows[7], bad);
    check(bad == 0);
}
static int is_num_error(const XLOPER12 *out) { return out != NULL && out->xltype == xltypeErr && out->val.err == xlerrNum; }
static int same_cells(const XLOPER12 *out, const double *want, size_t n) {
    if (n == 1) { return out->xltype == xltypeNum && same_bits(out->val.num, want[0]); }
    if (out->xltype != xltypeMulti || out->val.array.columns != (int32_t)n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (out->val.array.lparray[i].xltype != xltypeNum || !same_bits(out->val.array.lparray[i].val.num, want[i])) { return 0; } }
    return 1;
}
/* Three functions have no row in tests/data/alpha.tsv. Each is compared bit for bit with its C export,
 * which tests/mixing_ge.rs and tests/flash_stable.rs prove against the reference files. */
static void other_checks(HMODULE dll) {
    XLOPER12 c0[32]; XLOPER12 c1[32]; XLOPER12 c2[32]; XLOPER12 c3[32]; XLOPER12 c4[32];
    const double comps[6] = {190.6, 4.6e6, 0.011, 425.1, 3.8e6, 0.2};
    const double ka[4] = {0.0, 0.01, 0.01, 0.0}; const double kb[4] = {0.0, 1e-5, 1e-5, 0.0}; const double kc[4] = {0.0, 0.5, 0.5, 0.0};
    double kall[12]; memcpy(kall, ka, sizeof ka); memcpy(kall + 4, kb, sizeof kb); memcpy(kall + 8, kc, sizeof kc);
    const double x[2] = {0.3, 0.7}; const double lg[2] = {0.3 * 0.7 * 0.7, 0.3 * 0.3 * 0.3};
    double head[8] = {1.0, 1.0}; memcpy(head + 2, comps, sizeof comps);
    const double xl[4] = {x[0], x[1], lg[0], lg[1]};
    XLOPER12 qh = operand(head, 8, c0); XLOPER12 qk = operand(kall, 12, c1); XLOPER12 qx = operand(xl, 4, c2);
    rm_cubiceos_component cc[2] = {{190.6, 4.6e6, 0.011}, {425.1, 3.8e6, 0.2}};
    double want[4] = {0}; int32_t code;
    FARPROC proc = need(dll, "ge_params");
    code = rm_cubiceos_ge_params(1, 1, cc, 2, ka, kb, kc, 4, x, 2, 300.0, 0.21, lg, 2, want, NULL);
    if (proc != NULL) { const XLOPER12 *out = ((Fn_QQQBB)(void (*)(void))proc)(&qh, &qk, &qx, 300.0, 0.21); check(code == 0 && same_cells(out, want, 2)); }
    proc = need(dll, "ge_ln_phi");
    code = rm_cubiceos_ge_ln_phi(1, 1, cc, 2, ka, kb, kc, 4, x, 2, 300.0, 1e6, 1, 0.21, lg, 2, want, 2, NULL);
    if (proc != NULL) { const XLOPER12 *out = ((Fn_QQQBBBB)(void (*)(void))proc)(&qh, &qk, &qx, 300.0, 1e6, 1.0, 0.21); check(code == 0 && same_cells(out, want, 2)); }
    /* kij = A + B t + C / t of the pair (0, 1) at 300 K. */
    double k1[1] = {0.0};
    proc = need(dll, "kij_value");
    code = rm_cubiceos_kij_value(2, ka, kb, kc, 4, 0, 1, 300.0, k1, NULL);
    if (proc != NULL) {
        const XLOPER12 *out = ((Fn_QBBBB)(void (*)(void))proc)(&qk, 2.0, 0.0, 1.0, 300.0);
        check(code == 0 && same_cells(out, k1, 1) && close_to(k1[0], 0.01 + 1e-5 * 300.0 + 0.5 / 300.0, 1e-12));
        check(is_num_error(((Fn_QBBBB)(void (*)(void))proc)(&qk, 2.0, 0.0, 5.0, 300.0)) || is_num_error(((Fn_QBBBB)(void (*)(void))proc)(&qk, 2.0, 0.0, -1.0, 300.0)));
    }
    /* pt_flash_stable: same inputs and layout as pt_flash. */
    double mix[2 + 6 + 1 + 4] = {1.0, 2.0, 190.6, 4.6e6, 0.011, 425.1, 3.8e6, 0.2, 4.0, 0.0, 0.0, 0.0, 0.0};
    const double z[2] = {0.5, 0.5}; double fx[2] = {0}; double fy[2] = {0}; rm_cubiceos_mixture m = {0};
    rm_cubiceos_component mc[2] = {{190.6, 4.6e6, 0.011}, {425.1, 3.8e6, 0.2}}; rm_cubiceos_flash flash = {0};
    m.comps = mc; m.comps_len = 2; m.kij = mix + 9; m.kij_len = 4; m.family = 1;
    code = rm_cubiceos_pt_flash_stable(&m, z, 2, 300.0, 5e5, fx, fy, 2, &flash, NULL);
    XLOPER12 qm = operand(mix, 13, c3); XLOPER12 qz = operand(z, 2, c4);
    proc = need(dll, "pt_flash_stable");
    if (proc != NULL) {
        const double w[9] = {(double)flash.phase, flash.v, flash.z_liquid, flash.z_vapor, (double)flash.iterations, fx[0], fx[1], fy[0], fy[1]};
        const XLOPER12 *out = ((Fn_QQBB)(void (*)(void))proc)(&qm, &qz, 300.0, 5e5);
        check(code == 0 && same_cells(out, w, 9));
        check(is_num_error(((Fn_QQBB)(void (*)(void))proc)(&qm, &qz, 300.0, -1.0)));
    }
    /* reduced: the XLL takes mixture a and b as numbers; compare with the C export. */
    const rm_cubiceos_mix_params mp = {1.08182423974054, 5.41847727488763e-05, 0.0}; rm_cubiceos_reduced_values rv = {0};
    code = rm_cubiceos_reduced(&mp, 250.0, 3e6, &rv, NULL);
    proc = need(dll, "reduced");
    if (proc != NULL) {
        const double w[2] = {rv.a, rv.b};
        const XLOPER12 *out = ((Fn_BBBB)(void (*)(void))proc)(mp.a, mp.b, 250.0, 3e6);
        check(code == 0 && same_cells(out, w, 2));
        check(is_num_error(((Fn_BBBB)(void (*)(void))proc)(mp.a, mp.b, -250.0, 3e6)));
    }
}
static void invalid_checks(HMODULE dll) {
    XLOPER12 c0[32]; XLOPER12 c1[32]; XLOPER12 c2[32]; XLOPER12 c3[32]; XLOPER12 c4[32]; XLOPER12 c5[32]; XLOPER12 c6[32];
    const double bad_form[4] = {7.0, 0.0, 0.0, 0.0}; const double pure[5] = {1.0, 7.0, 0.0, 0.0, 0.0}; const double comp[3] = {190.6, 4.6e6, 0.011};
    const double mix[2 + 3 + 1 + 1] = {1.0, 1.0, 190.6, 4.6e6, 0.011, 1.0, 0.0}; const double forms[4] = {7.0, 0.0, 0.0, 0.0}; const double x[1] = {1.0};
    const double odd[2] = {1.0, 2.0};
    XLOPER12 qf = operand(bad_form, 4, c0); XLOPER12 qp = operand(pure, 5, c1); XLOPER12 qc = operand(comp, 3, c2);
    XLOPER12 qm = operand(mix, 7, c3); XLOPER12 qfo = operand(forms, 4, c4); XLOPER12 qx = operand(x, 1, c5); XLOPER12 qo = operand(odd, 2, c6);
    void (*p)(void);
    p = (void (*)(void))need(dll, "alpha_derivs"); if (p != NULL) { check(is_num_error(((Fn_QBB)p)(&qf, 190.0, 200.0))); }
    p = (void (*)(void))need(dll, "pure_a_derivs"); if (p != NULL) { check(is_num_error(((Fn_QQB)p)(&qp, &qc, 200.0))); }
    p = (void (*)(void))need(dll, "pressure_alpha"); if (p != NULL) { check(is_num_error(((Fn_QQBB)p)(&qp, &qc, 200.0, 1e-3))); }
    p = (void (*)(void))need(dll, "z_alpha"); if (p != NULL) { check(is_num_error(((Fn_QQBBB)p)(&qp, &qc, 200.0, 1e5, 1.0))); }
    p = (void (*)(void))need(dll, "ln_phi_alpha"); if (p != NULL) { check(is_num_error(((Fn_QQBBB)p)(&qp, &qc, 200.0, 1e5, 1.0))); }
    p = (void (*)(void))need(dll, "mixture_pressure_alpha"); if (p != NULL) { check(is_num_error(((Fn_QQQBB)p)(&qm, &qfo, &qx, 200.0, 1e-3))); }
    p = (void (*)(void))need(dll, "mixture_z_alpha"); if (p != NULL) { check(is_num_error(((Fn_QQQBBB)p)(&qm, &qfo, &qx, 200.0, 1e5, 1.0))); }
    p = (void (*)(void))need(dll, "mixture_ln_phi_alpha"); if (p != NULL) { check(is_num_error(((Fn_QQQBBB)p)(&qm, &qfo, &qx, 200.0, 1e5, 1.0))); }
    p = (void (*)(void))need(dll, "ge_params"); if (p != NULL) { check(is_num_error(((Fn_QQQBB)p)(&qo, &qo, &qo, 300.0, 0.0))); }
    p = (void (*)(void))need(dll, "ge_ln_phi"); if (p != NULL) { check(is_num_error(((Fn_QQQBBBB)p)(&qo, &qo, &qo, 300.0, 1e5, 1.0, 0.0))); }
}
static void alpha_checks(HMODULE dll) { alpha_replay(dll); other_checks(dll); invalid_checks(dll); }
