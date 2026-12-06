/* Console harness for the XLL: a stand-in host (MdCallBack12), registration checks and
 * UDF checks against the C library and the fixture results.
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
#define LINE_MAX_LEN 1024U
#define HOST_FAILED 32

typedef struct {
  char proc[TEXT_MAX];
  char types[TEXT_MAX];
  char name[TEXT_MAX];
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
  size_t length = 0;
  to[0] = '\0';
  if (oper->xltype != xltypeStr || oper->val.str == NULL) {
    return;
  }
  length = oper->val.str[0];
  for (size_t i = 0; i < length && i + 1U < TEXT_MAX; i++) {
    to[i] = (char)oper->val.str[i + 1U];
    to[i + 1U] = '\0';
  }
}

static void record_registration(int count, XLOPER12 **opers) {
  if (registered_count >= MAX_CALLS || count < 10) {
    return;
  }
  Registration *entry = &registered[registered_count++];
  copy_text(entry->proc, opers[1]);
  copy_text(entry->types, opers[2]);
  copy_text(entry->name, opers[3]);
  copy_text(entry->category, opers[6]);
  entry->args = count;
}

/* The stand-in host entry point; the XLL finds it with GetProcAddress. */
__declspec(dllexport) int MdCallBack12(int function, int count, XLOPER12 **opers, XLOPER12 *result);

int MdCallBack12(int function, int count, XLOPER12 **opers, XLOPER12 *result) {
  static XCHAR module[] = {8, 'C', ':', '\\', 'x', '.', 'x', 'l', 'l'};
  if (function == xlfRegister) {
    record_registration(count, opers);
    if (result != NULL) {
      result->val.num = 1.0;
      result->xltype = xltypeNum;
    }
    return xlretSuccess;
  }
  if (function == xlGetName && result != NULL) {
    result->val.str = module;
    result->xltype = xltypeStr;
    return xlretSuccess;
  }
  if (function == xlCoerce && result != NULL && count >= 1) {
    *result = *opers[0];
    return xlretSuccess;
  }
  return (function == xlFree) ? xlretSuccess : HOST_FAILED;
}

typedef struct {
  const char *c_name;
  const char *proc;
  const char *types;
  const char *name;
  size_t nargs;
  size_t nout;
  int32_t (*reference)(const double *args, double *out);
} Row;

#define HCALL_S1(c) rm_sky_##c(args[0], &value, NULL)
#define HCALL_S3(c) rm_sky_##c(args[0], args[1], args[2], &value, NULL)
#define X(c, id, shape, type, arg_names, help)                \
  static int32_t reference_##c(const double *args, double *out) { \
    type value = {0};                                         \
    const int32_t code = HCALL_##shape(c);                    \
    memcpy(out, &value, sizeof value);                        \
    return code;                                              \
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

typedef XLOPER12 *(*Udf1)(double);
typedef XLOPER12 *(*Udf3)(double, double, double);

static XLOPER12 *call_udf(void (*entry)(void), size_t nargs, const double *args) {
  if (nargs == 1U) {
    Udf1 function = NULL;
    memcpy(&function, &entry, sizeof function);
    return function(args[0]);
  }
  Udf3 function = NULL;
  memcpy(&function, &entry, sizeof function);
  return function(args[0], args[1], args[2]);
}

static uint64_t bits(double value) {
  uint64_t out = 0;
  memcpy(&out, &value, sizeof out);
  return out;
}

static double from_bits(uint64_t value) {
  double out = 0.0;
  memcpy(&out, &value, sizeof out);
  return out;
}

/* Parses "h1,h2,..." (hex bit patterns) into values; returns the count. */
static size_t parse_hex_list(const char *text, double *values, size_t capacity) {
  size_t count = 0;
  const char *cursor = text;
  while (*cursor != '\0' && count < capacity) {
    char *end = NULL;
    values[count++] = from_bits(strtoull(cursor, &end, 16));
    cursor = (*end == ',') ? end + 1 : end;
    if (end == cursor && *end != ',') {
      break;
    }
  }
  return count;
}

/* Splits a tab separated line into at most max fields (in place). */
static size_t split_tabs(char *line, char **fields, size_t max) {
  size_t count = 0;
  char *cursor = line;
  while (count < max) {
    fields[count++] = cursor;
    cursor = strchr(cursor, '\t');
    if (cursor == NULL) {
      break;
    }
    *cursor++ = '\0';
  }
  return count;
}

static int result_values(const XLOPER12 *result, double *out, size_t capacity) {
  if (result->xltype == xltypeNum && capacity >= 1U) {
    out[0] = result->val.num;
    return 1;
  }
  if (result->xltype == xltypeMulti && result->val.array.rows == 1 && result->val.array.columns == 2 && capacity >= 2U) {
    for (size_t i = 0; i < 2U; i++) {
      out[i] = result->val.array.lparray[i].val.num;
    }
    return 2;
  }
  return 0;
}

