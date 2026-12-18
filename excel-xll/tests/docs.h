/* Included by the harness, which the gate builds as one translation unit. */
static int docs_example(HMODULE dll, char lines[4][160]) {
    /* Three modules: eos, volume and wilson; inputs are illustrative, not fixtures. */
    static const struct {
        const char *proc;
        const char *label;
        size_t id;
        double args[5];
        size_t count;
    } examples[] = {
        {"xll_omega_a", "OMEGA_A(2)", 0, {2.0}, 1},
        {"xll_ln_phi_shift", "LN_PHI_SHIFT(1e-6,300,1e5)", 18, {1e-6, 300.0, 1e5}, 3},
        {"xll_wilson_k", "WILSON_K(comp,300,1e6)", 19, {190.564, 4.5992e6, 0.01142, 300.0, 1e6}, 5},
        {"xll_alpha", "ALPHA(2,0.01142,-1)", 3, {2.0, 0.01142, -1.0}, 3}
    };
    for (size_t i = 0; i < sizeof examples / sizeof *examples; ++i) {
        FARPROC proc = GetProcAddress(dll, examples[i].proc);
        if (proc == NULL) { printf("XLL docs: missing export %s\n", examples[i].proc); return 1; }
        const XLOPER12 *value = replay_call(proc, examples[i].id, examples[i].args, examples[i].count);
        if (value == NULL) { return 1; }
        if (i == 3) {
            if (value->xltype != xltypeErr || value->val.err != xlerrNum) { return 1; }
            (void)snprintf(lines[i], 160, "%s #NUM!", examples[i].label);
        } else {
            if (value->xltype != xltypeNum) { return 1; }
            (void)snprintf(lines[i], 160, "%s %.12g", examples[i].label, value->val.num);
        }
        puts(lines[i]);
    }
    return 0;
}
static int docs_line(const char *got, const char *want, unsigned number) {
    if (strcmp(got, want) == 0) { return 0; }
    printf("XLL docs: first differing example line %u\n  document: %s\n  harness:  %s\n", number, got, want);
    return 1;
}
static int docs_block(FILE *doc, char lines[4][160]) {
    char line[1024];
    if (fgets(line, sizeof line, doc) == NULL || strcmp(line, "```text\n") != 0) {
        puts("XLL docs: expected text fence after example marker"); return 1;
    }
    for (size_t i = 0; i < 4; ++i) {
        if (fgets(line, sizeof line, doc) == NULL) { line[0] = '\0'; }
        line[strcspn(line, "\r\n")] = '\0';
        if (docs_line(line, lines[i], (unsigned)i + 1) != 0) { return 1; }
    }
    if (fgets(line, sizeof line, doc) == NULL) { line[0] = '\0'; }
    line[strcspn(line, "\r\n")] = '\0';
    return docs_line(line, "```", 5);
}
static void docs_table_row(const char *line, unsigned documented[37]) {
    for (size_t i = 0; i < sizeof ids / sizeof *ids; ++i) {
        char entry[96]; (void)snprintf(entry, sizeof entry, "| `CUBICEOS.%s` |", ids[i]);
        if (strncmp(line, entry, strlen(entry)) == 0) { ++documented[i]; }
    }
}
static int docs_check(HMODULE dll) {
    char lines[4][160];
    if (docs_example(dll, lines) != 0) { return 1; }
    FILE *doc = fopen("docs/excel-xll.md", "r");
    if (doc == NULL) { puts("XLL docs: cannot open docs/excel-xll.md"); return 1; }
    char line[1024]; unsigned documented[37] = {0}; int blocks = 0; int bad = 0;
    while (fgets(line, sizeof line, doc) != NULL) {
        docs_table_row(line, documented);
        if (strcmp(line, "<!-- expected output of the XLL harness example -->\n") == 0) {
            ++blocks; bad = docs_block(doc, lines); if (bad != 0) { break; }
        }
    }
    if (ferror(doc) != 0) { bad = 1; }
    if (fclose(doc) != 0) { bad = 1; }
    if (bad != 0) { return 1; }
    if (blocks != 1) { puts("XLL docs: expected one example marker"); return 1; }
    for (size_t i = 0; i < sizeof ids / sizeof *ids; ++i) {
        if (documented[i] != 1 || seen[i] != 1) {
            printf("XLL docs: expected one table row and registration for CUBICEOS.%s\n", ids[i]); return 1;
        }
    }
    puts("XLL docs: 37 function rows and example match"); return 0;
}
