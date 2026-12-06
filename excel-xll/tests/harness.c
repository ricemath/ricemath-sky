/* Console harness for the XLL: a stand-in host (MdCallBack12), registration and UDF checks.
 * Usage: harness.exe <xll> <fixture_results.tsv> <fixtures folder> */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

#include "ricemath_sky.h"
#include "xll_abi.h"
#include "udf_list.h"

#define MAX_CALLS 64U
#define TEXT_MAX 256U

typedef struct {
  char text[3][TEXT_MAX]; /* procedure, type text, Excel name */
  char category[TEXT_MAX];
  int args;
} Registration;

static Registration registered[MAX_CALLS];
static size_t registered_count;
static int failures;
static int checks;

static void check(int condition, const char *what, const char *detail) {
  checks++;
  if (!condition) {
    failures++;
    (void)printf("FAIL: %s %s\n", what, detail);
  }
}

static void copy_text(char *to, const XLOPER12 *oper) {
  size_t length = (oper->xltype == xltypeStr && oper->val.str != NULL) ? oper->val.str[0] : 0U;
  for (size_t i = 0; i < length && i + 1U < TEXT_MAX; i++) {
    to[i] = (char)oper->val.str[i + 1U];
  }
  to[(length < TEXT_MAX) ? length : TEXT_MAX - 1U] = '\0';
}

/* The stand-in host entry point; the XLL finds it with GetProcAddress. */
__declspec(dllexport) int MdCallBack12(int function, int count, XLOPER12 **opers, XLOPER12 *result);

int MdCallBack12(int function, int count, XLOPER12 **opers, XLOPER12 *result) {
  static XCHAR module[] = {8, 'C', ':', '\\', 'x', '.', 'x', 'l', 'l'};
  if (function == xlfRegister && count >= 10 && registered_count < MAX_CALLS) {
    Registration *entry = &registered[registered_count++];
    for (size_t i = 0; i < 3U; i++) {
      copy_text(entry->text[i], opers[i + 1U]);
    }
    copy_text(entry->category, opers[6]);
    entry->args = count;
  }
  if (function == xlfRegister && result != NULL) {
    result->val.num = 1.0;
    result->xltype = xltypeNum;
  } else if (function == xlGetName && result != NULL) {
    result->val.str = module;
    result->xltype = xltypeStr;
  } else if (function == xlCoerce && result != NULL && count >= 1) {
    *result = *opers[0];
  } else if (function != xlFree) {
    return 32;
  }
  return xlretSuccess;
}

typedef struct {
  const char *c_name, *proc, *types, *name;
  size_t nargs, nout;
  int32_t (*reference)(const double *args, double *out);
} Row;

#define HCALL_S1(c) rm_sky_##c(args[0], &value, NULL)
#define HCALL_S3(c) rm_sky_##c(args[0], args[1], args[2], &value, NULL)
#define X(c, id, shape, type, arg_names, help)                        \
  static int32_t reference_##c(const double *args, double *out) {     \
    type value = {0};                                                 \
    const int32_t code = HCALL_##shape(c);                            \
    memcpy(out, &value, sizeof value);                                \
    return code;                                                      \
  }
#include "udf_list.h"
#undef X

