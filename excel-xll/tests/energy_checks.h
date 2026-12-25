/* Included by the harness, which the gate builds as one translation unit.
 * Replays tests/data/flash_energy.tsv, critical_replay.tsv and envelope.tsv (read in place) through the seven
 * UDFs ph_flash, ps_flash, critical_point, critical_point_from, phase_envelope, phase_envelope_with_options and
 * full_phase_envelope at the tolerances of the Rust tests, and gives each one invalid input.
 * The components of each case come from tests/fixtures/cases.tsv. */
typedef XLOPER12 *(WINAPI *Fn_QQQQBBBB)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, double, double, double, double);
typedef XLOPER12 *(WINAPI *Fn_QQBBBB)(const XLOPER12 *, const XLOPER12 *, double, double, double, double);
typedef XLOPER12 *(WINAPI *Fn_QQ)(const XLOPER12 *, const XLOPER12 *);
typedef struct { double tc[4]; double pc[4]; double omega[4]; double kij[16]; double z[4]; size_t n; size_t nkij; } EnergyCase;
static size_t e_split(char *line, char sep, char **f, size_t cap) {
    size_t n = 0; char *cursor = line;
    while (n < cap) {
        f[n++] = cursor; char *at = strchr(cursor, sep);
        if (at == NULL) { break; }
        *at = '\0'; cursor = at + 1;
    }
    return n;
}
static size_t e_numbers(const char *text, char sep, double *out, size_t cap) {
    char copy[1024]; char *f[64]; (void)snprintf(copy, sizeof copy, "%s", text);
    size_t n = e_split(copy, sep, f, cap < 64 ? cap : 64);
    for (size_t i = 0; i < n; ++i) { out[i] = strtod(f[i], NULL); }
    return n;
}
static int e_load_case(int code, EnergyCase *c) {
    FILE *file = fopen("tests/fixtures/cases.tsv", "r"); if (file == NULL) { puts("cannot open tests/fixtures/cases.tsv"); return 0; }
    static char line[4096]; char *f[3]; double dummy[16]; memset(c, 0, sizeof *c);
    while (fgets(line, sizeof line, file) != NULL) {
        line[strcspn(line, "\r\n")] = '\0';
        if (line[0] == '#' || e_split(line, '\t', f, 3) != 3 || (int)strtol(f[0], NULL, 10) != code) { continue; }
        if (strcmp(f[1], "tc") == 0) { c->n = e_numbers(f[2], ',', c->tc, 4); }
        if (strcmp(f[1], "pc") == 0) { (void)e_numbers(f[2], ',', c->pc, 4); }
        if (strcmp(f[1], "omega") == 0) { (void)e_numbers(f[2], ',', c->omega, 4); }
        if (strcmp(f[1], "kij") == 0 && strcmp(f[2], "-") != 0) { c->nkij = e_numbers(f[2], ',', c->kij, 16); }
        if (strcmp(f[1], "x") == 0) { (void)e_numbers(f[2], ',', c->z, 4); }
    }
    (void)dummy; (void)fclose(file); return c->n > 0 && c->n <= 4;
}
/* The mixture range: family, count, components, interaction count, interactions. */
static size_t e_mix(const EnergyCase *c, double family, double *out) {
    size_t at = 0; out[at++] = family; out[at++] = (double)c->n;
    for (size_t i = 0; i < c->n; ++i) { out[at++] = c->tc[i]; out[at++] = c->pc[i]; out[at++] = c->omega[i]; }
    out[at++] = (double)c->nkij;
    for (size_t i = 0; i < c->nkij; ++i) { out[at++] = c->kij[i]; }
    return at;
}
static int e_close(double got, double want, double rel, double floor_abs) { return fabs(got - want) <= floor_abs + rel * fabs(want); }
static int e_row_close(const XLOPER12 *out, size_t first, const double *want, size_t n, double rel, double floor_abs) {
    if (out->xltype != xltypeMulti) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        const XLOPER12 *cell = &out->val.array.lparray[first + i];
        if (cell->xltype != xltypeNum || !e_close(cell->val.num, want[i], rel, floor_abs)) { return 0; }
    }
    return 1;
}
static void e_flash_replay(HMODULE dll, unsigned *rows) {
    FILE *file = fopen("tests/data/flash_energy.tsv", "r"); if (file == NULL) { puts("cannot open flash_energy.tsv"); ++failures; return; }
    static char line[8192]; char *f[16]; unsigned bad = 0;
    FARPROC ph = need(dll, "ph_flash"); FARPROC ps = need(dll, "ps_flash"); if (ph == NULL || ps == NULL) { (void)fclose(file); return; }
    while (fgets(line, sizeof line, file) != NULL) {
        line[strcspn(line, "\r\n")] = '\0';
        if (line[0] == '#' || strncmp(line, "function\t", 9) == 0 || e_split(line, '\t', f, 16) != 13) { continue; }
        EnergyCase c; if (!e_load_case((int)strtol(f[2], NULL, 10), &c)) { ++bad; continue; }
        double mix[64]; double coef[12]; double ref[16]; XLOPER12 cm[64]; XLOPER12 cz[4]; XLOPER12 cc[12]; XLOPER12 cr[16];
        for (size_t i = 0; i < c.n; ++i) {
            const double cp[3] = {30.0 + 5.0 * (double)i, 0.01, 0.00001}; const double rf[4] = {300.0, 1e5, 100.0 * (double)i, (double)i};
            memcpy(coef + 3 * i, cp, sizeof cp); memcpy(ref + 4 * i, rf, sizeof rf);
        }
        size_t mn = e_mix(&c, strtod(f[1], NULL), mix); double t = strtod(f[4], NULL);
        XLOPER12 qm = operand(mix, mn, cm); XLOPER12 qz = operand(c.z, c.n, cz); XLOPER12 qc = operand(coef, 3 * c.n, cc); XLOPER12 qr = operand(ref, 4 * c.n, cr);
        const XLOPER12 *out = ((Fn_QQQQBBBB)(void (*)(void))(strcmp(f[0], "ph_flash") == 0 ? ph : ps))(&qm, &qz, &qc, &qr, strtod(f[5], NULL), strtod(f[6], NULL), 0.95 * t, 1.05 * t);
        double want_x[4]; double want_y[4]; double head[4] = {t, strtod(f[8], NULL), strtod(f[9], NULL), strtod(f[10], NULL)};
        int ok = e_numbers(f[11], '~', want_x, 4) == c.n && e_numbers(f[12], '~', want_y, 4) == c.n && out->xltype == xltypeMulti;
        ok = ok && e_row_close(out, 0, head, 1, 2e-8, 1e-8) && e_row_close(out, 2, head + 1, 3, 2e-8, 1e-8);
        ok = ok && e_row_close(out, 6, want_x, c.n, 2e-8, 1e-8) && e_row_close(out, 6 + c.n, want_y, c.n, 2e-8, 1e-8);
        if (!ok && bad++ < 10U) { printf("energy flash row differs: %s case %s t %s\n", f[0], f[2], f[4]); }
        ++*rows;
    }
    (void)fclose(file); failures += bad != 0;
}
/* 0 critical_point, 1 critical_point_from, 2 full_phase_envelope, -1 another function. */
static int e_critical_kind(const char *name) {
    if (strcmp(name, "critical_point") == 0) { return 0; }
    if (strcmp(name, "critical_point_from") == 0) { return 1; }
    return strcmp(name, "full_phase_envelope") == 0 ? 2 : -1;
}
/* Call the function of the kind; the index of the row that holds the critical point goes to first. */
static const XLOPER12 *e_critical_call(int kind, const FARPROC *fn, const XLOPER12 *qm, const XLOPER12 *qz, const double *want, size_t *first) {
    *first = 0;
    if (kind == 0) { return ((Fn_QQ)(void (*)(void))fn[0])(qm, qz); }
    if (kind == 1) { return ((Fn_QQBB)(void (*)(void))fn[1])(qm, qz, 1.01 * want[0], 1.01 * want[2]); }
    const XLOPER12 *out = ((Fn_QQBBB)(void (*)(void))fn[2])(qm, qz, 250.0, 1.0 / 32.0, 400.0);
    if (out->xltype == xltypeMulti) { *first = (size_t)(out->val.array.rows - 1) * (size_t)out->val.array.columns; }
    return out;
}
static void e_critical_replay(HMODULE dll, unsigned *rows) {
    FILE *file = fopen("tests/data/critical_replay.tsv", "r"); if (file == NULL) { puts("cannot open critical_replay.tsv"); ++failures; return; }
    static char line[8192]; char *f[8]; unsigned bad = 0;
    const FARPROC fns[3] = {need(dll, "critical_point"), need(dll, "critical_point_from"), need(dll, "full_phase_envelope")};
    if (fns[0] == NULL || fns[1] == NULL || fns[2] == NULL) { (void)fclose(file); return; }
    while (fgets(line, sizeof line, file) != NULL) {
        line[strcspn(line, "\r\n")] = '\0';
        if (line[0] == '#' || e_split(line, '\t', f, 8) != 6) { continue; }
        int kind = e_critical_kind(f[0]);
        EnergyCase c; int code = (int)strtol(f[2], NULL, 10);
        if (kind < 0 || (kind == 2 && code != 2)) { continue; }
        if (!e_load_case(code, &c)) { ++bad; continue; }
        double mix[64]; XLOPER12 cm[64]; XLOPER12 cz[4]; double want[3] = {strtod(f[3], NULL), strtod(f[4], NULL), strtod(f[5], NULL)};
        size_t mn = e_mix(&c, strtod(f[1], NULL), mix); XLOPER12 qm = operand(mix, mn, cm); XLOPER12 qz = operand(c.z, c.n, cz);
        size_t first = 0; const XLOPER12 *out = e_critical_call(kind, fns, &qm, &qz, want, &first);
        if (!e_row_close(out, first, want, 3, 1e-5, 0.0) && bad++ < 10U) { printf("energy critical row differs: %s family %s case %s\n", f[0], f[1], f[2]); }
        ++*rows;
    }
    (void)fclose(file); failures += bad != 0;
}
/* Compare the point of an envelope table with the numbers of the reference row. */
static int e_envelope_row_ok(const XLOPER12 *out, const EnergyCase *c, size_t k, const double *want, size_t nw) {
    if (out->xltype != xltypeMulti || nw != 2 + c->n || k >= (size_t)out->val.array.rows || out->val.array.columns != (int32_t)(4 + c->n)) { return 0; }
    const size_t cols = (size_t)out->val.array.columns; double got[6];
    got[0] = out->val.array.lparray[k * cols].val.num; got[1] = out->val.array.lparray[k * cols + 1].val.num;
    for (size_t j = 0; j < c->n; ++j) { got[2 + j] = out->val.array.lparray[k * cols + 4 + j].val.num; }
    int ok = 1;
    for (size_t j = 0; j < nw; ++j) { ok = ok && e_close(got[j], want[j], 32768.0 * DBL_EPSILON, 0.0); }
    return ok;
}
static void e_envelope_replay(HMODULE dll, unsigned *rows) {
    FILE *file = fopen("tests/data/envelope.tsv", "r"); if (file == NULL) { puts("cannot open envelope.tsv"); ++failures; return; }
    static char line[8192]; char *f[10]; unsigned bad = 0; EnergyCase c;
    FARPROC pe = need(dll, "phase_envelope"); FARPROC po = need(dll, "phase_envelope_with_options");
    if (pe == NULL || po == NULL || !e_load_case(2, &c)) { ++failures; (void)fclose(file); return; }
    while (fgets(line, sizeof line, file) != NULL) {
        line[strcspn(line, "\r\n")] = '\0';
        if (line[0] == '#' || strncmp(line, "function\t", 9) == 0 || e_split(line, '\t', f, 10) < 8 || strcmp(f[4], "64") != 0) { continue; }
        double mix[64]; XLOPER12 cm[64]; XLOPER12 cz[4]; double want[8];
        size_t mn = e_mix(&c, strtod(f[1], NULL), mix); XLOPER12 qm = operand(mix, mn, cm); XLOPER12 qz = operand(c.z, c.n, cz);
        const XLOPER12 *out = strcmp(f[0], "phase_envelope") == 0
            ? ((Fn_QQB)(void (*)(void))pe)(&qm, &qz, 180.0)
            : ((Fn_QQBBBB)(void (*)(void))po)(&qm, &qz, 180.0, strtod(f[3], NULL), 1.0 / 32.0, 8.0);
        size_t k = (size_t)strtoul(f[5], NULL, 10); size_t nw = e_numbers(f[7], ',', want, 8);
        int ok = e_envelope_row_ok(out, &c, k, want, nw);
        if (!ok && bad++ < 10U) { printf("energy envelope row differs: %s index %s\n", f[0], f[5]); }
        ++*rows;
    }
    (void)fclose(file); failures += bad != 0;
}
/* One invalid input for each function: the caller gets #NUM! and the process goes on. */
static void e_invalid(HMODULE dll) {
    const double mix[] = {2.0, 2.0, 190.564, 4599200.0, 0.01142, 425.125, 3796000.0, 0.201, 0.0};
    const double z[] = {0.5, 0.5}; const double zero[] = {0.0, 0.0}; const double coef[] = {30.0, 0.01, 1e-5, 35.0, 0.01, 1e-5};
    const double short_ref[] = {300.0, 1e5, 0.0, 0.0};
    XLOPER12 cm[9]; XLOPER12 cz[2]; XLOPER12 c0[2]; XLOPER12 cc[6]; XLOPER12 cr[4];
    XLOPER12 qm = operand(mix, 9, cm); XLOPER12 qz = operand(z, 2, cz); XLOPER12 q0 = operand(zero, 2, c0);
    XLOPER12 qc = operand(coef, 6, cc); XLOPER12 qr = operand(short_ref, 4, cr);
    const XLOPER12 *out[7];
    out[0] = ((Fn_QQQQBBBB)(void (*)(void))need(dll, "ph_flash"))(&qm, &qz, &qc, &qr, 1e5, 1.0, 250.0, 400.0);
    out[1] = ((Fn_QQQQBBBB)(void (*)(void))need(dll, "ps_flash"))(&qm, &qz, &qc, &qr, -1.0, 1.0, 250.0, 400.0);
    out[2] = ((Fn_QQ)(void (*)(void))need(dll, "critical_point"))(&qm, &q0);
    out[3] = ((Fn_QQBB)(void (*)(void))need(dll, "critical_point_from"))(&qm, &qz, -1.0, 1e-4);
    out[4] = ((Fn_QQB)(void (*)(void))need(dll, "phase_envelope"))(&qm, &qz, -1.0);
    out[5] = ((Fn_QQBBBB)(void (*)(void))need(dll, "phase_envelope_with_options"))(&qm, &qz, 180.0, 0.0, 0.0, 8.0);
    out[6] = ((Fn_QQBBB)(void (*)(void))need(dll, "full_phase_envelope"))(&qm, &qz, 250.0, 1.0 / 32.0, 0.0);
    for (size_t i = 0; i < 7U; ++i) {
        if (!(out[i]->xltype == xltypeErr && out[i]->val.err == xlerrNum)) { printf("energy invalid input %u did not give #NUM!\n", (unsigned)i); ++failures; }
    }
    const XLOPER12 bad_text = {.val.str = NULL, .xltype = xltypeNil};
    const XLOPER12 *o = ((Fn_QQ)(void (*)(void))need(dll, "critical_point"))(&bad_text, &qz);
    check(o->xltype == xltypeErr);
}
static void energy_checks(HMODULE dll) {
    unsigned rows = 0;
    e_flash_replay(dll, &rows); e_critical_replay(dll, &rows); e_envelope_replay(dll, &rows); e_invalid(dll);
    printf("XLL energy: %u reference rows\n", rows);
    check(rows > 100U);
}
