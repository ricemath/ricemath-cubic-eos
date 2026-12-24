/* Included by the harness, which the gate builds as one translation unit.
 * The _U functions against tests/data/uncertain_reference.tsv, plus the edge rules. */
typedef XLOPER12 *(WINAPI *UQ3)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *);
typedef XLOPER12 *(WINAPI *UQ4)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, const XLOPER12 *);
typedef XLOPER12 *(WINAPI *UQ5)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, const XLOPER12 *);
typedef XLOPER12 *(WINAPI *UQ6)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, const XLOPER12 *,
                                const XLOPER12 *);
typedef XLOPER12 *(WINAPI *UQ8)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, const XLOPER12 *,
                                const XLOPER12 *, const XLOPER12 *, const XLOPER12 *);
typedef XLOPER12 *(WINAPI *UQ9)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, const XLOPER12 *,
                                const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, const XLOPER12 *);
static XLOPER12 *call_u(FARPROC proc, const XLOPER12 *a, size_t n) {
    void (*p)(void) = (void (*)(void))proc;
    switch (n) {
    case 3: return ((UQ3)p)(&a[0], &a[1], &a[2]);
    case 4: return ((UQ4)p)(&a[0], &a[1], &a[2], &a[3]);
    case 5: return ((UQ5)p)(&a[0], &a[1], &a[2], &a[3], &a[4]);
    case 6: return ((UQ6)p)(&a[0], &a[1], &a[2], &a[3], &a[4], &a[5]);
    case 8: return ((UQ8)p)(&a[0], &a[1], &a[2], &a[3], &a[4], &a[5], &a[6], &a[7]);
    case 9: return ((UQ9)p)(&a[0], &a[1], &a[2], &a[3], &a[4], &a[5], &a[6], &a[7], &a[8]);
    default: return NULL;
    }
}
/* Argument kinds in plain order: E exact number, F alpha form, C component, S real number. */
static const struct { const char *name; const char *kinds; } u_table[] = {
    {"pure_b", "EC"}, {"wilson_k", "CSS"}, {"wilson_ln_k", "CSS"}, {"wilson_pressure", "CS"}, {"ln_phi_shift", "SSS"},
    {"z_roots", "ESS"}, {"z_phase", "ESSE"}, {"saturation_pressure", "ECS"}, {"saturation_z", "ECS"},
    {"saturation_temperature", "ECS"}, {"alpha_derivs", "FSS"}, {"pure_a_derivs", "EFCS"}, {"pressure_alpha", "EFCSS"},
    {"z_alpha", "EFCSSE"}, {"ln_phi_alpha", "EFCSSE"}
};
static double u_sd(double v) { return fabs(v) * 1e-7 + 1e-9; }
/* The first real input carries the deviation, the others are exact. Returns the argument count. */
static size_t u_arguments(const char *kinds, double fam, double ph, const double *form, const double *x, XLOPER12 *args) {
    static double cells[9][4]; static XLOPER12 store[9][4];
    size_t k = 0; size_t xi = 0; int exact = 0; int first = 1; size_t n = strlen(kinds);
    for (size_t i = 0; i < n; ++i) {
        if (kinds[i] == 'E') { args[k] = (XLOPER12){.val.num = exact == 0 ? fam : ph, .xltype = xltypeNum}; ++exact; }
        else if (kinds[i] == 'F') { memcpy(cells[k], form, 4 * sizeof(double)); args[k] = operand(cells[k], 4, store[k]); }
        else if (kinds[i] == 'C') { memcpy(cells[k], x + xi, 3 * sizeof(double)); xi += 3; args[k] = operand(cells[k], 3, store[k]); }
        else { args[k] = (XLOPER12){.val.num = x[xi++], .xltype = xltypeNum}; }
        ++k;
    }
    xi = 0;
    for (size_t i = 0; i < n; ++i) {
        if (kinds[i] == 'C') {
            cells[k][0] = first ? u_sd(x[xi]) : 0.0; cells[k][1] = 0.0; cells[k][2] = 0.0; xi += 3; first = 0;
            args[k] = operand(cells[k], 3, store[k]); ++k;
        } else if (kinds[i] == 'S') {
            args[k] = (XLOPER12){.val.num = first ? u_sd(x[xi]) : 0.0, .xltype = xltypeNum}; ++xi; ++k; first = 0;
        }
    }
    return k;
}
static int u_close(double got, double want, double tolerance) {
    return fabs(got - want) <= tolerance * fmax(fabs(want), 1e-300) + 1e-300;
}
static size_t u_index(const char *fn, const char *output, const char *phase) {
    if (strcmp(fn, "z_roots") == 0) { return (size_t)strtoul(phase, NULL, 10); }
    if (strcmp(fn, "saturation_z") == 0) { return strcmp(output, "z_l") == 0 ? 0U : 1U; }
    if (strcmp(fn, "alpha_derivs") == 0 || strcmp(fn, "pure_a_derivs") == 0) {
        if (strcmp(output, "value") == 0) { return 0U; }
        return strcmp(output, "d1") == 0 ? 1U : 2U;
    }
    if (strcmp(fn, "ln_phi_alpha") == 0) { return strcmp(output, "ln_phi") == 0 ? 0U : 1U; }
    return 0U;
}
static int u_note_empty(const XLOPER12 *cell) { return cell->xltype == xltypeStr && cell->val.str != NULL && cell->val.str[0] == 0; }
static void u_parse_list(const char *cursor, double *out, size_t first, size_t max) {
    for (size_t i = first; i < max && *cursor != '\0'; ++i) { char *end = NULL; out[i] = strtod(cursor, &end); cursor = *end == ',' ? end + 1 : end; }
}
static void u_form(const char *spec, double *form) {
    if (strcmp(spec, "-") == 0 || strcmp(spec, "rk") == 0) { return; }
    form[0] = strncmp(spec, "twu", 3) == 0 ? 1.0 : 2.0;
    const char *colon = strchr(spec, ':');
    u_parse_list(colon == NULL ? "" : colon + 1, form, 1U, 4U);
}
static int u_compare(const XLOPER12 *out, size_t row, char **f, const double *x) {
    if (out != NULL) { fprintf(stderr, "DBG err=%d t=%u r=%d c=%d row=%zu\n", (int)out->val.err, (unsigned)out->xltype, (int)out->val.array.rows, (int)out->val.array.columns, row); if (out->xltype==xltypeMulti) fprintf(stderr,"DBG %g want %s\n", out->val.array.lparray[0].val.num, f[6]); }
    if (out == NULL || out->xltype != xltypeMulti || out->val.array.columns != 3 || (size_t)out->val.array.rows <= row) { return 1; }
    const XLOPER12 *line = &out->val.array.lparray[3U * row];
    if (line[0].xltype != xltypeNum || line[1].xltype != xltypeNum) { return 1; }
    if (!u_close(line[0].val.num, strtod(f[6], NULL), 1e-9)) { return 1; }
    if (!u_note_empty(&line[2])) { return 0; }
    return u_close(line[1].val.num, fabs(strtod(f[7], NULL)) * u_sd(x[0]), 1e-6) ? 0 : 1;
}
static int u_row(HMODULE dll, char **f) {
    size_t t = 0;
    while (t < sizeof u_table / sizeof *u_table && strcmp(u_table[t].name, f[0]) != 0) { ++t; }
    if (t == sizeof u_table / sizeof *u_table) { return 1; }
    char procname[80]; (void)snprintf(procname, sizeof procname, "xll_%s_u", f[0]);
    FARPROC proc = GetProcAddress(dll, procname);
    if (proc == NULL) { return 1; }
    double x[8] = {0}; double form[4] = {0};
    u_parse_list(f[4], x, 0U, 8U); u_form(f[2], form);
    XLOPER12 args[9]; double fam = strtod(f[1], NULL); double ph = strcmp(f[3], "-") == 0 ? 0.0 : strtod(f[3], NULL);
    size_t n = u_arguments(u_table[t].kinds, fam, ph, form, x, args);
    return u_compare(call_u(proc, args, n), u_index(f[0], f[5], f[3]), f, x);
}
static int u_reference(HMODULE dll) {
    FILE *file = fopen("tests/data/uncertain_reference.tsv", "r");
    if (file == NULL) { puts("XLL uncertain: missing tests/data/uncertain_reference.tsv"); return 1; }
    char line[8192]; unsigned rows = 0; unsigned bad = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || strncmp(line, "function\t", 9) == 0) { continue; }
        line[strcspn(line, "\r\n")] = '\0';
        char *f[8]; char *cursor = line; int ok = 1;
        for (size_t i = 0; i < 8U; ++i) {
            f[i] = cursor; char *sep = strchr(cursor, '\t');
            if (sep == NULL) { ok = i == 7U; break; }
            *sep = '\0'; cursor = sep + 1;
        }
        if (!ok) { ++bad; continue; }
        ++rows; if (u_row(dll, f) != 0) { if (bad++ < 10U) { printf("XLL uncertain: difference in %s %s\n", f[0], f[5]); } }
    }
    (void)fclose(file);
    printf("XLL uncertain: %u reference rows, %u differences\n", rows, bad);
    return rows < 300U || bad != 0;
}
/* Edge rules: plain bits, std_dev 0, an empty std_dev cell, bad std_dev, near_limit and a bad family. */
static void u_edges(HMODULE dll) {
    FARPROC m = GetProcAddress(dll, "xll_m_factor_u"); FARPROC pa = GetProcAddress(dll, "xll_pure_a_u");
    check(m != NULL && pa != NULL);
    if (m == NULL || pa == NULL) { return; }
    double plain = 0.0; check(rm_cubiceos_m_factor(2, 0.3, &plain, NULL) == 0);
    XLOPER12 args[5] = {{.val.num = 2.0, .xltype = xltypeNum}, {.val.num = 0.3, .xltype = xltypeNum}, {.val.num = 0.0, .xltype = xltypeNum}};
    const XLOPER12 *out = call_u(m, args, 3);
    check(out->xltype == xltypeMulti && out->val.array.rows == 1 && out->val.array.columns == 3);
    check(same_bits(out->val.array.lparray[0].val.num, plain) && out->val.array.lparray[1].val.num == 0.0 && u_note_empty(&out->val.array.lparray[2]));
    args[2] = (XLOPER12){.xltype = xltypeMissing}; out = call_u(m, args, 3);
    check(out->xltype == xltypeMulti && out->val.array.lparray[1].val.num == 0.0);
    args[2] = (XLOPER12){.xltype = xltypeNil}; out = call_u(m, args, 3);
    check(out->xltype == xltypeMulti && out->val.array.lparray[1].val.num == 0.0);
    const double bad[] = {-1.0, (double)INFINITY, (double)NAN};
    for (size_t i = 0; i < sizeof bad / sizeof *bad; ++i) {
        args[2] = (XLOPER12){.val.num = bad[i], .xltype = xltypeNum}; out = call_u(m, args, 3);
        check(out->xltype == xltypeErr && out->val.err == xlerrNum);
    }
    args[0].val.num = 7.0; args[2] = (XLOPER12){.val.num = 0.0, .xltype = xltypeNum}; out = call_u(m, args, 3);
    check(out->xltype == xltypeErr && out->val.err == xlerrNum);
    args[0].val.num = 2.0; args[1].val.num = 2.9; args[2].val.num = 0.1; out = call_u(m, args, 3);
    check(out->xltype == xltypeMulti && out->val.array.lparray[2].xltype == xltypeStr && out->val.array.lparray[2].val.str[0] > 0);
    check(text_is(&out->val.array.lparray[2], "near_limit: omega is within two standard deviations of a limit or corner"));
    /* A component with an empty std_dev range gives the plain pure_a bits and std_dev 0. */
    const double comp[3] = {190.564, 4599200.0, 0.01142}; XLOPER12 store[3]; XLOPER12 blank_range[1] = {{.xltype = xltypeNil}};
    double expected = 0.0; rm_cubiceos_component c = {comp[0], comp[1], comp[2]};
    check(rm_cubiceos_pure_a(2, &c, 150.0, &expected, NULL) == 0);
    XLOPER12 pure[5] = {{.val.num = 2.0, .xltype = xltypeNum}, operand(comp, 3, store), {.val.num = 150.0, .xltype = xltypeNum}, blank_range[0],
                        {.xltype = xltypeMissing}};
    out = call_u(pa, pure, 5);
    check(out->xltype == xltypeMulti && same_bits(out->val.array.lparray[0].val.num, expected) && out->val.array.lparray[1].val.num == 0.0);
}
static void uncertain_checks(HMODULE dll) {
    check(u_reference(dll) == 0);
    u_edges(dll);
}