static const Row rows[] = {
#define X(c, id, shape, type, arg_names, help) \
  {#c, "xll_" #c, XLL_TYPES_##shape, "SKY." #id, XLL_NARGS_##shape, sizeof(type) / sizeof(double), reference_##c},
#include "udf_list.h"
#undef X
};
#define ROW_COUNT (sizeof rows / sizeof rows[0])

typedef XLOPER12 *(*Udf)(double, double, double);

static uint64_t bits(double value) {
  uint64_t out = 0;
  memcpy(&out, &value, sizeof out);
  return out;
}

/* Parses "h1,h2,..." (hex bit patterns) into values; returns the count. */
static size_t parse_hex_list(const char *text, double *values, size_t capacity) {
  size_t count = 0;
  while (*text != '\0' && count < capacity) {
    char *end = NULL;
    const uint64_t value = strtoull(text, &end, 16);
    memcpy(&values[count++], &value, sizeof value);
    text = (*end == ',') ? end + 1 : end;
    if (*end != ',') {
      break;
    }
  }
  return count;
}

/* The fixture row of a function: the first code 0 line "R name loc args code results". */
static int fixture_row(const char *path, const char *c_name, double *args, double *expected, size_t *nexpected) {
  char line[1024];
  FILE *file = fopen(path, "r");
  int found = 0;
  while (file != NULL && !found && fgets(line, (int)sizeof line, file) != NULL) {
    char *fields[6] = {0};
    char *cursor = line;
    size_t count = 0;
    while (count < 6U && cursor != NULL) {
      fields[count++] = cursor;
      cursor = strchr(cursor, '\t');
      if (cursor != NULL) {
        *cursor++ = '\0';
      }
    }
    if (count == 6U && strcmp(fields[0], "R") == 0 && strcmp(fields[1], c_name) == 0 && strcmp(fields[4], "0") == 0) {
      (void)parse_hex_list(fields[3], args, 3U);
      *nexpected = parse_hex_list(fields[5], expected, 2U);
      found = 1;
    }
  }
  if (file != NULL) {
    (void)fclose(file);
  }
  return found;
}

static void check_registration(void) {
  for (size_t i = 0; i < ROW_COUNT; i++) {
    const char *const want[3] = {rows[i].proc, rows[i].types, rows[i].name};
    int seen = 0;
    for (size_t j = 0; j < registered_count; j++) {
      if (strcmp(registered[j].text[0], rows[i].proc) != 0) {
        continue;
      }
      seen++;
      for (size_t k = 1; k < 3U; k++) {
        check(strcmp(registered[j].text[k], want[k]) == 0, "type text or Excel name", rows[i].proc);
      }
      check(strcmp(registered[j].category, "ricemath sky") == 0 && registered[j].args == 10, "category, arguments", rows[i].proc);
      check(strchr(registered[j].text[1], '$') != NULL, "thread safe", rows[i].proc);
    }
    check(seen == 1, "registered once", rows[i].proc);
  }
  check(registered_count == ROW_COUNT, "no other registration", "");
}

static void check_row(const Row *row, Udf udf, const char *tsv) {
  double args[3] = {0.0, 0.0, 0.0};
  double expected[2] = {0.0, 0.0};
  double reference[2] = {0.0, 0.0};
  double got[2] = {0.0, 0.0};
  size_t nexpected = 0;
  const int found = fixture_row(tsv, row->c_name, args, expected, &nexpected);
  check(found && nexpected == row->nout, "fixture row", row->c_name);
  if (found) {
    const XLOPER12 *result = udf(args[0], args[1], args[2]);
    check(row->reference(args, reference) == 0, "C function code 0", row->c_name);
    if (result->xltype == xltypeNum) {
      got[0] = result->val.num;
    }
    for (size_t i = 0; result->xltype == xltypeMulti && i < row->nout; i++) {
      got[i] = result->val.array.lparray[i].val.num;
    }
    check(result->xltype == ((row->nout == 1U) ? xltypeNum : xltypeMulti), "result shape", row->c_name);
    for (size_t i = 0; i < row->nout; i++) {
      check(bits(got[i]) == bits(reference[i]) && bits(got[i]) == bits(expected[i]), "bits equal C function and fixture", row->c_name);
    }
  }
  const double bad[3] = {NAN, 0.5, 0.5};
  const XLOPER12 *error = udf(bad[0], bad[1], bad[2]);
  check(row->reference(bad, reference) != 0, "C function rejects NaN", row->c_name);
  check(error->xltype == xltypeErr && error->val.err == xlerrNum, "invalid input gives #NUM!", row->c_name);
}

int main(int argc, char **argv) {
  WCHAR wide[MAX_PATH];
  WCHAR full[MAX_PATH];
  if (argc != 4) {
    (void)fprintf(stderr, "usage: harness <xll> <fixture_results.tsv> <fixtures folder>\n");
    return 2;
  }
  const int converted = MultiByteToWideChar(CP_ACP, 0, argv[1], -1, wide, MAX_PATH) != 0 && GetFullPathNameW(wide, MAX_PATH, full, NULL) != 0;
  HMODULE xll = converted ? LoadLibraryW(full) : NULL;
  check(xll != NULL, "LoadLibraryW", argv[1]);
  if (xll != NULL) {
    FARPROC open_entry = GetProcAddress(xll, "xlAutoOpen");
    int (*open_function)(void) = NULL;
    check(open_entry != NULL, "xlAutoOpen exported", "");
    if (open_entry != NULL) {
      memcpy(&open_function, &open_entry, sizeof open_function);
      check(open_function() == 1, "xlAutoOpen returns 1", "");
      check_registration();
    }
    for (size_t i = 0; i < ROW_COUNT; i++) {
      FARPROC entry = GetProcAddress(xll, rows[i].proc);
      Udf udf = NULL;
      check(entry != NULL, "UDF exported", rows[i].proc);
      if (entry != NULL) {
        memcpy(&udf, &entry, sizeof udf); /* extra arguments are ignored by the x64 call */
        check_row(&rows[i], udf, argv[2]);
      }
    }
  }
  (void)printf("harness: %d checks, %d failures, %u rows\n", checks, failures, (unsigned)ROW_COUNT);
  return failures == 0 ? 0 : 1;
}
