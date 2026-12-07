/* Documentation checks included by harness.c; all example values come from exported UDFs. */
#define DOC_LINE_MAX 1024U
#define DOC_EXAMPLES 4U
typedef struct { char line[DOC_LINE_MAX]; } DocExample;
static void docs_example(HMODULE xll, const char *name, const double *args,
                         const char *formula, char *line, size_t capacity) {
  const Row *row = replay_row(name);
  FARPROC entry = row != NULL ? GetProcAddress(xll, row->proc) : NULL;
  check(entry != NULL, "example export", name);
  if (entry == NULL) { line[0] = '\0'; return; }
  const XLOPER12 *result = row->invoke(entry, args);
  if (result->xltype == xltypeNum) {
    (void)snprintf(line, capacity, "%s = %.12g", formula, result->val.num);
  } else if (result->xltype == xltypeErr && result->val.err == xlerrNum) {
    (void)snprintf(line, capacity, "%s = #NUM!", formula);
  } else {
    check(0, "example scalar or #NUM!", name);
    line[0] = '\0';
  }
  (void)puts(line);
}
static int docs_read_line(FILE *file, char *line, size_t capacity) {
  if (feof(file) != 0 || ferror(file) != 0) { return 0; }
  if (fgets(line, (int)capacity, file) == NULL) { return 0; }
  const size_t end = strcspn(line, "\r\n");
  if (end < capacity) { line[end] = '\0'; }
  return 1;
}
static void docs_compare(FILE *file, const DocExample example[DOC_EXAMPLES]) {
  char line[DOC_LINE_MAX] = {0};
  check(docs_read_line(file, line, sizeof line) && strcmp(line, "```text") == 0,
        "documentation example text fence", line);
  for (size_t i = 0; i < DOC_EXAMPLES; i++) {
    const int read = docs_read_line(file, line, sizeof line);
    if (!read || strcmp(line, example[i].line) != 0) {
      (void)printf("Documentation example line %u: expected [%s], document [%s]\n",
                   (unsigned)(i + 1U), example[i].line, read ? line : "<end of file>");
      check(0, "documentation example differs", "docs/excel-xll.md");
      return;
    }
  }
  check(docs_read_line(file, line, sizeof line) && strcmp(line, "```") == 0,
        "documentation example closing fence (exactly four lines)", line);
}
static void check_docs(HMODULE xll) {
  DocExample example[DOC_EXAMPLES];
  const double epoch[] = {2451545.0};
  const double phase[] = {1.0};
  const double date[] = {2024.0, 6.0, 21.0};
  const double bad_date[] = {2024.0, 13.0, 1.0};
  docs_example(xll, "mean_obliquity", epoch, "SKY.MEAN_OBLIQUITY(2451545)", example[0].line, sizeof example[0].line);
  docs_example(xll, "illuminated_fraction", phase, "SKY.ILLUMINATED_FRACTION(1)", example[1].line, sizeof example[1].line);
  docs_example(xll, "julian_day", date, "SKY.JULIAN_DAY(2024,6,21)", example[2].line, sizeof example[2].line);
  docs_example(xll, "julian_day", bad_date, "SKY.JULIAN_DAY(2024,13,1)", example[3].line, sizeof example[3].line);
  FILE *file = fopen("docs/excel-xll.md", "r");
  check(file != NULL, "documentation opens", "docs/excel-xll.md");
  if (file == NULL) { return; }
  char line[DOC_LINE_MAX];
  int found = 0;
  int documented[MAX_CALLS] = {0};
  while (docs_read_line(file, line, sizeof line)) {
    for (size_t i = 0; i < registered_count; i++) {
      char prefix[TEXT_MAX + 8U];
      (void)snprintf(prefix, sizeof prefix, "| `%s` |", registered[i].text[2]);
      if (strncmp(line, prefix, strlen(prefix)) == 0) { documented[i] = 1; }
    }
    if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
      found++;
      docs_compare(file, example);
    }
  }
  check(ferror(file) == 0, "documentation read", "docs/excel-xll.md");
  check(fclose(file) == 0, "documentation close", "docs/excel-xll.md");
  check(found == 1, "one documentation example marker", "docs/excel-xll.md");
  for (size_t i = 0; i < registered_count; i++) {
    check(documented[i], "document lists registered Excel id", registered[i].text[2]);
  }
}
