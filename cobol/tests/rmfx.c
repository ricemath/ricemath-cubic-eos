/* Reads the rows of the fixture results file for the COBOL replay (called from COBOL). */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define MAX_ROWS 1024
#define MAX_VALUES 32

static double g_args[MAX_ROWS][MAX_VALUES];
static double g_res[MAX_ROWS][MAX_VALUES];
static int g_nargs[MAX_ROWS];
static int g_nres[MAX_ROWS];
static int g_status[MAX_ROWS];
static int g_rows;

int rmfx_load(const char *path, const char *type, const int *function);
int rmfx_row(const int *index, double *args, double *res, int *nres, int *status);

static int parse_hex_list(const char *text, double *out)
{
    int n = 0;
    if (text[0] == '-' && text[1] == '\0') {
        return 0;
    }
    while (*text != '\0' && n < MAX_VALUES) {
        char *end = NULL;
        uint64_t bits = strtoull(text, &end, 16);
        double value;
        memcpy(&value, &bits, sizeof value);
        out[n++] = value;
        if (*end != ',') {
            break;
        }
        text = end + 1;
    }
    return n;
}

/* Load the rows of one type ("f64" or "f32") and one function number. Returns the row count. */
int rmfx_load(const char *path, const char *type, const int *function)
{
    char line[65536];
    FILE *file = fopen(path, "r");
    g_rows = 0;
    if (file == NULL) {
        return -1;
    }
    while (fgets(line, (int)sizeof line, file) != NULL) {
        char *field[9];
        int count = 0;
        char *cursor = line;
        line[strcspn(line, "\r\n")] = '\0';
        while (count < 9) {
            field[count++] = cursor;
            cursor = strchr(cursor, '\t');
            if (cursor == NULL) {
                break;
            }
            *cursor++ = '\0';
        }
        if (count < 8 || strcmp(field[0], "R") != 0 || strcmp(field[1], type) != 0
            || atoi(field[2]) != *function || g_rows >= MAX_ROWS) {
            continue;
        }
        g_nargs[g_rows] = parse_hex_list(field[4], g_args[g_rows]);
        g_nres[g_rows] = parse_hex_list(field[5], g_res[g_rows]);
        g_status[g_rows] = atoi(field[6]);
        g_rows++;
    }
    fclose(file);
    return g_rows;
}

/* Copy row index (1-based) to the caller. Returns the argument count, or -1. */
int rmfx_row(const int *index, double *args, double *res, int *nres, int *status)
{
    int i = *index - 1;
    if (i < 0 || i >= g_rows) {
        return -1;
    }
    memcpy(args, g_args[i], sizeof g_args[i]);
    memcpy(res, g_res[i], sizeof g_res[i]);
    *nres = g_nres[i];
    *status = g_status[i];
    return g_nargs[i];
}
