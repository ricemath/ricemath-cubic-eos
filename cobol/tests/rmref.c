/* Reads the rows of tests/data/alpha.tsv and tests/data/mixing_ge.tsv for the COBOL reference test. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define MAX_ROWS 1024
#define NV 32

static double g_alpha[MAX_ROWS][NV];
static int g_alpha_rows;
static double g_ge[MAX_ROWS][NV];
static int g_ge_rows;

int rmref_alpha_load(const char *path);
int rmref_alpha_row(const int *index, double *v);
int rmref_ge_load(const char *path);
int rmref_ge_row(const int *index, double *v);

static const char *const g_names[] = {
    "alpha_derivs", "pure_a_derivs", "pressure_alpha", "z_alpha",
    "ln_phi_alpha", "mixture_pressure_alpha", "mixture_z_alpha", "mixture_ln_phi_alpha"
};

static int split(char *line, char sep, char **field, int max)
{
    int count = 0;
    char *cursor = line;
    while (count < max) {
        field[count++] = cursor;
        cursor = strchr(cursor, sep);
        if (cursor == NULL) {
            break;
        }
        *cursor++ = '\0';
    }
    return count;
}

/* v: 1 function, 2 family, 3 form, 4-6 f1..f3, 7 count, 8 kij, 9 t, 10 arg, 11 phase, 12 index, 13 expected,
 * 14 nx, 15-26 comps (tc, pc, omega each), 27-30 x. Returns the row count, or -1. */
int rmref_alpha_load(const char *path)
{
    char line[8192];
    FILE *file = fopen(path, "r");
    g_alpha_rows = 0;
    if (file == NULL) {
        return -1;
    }
    while (fgets(line, (int)sizeof line, file) != NULL && g_alpha_rows < MAX_ROWS) {
        char *f[14];
        char *cs[4];
        char *cv[3];
        char *xs[4];
        double *v = g_alpha[g_alpha_rows];
        int nc;
        int nx;
        int ncv;
        int i;
        int k;
        line[strcspn(line, "\r\n")] = '\0';
        if (line[0] == '#' || strncmp(line, "function", 8) == 0 || split(line, '\t', f, 14) != 14) {
            continue;
        }
        memset(v, 0, sizeof g_alpha[0]);
        v[0] = -1.0;
        for (i = 0; i < 8; i++) {
            if (strcmp(f[0], g_names[i]) == 0) {
                v[0] = i;
            }
        }
        v[1] = strcmp(f[1], "Srk") == 0 ? 1.0 : 2.0;
        v[2] = strcmp(f[2], "rk") == 0 ? 0.0 : (strcmp(f[2], "twu") == 0 ? 1.0 : 2.0);
        v[3] = atof(f[3]);
        v[4] = atof(f[4]);
        v[5] = atof(f[5]);
        nc = split(f[6], ';', cs, 4);
        v[6] = nc;
        for (i = 0; i < nc; i++) {
            ncv = split(cs[i], ':', cv, 3);
            for (k = 0; k < ncv && k < 3; k++) {
                v[14 + 3 * i + k] = atof(cv[k]);
            }
        }
        nx = split(f[7], ';', xs, 4);
        v[13] = nx;
        for (i = 0; i < nx; i++) {
            v[26 + i] = atof(xs[i]);
        }
        v[7] = atof(f[8]);
        v[8] = atof(f[9]);
        v[9] = atof(f[10]);
        v[10] = strcmp(f[11], "Liquid") == 0 ? 0.0 : 1.0;
        v[11] = atof(f[12]);
        v[12] = atof(f[13]);
        g_alpha_rows++;
    }
    fclose(file);
    return g_alpha_rows;
}

int rmref_alpha_row(const int *index, double *v)
{
    if (*index < 1 || *index > g_alpha_rows) {
        return -1;
    }
    memcpy(v, g_alpha[*index - 1], sizeof g_alpha[0]);
    return 0;
}

/* v: 1 kind (0 params, 1 ln_phi), 2 family, 3 pair, 4 t, 5 p, 6 x1, 7 method, 8-10 expected. */
int rmref_ge_load(const char *path)
{
    char line[8192];
    FILE *file = fopen(path, "r");
    g_ge_rows = 0;
    if (file == NULL) {
        return -1;
    }
    while (fgets(line, (int)sizeof line, file) != NULL && g_ge_rows < MAX_ROWS) {
        char *f[10];
        double *v = g_ge[g_ge_rows];
        int i;
        line[strcspn(line, "\r\n")] = '\0';
        if (line[0] == '#' || strncmp(line, "function", 8) == 0 || split(line, '\t', f, 10) != 10) {
            continue;
        }
        memset(v, 0, sizeof g_ge[0]);
        v[0] = strcmp(f[0], "ln_phi_ge") == 0 ? 1.0 : 0.0;
        for (i = 1; i < 6; i++) {
            v[i] = atof(f[i]);
        }
        v[6] = strcmp(f[6], "vdw") == 0 ? 0.0 : (strcmp(f[6], "hv") == 0 ? 1.0 : 2.0);
        for (i = 7; i < 10; i++) {
            v[i] = atof(f[i]);
        }
        g_ge_rows++;
    }
    fclose(file);
    return g_ge_rows;
}

int rmref_ge_row(const int *index, double *v)
{
    if (*index < 1 || *index > g_ge_rows) {
        return -1;
    }
    memcpy(v, g_ge[*index - 1], sizeof g_ge[0]);
    return 0;
}