static void check_registration(void) {
  for (size_t i = 0; i < ROW_COUNT; i++) {
    int seen = 0;
    for (size_t j = 0; j < registered_count; j++) {
      if (strcmp(registered[j].proc, rows[i].proc) == 0) {
        seen++;
        check(strcmp(registered[j].types, rows[i].types) == 0, "type text", rows[i].proc);
        check(strcmp(registered[j].name, rows[i].name) == 0, "Excel name", rows[i].proc);
        check(strcmp(registered[j].category, "ricemath sky") == 0, "category", rows[i].proc);
        check(registered[j].args == 10, "register argument count", rows[i].proc);
        check(strchr(registered[j].types, '$') != NULL, "thread safe", rows[i].proc);
      }
    }
    check(seen == 1, "registered once", rows[i].proc);
  }
  check(registered_count == ROW_COUNT, "no other registration", "");
}

/* The fixture row of a function: the first code 0 line "R name loc args code results". */
static int fixture_row(const char *path, const char *c_name, double *args, double *expected, size_t *nexpected) {
  char line[LINE_MAX_LEN];
  FILE *file = fopen(path, "r");
  int found = 0;
  while (file != NULL && !found && fgets(line, (int)sizeof line, file) != NULL) {
    char *fields[8] = {0};
    const size_t count = split_tabs(line, fields, 8U);
    if (count >= 6U && strcmp(fields[0], "R") == 0 && strcmp(fields[1], c_name) == 0 && strcmp(fields[4], "0") == 0) {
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

static void check_row(const Row *row, void (*entry)(void), const char *tsv) {
  double args[3] = {0.0, 0.0, 0.0};
  double expected[2] = {0.0, 0.0};
  double reference[2] = {0.0, 0.0};
  double got[2] = {0.0, 0.0};
  size_t nexpected = 0;
  const int found = fixture_row(tsv, row->c_name, args, expected, &nexpected);
  check(found && nexpected == row->nout, "fixture row", row->c_name);
  if (found) {
    const XLOPER12 *result = call_udf(entry, row->nargs, args);
    const int n = result_values(result, got, 2U);
    check(row->reference(args, reference) == 0, "C function code 0", row->c_name);
    check(n > 0 && (size_t)n == row->nout, "result shape", row->c_name);
    for (size_t i = 0; i < row->nout; i++) {
      check(bits(got[i]) == bits(reference[i]), "bits equal the C function", row->c_name);
      check(bits(got[i]) == bits(expected[i]), "bits equal the fixture result", row->c_name);
    }
  }
  double bad[3] = {NAN, 0.5, 0.5};
  const XLOPER12 *error = call_udf(entry, row->nargs, bad);
  check(row->reference(bad, reference) != 0, "C function rejects NaN", row->c_name);
  check(error->xltype == xltypeErr && error->val.err == xlerrNum, "invalid input gives #NUM!", row->c_name);
}

static HMODULE load_xll(const char *path) {
  WCHAR wide[MAX_PATH];
  WCHAR full[MAX_PATH];
  if (MultiByteToWideChar(CP_ACP, 0, path, -1, wide, MAX_PATH) == 0 ||
      GetFullPathNameW(wide, MAX_PATH, full, NULL) == 0) {
    return NULL;
  }
  return LoadLibraryW(full);
}

int main(int argc, char **argv) {
  if (argc != 4) {
    (void)fprintf(stderr, "usage: harness <xll> <fixture_results.tsv> <fixtures folder>\n");
    return 2;
  }
  char fixture_path[MAX_PATH];
  (void)snprintf(fixture_path, sizeof fixture_path, "%s/values.tsv", argv[3]);
  FILE *fixtures = fopen(fixture_path, "r");
  check(fixtures != NULL, "fixtures folder has values.tsv", fixture_path);
  if (fixtures != NULL) {
    (void)fclose(fixtures);
  }
  HMODULE xll = load_xll(argv[1]);
  check(xll != NULL, "LoadLibraryW", argv[1]);
  if (xll != NULL) {
    void (*open_entry)(void) = (void (*)(void))GetProcAddress(xll, "xlAutoOpen");
    int (*open_function)(void) = NULL;
    check(open_entry != NULL, "xlAutoOpen exported", "");
    if (open_entry != NULL) {
      memcpy(&open_function, &open_entry, sizeof open_function);
      check(open_function() == 1, "xlAutoOpen returns 1", "");
      check_registration();
    }
    for (size_t i = 0; i < ROW_COUNT; i++) {
      void (*entry)(void) = (void (*)(void))GetProcAddress(xll, rows[i].proc);
      check(entry != NULL, "UDF exported", rows[i].proc);
      if (entry != NULL) {
        check_row(&rows[i], entry, argv[2]);
      }
    }
  }
  (void)printf("harness: %d checks, %d failures, %u rows\n", checks, failures, (unsigned)ROW_COUNT);
  return failures == 0 ? 0 : 1;
}
