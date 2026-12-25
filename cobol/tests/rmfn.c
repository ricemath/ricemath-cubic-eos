/* Reads the reference rows of tests/data/ (the .tsv files) and the cases of tests/fixtures/cases.tsv for the COBOL function test. */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define MAX_ROWS 1024
#define LINE 4096
#define MAXN 8

static char g_dir[512];
static char g_rows[MAX_ROWS][LINE];
static int g_count;

int rmfn_dir(const char *dir);
int rmfn_load(const char *file, const char *name);
int rmfn_num(const int *row, const int *col, double *out);
int rmfn_list(const int *row, const int *col, double *out, const int *max);
int rmfn_err(const int *row, const int *col);
int rmfn_case(const int *code, double *v);

/* The folder of the reference data (tests/data). Returns 0, or -1 when the name is too long. */
int rmfn_dir(const char *dir)
{
    if (strlen(dir) >= sizeof g_dir) {
        return -1;
    }
    strcpy(g_dir, dir);
    return 0;
}

static char *field(char *line, int col)
{
    int i;
    for (i = 0; i < col; i++) {
        line = strchr(line, '\t');
        if (line == NULL) {
            return NULL;
        }
        line++;
    }
    return line;
}

/* Loads the rows of tests/data/<file> whose first column is name. Returns the row count, or -1. */
int rmfn_load(const char *file, const char *name)
{
    char path[1100];
    char line[LINE];
    FILE *in;
    size_t len = strlen(name);
    g_count = 0;
    if (snprintf(path, sizeof path, "%s/%s", g_dir, file) >= (int)sizeof path) {
        return -1;
    }
    in = fopen(path, "r");
    if (in == NULL) {
        return -1;
    }
    while (fgets(line, (int)sizeof line, in) != NULL && g_count < MAX_ROWS) {
        line[strcspn(line, "\r\n")] = '\0';
        if (line[0] != '#' && strncmp(line, name, len) == 0 && line[len] == '\t') {
            strcpy(g_rows[g_count++], line);
        }
    }
    fclose(in);
    return g_count;
}

static int parse_list(const char *text, double *out, int max)
{
    int n = 0;
    while (*text != '\0' && *text != '\t' && n < max) {
        char *end;
        double value = strtod(text, &end);
        if (end == text) {
            return 0;
        }
        out[n++] = value;
        text = (*end == ',' || *end == '~') ? end + 1 : end;
        if (*end != ',' && *end != '~' && *end != '\t' && *end != '\0') {
            return 0;
        }
    }
    return n;
}

/* Row and column are 1-based and 0-based. Writes the first number of the field; returns the count of numbers. */
int rmfn_num(const int *row, const int *col, double *out)
{
    double tmp[MAXN];
    char *f;
    int n;
    if (*row < 1 || *row > g_count || (f = field(g_rows[*row - 1], *col)) == NULL) {
        return 0;
    }
    n = parse_list(f, tmp, MAXN);
    if (n > 0) {
        *out = tmp[0];
    }
    return n;
}

int rmfn_list(const int *row, const int *col, double *out, const int *max)
{
    char *f;
    if (*row < 1 || *row > g_count || (f = field(g_rows[*row - 1], *col)) == NULL) {
        return 0;
    }
    return parse_list(f, out, *max);
}

/* 0: the field is "-" or a number; 1 to 6: InvalidInput on z, w, t, p, work, out; 7: x; 8: y; 9: other name; 20: no value. */
int rmfn_err(const int *row, const int *col)
{
    static const char *const names[] = {"z", "w", "t", "p", "work", "out", "x", "y"};
    char *f;
    int i;
    if (*row < 1 || *row > g_count || (f = field(g_rows[*row - 1], *col)) == NULL || f[0] == '-') {
        return 0;
    }
    if (strncmp(f, "NoValue", 7) == 0) {
        return 20;
    }
    if (strncmp(f, "InvalidInput:", 13) != 0) {
        return 0;
    }
    f += 13;
    for (i = 0; i < 8; i++) {
        size_t len = strlen(names[i]);
        if (strncmp(f, names[i], len) == 0 && (f[len] == '\t' || f[len] == '\0')) {
            return i + 1;
        }
    }
    return 9;
}

/* v (zero-based): 0 n, 1.. components (tc, pc, omega; 3 each, up to 8), 25.. kij (64), 89.. x (8),
 * 97.. k (8), 105 count of k, 106 count of kij. Returns n, or -1. */
int rmfn_case(const int *code, double *v)
{
    char path[1100];
    char line[LINE];
    FILE *in;
    int n = 0;
    memset(v, 0, 128 * sizeof *v);
    if (snprintf(path, sizeof path, "%s/../fixtures/cases.tsv", g_dir) >= (int)sizeof path) {
        return -1;
    }
    in = fopen(path, "r");
    if (in == NULL) {
        return -1;
    }
    while (fgets(line, (int)sizeof line, in) != NULL) {
        double list[64];
        char *tab;
        int count;
        line[strcspn(line, "\r\n")] = '\0';
        if (line[0] < '0' || line[0] > '9' || atoi(line) != *code) {
            continue;
        }
        tab = strchr(line, '\t');
        if (tab == NULL || (count = parse_list(strchr(tab + 1, '\t') + 1, list, 64)) == 0) {
            continue;
        }
        tab++;
        if (strncmp(tab, "tc", 2) == 0) {
            int i;
            n = count;
            for (i = 0; i < count; i++) {
                v[1 + 3 * i] = list[i];
            }
        } else if (strncmp(tab, "pc", 2) == 0 || strncmp(tab, "omega", 5) == 0) {
            int i;
            int off = tab[0] == 'p' ? 2 : 3;
            for (i = 0; i < count; i++) {
                v[off + 3 * i] = list[i];
            }
        } else if (strncmp(tab, "kij", 3) == 0) {
            memcpy(v + 25, list, (size_t)count * sizeof *list);
            v[106] = count;
        } else if (strncmp(tab, "x\t", 2) == 0) {
            memcpy(v + 89, list, (size_t)count * sizeof *list);
            n = count;
        } else if (strncmp(tab, "k\t", 2) == 0) {
            memcpy(v + 97, list, (size_t)count * sizeof *list);
            v[105] = count;
        }
    }
    fclose(in);
    v[0] = n;
    return n;
}
