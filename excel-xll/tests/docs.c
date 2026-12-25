/* Documentation check for the XLL harness, built as its own translation unit.
 * All example values come from the exported UDFs. */
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <windows.h> // IWYU pragma: keep (initializes Windows header prerequisites)
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#define DOC_LINE_MAX 1024U
#define DOC_EXAMPLES 4U
#define DOC_MAX_ARGS 3U
#define DOC_ID_MAX 300U
#define DOC_IDS_MAX 128U
typedef XLOPER12 *(*DocUdf1)(double);
typedef XLOPER12 *(*DocUdf3)(double, double, double);
typedef struct { char line[DOC_LINE_MAX]; } DocExample;
int docs_check(HMODULE xll, const char *const *ids, size_t id_count);
static int doc_failures;
static void doc_fail(const char *what, const char *detail) {
  doc_failures++;
  (void)printf("FAIL: %s %s\n", what, detail);
}
/* The example UDFs take one or three doubles. */
static void docs_example(HMODULE xll, const char *proc, const double *args, size_t arg_count,
                         const char *formula, DocExample *example) {
  example->line[0] = '\0';
  FARPROC entry = GetProcAddress(xll, proc);
  if (entry == NULL) { doc_fail("example export", proc); return; }
  DocUdf1 udf1 = NULL;
  DocUdf3 udf3 = NULL;
  memcpy((void *)&udf1, (const void *)&entry, sizeof udf1);
  memcpy((void *)&udf3, (const void *)&entry, sizeof udf3);
  const XLOPER12 *result = arg_count == 1U ? udf1(args[0]) : udf3(args[0], args[1], args[2]);
  if (result == NULL) { doc_fail("example result", proc); return; }
  if (result->xltype == xltypeNum) {
    (void)snprintf(example->line, sizeof example->line, "%s = %.12g", formula, result->val.num);
  } else if (result->xltype == xltypeErr && result->val.err == xlerrNum) {
    (void)snprintf(example->line, sizeof example->line, "%s = #NUM!", formula);
  } else {
    doc_fail("example scalar or #NUM!", proc);
    return;
  }
  (void)puts(example->line);
}
static int docs_read_line(FILE *file, char *line, size_t capacity) {
  if (feof(file) != 0 || ferror(file) != 0) { return 0; }
  if (fgets(line, (int)capacity, file) == NULL) { return 0; }
  const size_t end = strcspn(line, "\r\n");
  if (end < capacity) { line[end] = '\0'; }
  return 1;
}
static void docs_compare(FILE *file, const DocExample *example) {
  char line[DOC_LINE_MAX] = {0};
  if (!(docs_read_line(file, line, sizeof line) && strcmp(line, "```text") == 0)) {
    doc_fail("documentation example text fence", line);
  }
  for (size_t i = 0; i < DOC_EXAMPLES; i++) {
    const int read = docs_read_line(file, line, sizeof line);
    if (!read || strcmp(line, example[i].line) != 0) {
      (void)printf("Documentation example line %u: expected [%s], document [%s]\n",
                   (unsigned)(i + 1U), example[i].line, read ? line : "<end of file>");
      doc_fail("documentation example differs", "docs/excel-xll.md");
      return;
    }
  }
  if (!(docs_read_line(file, line, sizeof line) && strcmp(line, "```") == 0)) {
    doc_fail("documentation example closing fence (exactly four lines)", line);
  }
}
static void docs_scan(FILE *file, const DocExample *example, const char *const *ids,
                      size_t id_count, int *documented) {
  char line[DOC_LINE_MAX];
  int found = 0;
  while (docs_read_line(file, line, sizeof line)) {
    for (size_t i = 0; i < id_count; i++) {
      char prefix[DOC_ID_MAX];
      (void)snprintf(prefix, sizeof prefix, "| `%s` |", ids[i]);
      if (strncmp(line, prefix, strlen(prefix)) == 0) { documented[i] = 1; }
    }
    if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
      found++;
      docs_compare(file, example);
    }
  }
  if (found != 1) { doc_fail("one documentation example marker", "docs/excel-xll.md"); }
}
/* Returns the number of failed checks; ids are the Excel names the XLL registered. */
int docs_check(HMODULE xll, const char *const *ids, size_t id_count) {
  doc_failures = 0;
  DocExample example[DOC_EXAMPLES];
  const double epoch[DOC_MAX_ARGS] = {2451545.0, 0.0, 0.0};
  const double phase[DOC_MAX_ARGS] = {1.0, 0.0, 0.0};
  const double date[DOC_MAX_ARGS] = {2024.0, 6.0, 21.0};
  const double bad_date[DOC_MAX_ARGS] = {2024.0, 13.0, 1.0};
  docs_example(xll, "xll_mean_obliquity", epoch, 1U, "SKY.MEAN_OBLIQUITY(2451545)", &example[0]);
  docs_example(xll, "xll_illuminated_fraction", phase, 1U, "SKY.ILLUMINATED_FRACTION(1)", &example[1]);
  docs_example(xll, "xll_julian_day", date, 3U, "SKY.JULIAN_DAY(2024,6,21)", &example[2]);
  docs_example(xll, "xll_julian_day", bad_date, 3U, "SKY.JULIAN_DAY(2024,13,1)", &example[3]);
  FILE *file = fopen("docs/excel-xll.md", "r");
  if (file == NULL) { doc_fail("documentation opens", "docs/excel-xll.md"); return doc_failures; }
  int documented[DOC_IDS_MAX] = {0};
  if (id_count > DOC_IDS_MAX) { id_count = DOC_IDS_MAX; }
  docs_scan(file, example, ids, id_count, documented);
  if (ferror(file) != 0) { doc_fail("documentation read", "docs/excel-xll.md"); }
  if (fclose(file) != 0) { doc_fail("documentation close", "docs/excel-xll.md"); }
  for (size_t i = 0; i < id_count; i++) {
    if (!documented[i]) { doc_fail("document lists registered Excel id", ids[i]); }
  }
  return doc_failures;
}
