/* Test helper for functions_test.cob: read a tab file line by line, and build a boundary table from text. */
#define _POSIX_C_SOURCE 200809L
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_sky.h"

static FILE *file;
static rm_sky_constellation_boundary table[64];

/* The COBOL test calls these three functions; the prototypes are here for the compiler. */
int rmt_open(const char *path);
int rmt_line(char *buf, int size);
int rmt_parse(const char *text, rm_sky_constellation_boundary **rows);

int rmt_open(const char *path) { if (file) fclose(file); file = fopen(path, "r"); return file != NULL; }

/* Read one line into buf (NUL-ended, no newline). Returns 1, or 0 at the end. */
int rmt_line(char *buf, int size)
{
    size_t n;
    if (!file || !fgets(buf, size, file)) return 0;
    n = strlen(buf);
    while (n > 0 && (buf[n - 1] == '\n' || buf[n - 1] == '\r')) buf[--n] = 0;
    return 1;
}

/* Parse 'ra_low,ra_high,dec_low,label;...' ('-' is empty). Returns the row count, or -1 for a bad text. */
int rmt_parse(const char *text, rm_sky_constellation_boundary **rows)
{
    char copy[2048], *save = NULL, *item;
    int n = 0;
    *rows = table;
    if (strcmp(text, "-") == 0) return 0;
    strncpy(copy, text, sizeof copy - 1);
    copy[sizeof copy - 1] = 0;
    for (item = strtok_r(copy, ";", &save); item; item = strtok_r(NULL, ";", &save)) {
        char label[8] = {0};
        if (n >= 64) return -1;
        if (sscanf(item, "%lf,%lf,%lf,%7s", &table[n].ra_low, &table[n].ra_high, &table[n].dec_low, label) != 4) return -1;
        memcpy(table[n].abbreviation, label, 3);
        n++;
    }
    return n;
}
