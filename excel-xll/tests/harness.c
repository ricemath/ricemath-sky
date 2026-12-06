/* Console harness for the XLL: a stand-in host (MdCallBack12), registration and UDF checks.
 * Usage: harness.exe <xll> [more arguments unused in part 1] */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <windows.h> // NOLINT(misc-include-cleaner): initializes Windows header prerequisites
#include <minwindef.h>
#include <libloaderapi.h>
#include <winnt.h>
#include <fileapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include "ricemath_sky.h" // NOLINT(misc-include-cleaner): C types and calls expand from udf_list.h
#include "xll_abi.h"
#include "udf_list.h"
_Static_assert(sizeof(XLOPER12) == 32U, "Excel x64 ABI size");
_Static_assert(offsetof(XLOPER12, xltype) == 24U, "Excel x64 ABI type offset");
#define MAX_CALLS 64U
#define TEXT_MAX 256U
typedef struct {
  char text[4][TEXT_MAX]; /* procedure, type text, Excel name, category */
  int args;
} Registration;
static Registration registered[MAX_CALLS];
static size_t registered_count;
static int failures;
static int checks, reject_registration, free_calls;
static void check(int condition, const char *what, const char *detail) {
  checks++;
  if (!condition) {
    failures++;
    (void)printf("FAIL: %s %s\n", what, detail);
  }
}
static void copy_text(char *to, const XLOPER12 *oper) {
  size_t length = (oper->xltype == xltypeStr && oper->val.str != NULL) ? oper->val.str[0] : 0U;
  length = (length < TEXT_MAX - 1U) ? length : TEXT_MAX - 1U;
  for (size_t i = 0; i < length; i++) {
    to[i] = (char)oper->val.str[i + 1U];
  }
  to[length] = '\0';
}
/* The stand-in host entry point; the XLL finds it with GetProcAddress. */
__declspec(dllexport) int MdCallBack12(int function, int count, XLOPER12 **opers, XLOPER12 *result);
int MdCallBack12(int function, int count, XLOPER12 **opers, XLOPER12 *result) {
  static XCHAR module[] = {8, 'C', ':', '\\', 'x', '.', 'x', 'l', 'l'};
  if (function == xlCoerce && count == 1 && opers != NULL && result != NULL) {
    *result = *opers[0]; return xlretSuccess;
  }
  if (function == xlFree) { free_calls++; return xlretSuccess; }
  if (function == xlfRegister && reject_registration != 0) {
    if (reject_registration == 1) { return 32; }
    result->xltype = xltypeErr; result->val.err = xlerrValue; return xlretSuccess;
  }
  if (function == xlfRegister && count >= 10 && registered_count < MAX_CALLS) {
    Registration *entry = &registered[registered_count++];
    const int slots[4] = {1, 2, 3, 6};
    for (size_t i = 0; i < 4U; i++) {
      copy_text(entry->text[i], opers[slots[i]]);
    }
    entry->args = count;
  }
  if (function == xlfRegister && result != NULL) {
    result->val.num = 1.0;
    result->xltype = xltypeNum;
  } else if (function == xlGetName && result != NULL) {
    result->val.str = module;
    result->xltype = xltypeStr;
  } else if (function != xlFree) {
    return 32;
  }
  return xlretSuccess;
}
typedef struct {
  const char *proc, *types, *name;
  size_t nout;
  int32_t (*reference)(const double *args, double *out);
  XLOPER12 *(*invoke)(FARPROC entry, const double *args);
} Row;
#define HCALL_S1(c) rm_sky_##c(args[0], &value, NULL)
#define HCALL_S3(c) rm_sky_##c(args[0], args[1], args[2], &value, NULL)
#define HPROTO_S1 XLOPER12 *(*udf)(double)
#define HPROTO_S3 XLOPER12 *(*udf)(double, double, double)
#define HINVOKE_S1 udf(args[0])
#define HINVOKE_S3 udf(args[0], args[1], args[2])
#define X(c, id, shape, type, arg_names, help)                    \
  static int32_t reference_##c(const double *args, double *out) { \
    type value = {0};                                             \
    const int32_t code = HCALL_##shape(c);                        \
    memcpy(out, &value, sizeof value);                            \
    return code;                                                  \
  }                                                              \
  static XLOPER12 *invoke_##c(FARPROC entry, const double *args) {   \
    HPROTO_##shape;                                               \
    memcpy((void *)&udf, (const void *)&entry, sizeof udf);                              \
    return HINVOKE_##shape;                                       \
  }
#include "udf_list.h"
#undef X
static const Row rows[] = {
#define X(c, id, shape, type, arg_names, help) \
  {"xll_" #c, XLL_TYPES_##shape, "SKY." #id, (sizeof(type) > sizeof(double)) ? 2U : 1U, reference_##c, invoke_##c},
#include "udf_list.h"
#undef X
};
#define ROW_COUNT (sizeof rows / sizeof rows[0])
static void check_registration(void) {
  for (size_t i = 0; i < ROW_COUNT; i++) {
    int seen = 0;
    for (size_t j = 0; j < registered_count; j++) {
      const Registration *entry = &registered[j];
      seen += strcmp(entry->text[0], rows[i].proc) == 0;
      if (strcmp(entry->text[0], rows[i].proc) == 0) {
        check(strcmp(entry->text[1], rows[i].types) == 0 && strchr(entry->text[1], '$') != NULL, "type text", rows[i].proc);
        check(strcmp(entry->text[2], rows[i].name) == 0, "Excel name", rows[i].proc);
        check(strcmp(entry->text[3], "ricemath sky") == 0 && entry->args == 10, "category", rows[i].proc);
      }
    }
    check(seen == 1, "registered once", rows[i].proc);
  }
  check(registered_count == ROW_COUNT, "no other registration", "");
}
static void check_row(const Row *row, FARPROC entry) {
  const double good[3] = {2451545.0, 0.4, 0.4};
  const double bad[3] = {NAN, 0.5, 0.5};
  double reference[2] = {0.0, 0.0};
  const XLOPER12 *result = row->invoke(entry, good);
  check(row->reference(good, reference) == 0, "C function code 0", row->proc);
  check(result->xltype == ((row->nout == 1U) ? xltypeNum : xltypeMulti), "result shape", row->proc);
  const int scalar = row->nout == 1U && result->xltype == xltypeNum;
  const int multi = row->nout == 2U && result->xltype == xltypeMulti && result->val.array.rows == 1 &&
                    result->val.array.columns == 2 && result->val.array.lparray != NULL;
  check(scalar || multi, "one scalar or one row of numeric cells", row->proc);
  for (size_t i = 0; i < row->nout && i < 2U && (scalar || multi); i++) {
    const double got = (row->nout == 1U) ? result->val.num : result->val.array.lparray[i].val.num;
    uint64_t got_bits = 0;
    uint64_t want_bits = 0;
    memcpy(&got_bits, &got, sizeof got_bits);
    memcpy(&want_bits, &reference[i], sizeof want_bits);
    check(got_bits == want_bits, "bits equal the C function", row->proc);
  }
  result = row->invoke(entry, bad);
  check(row->reference(bad, reference) != 0, "C function rejects NaN", row->proc);
  check(result->xltype == xltypeErr && result->val.err == xlerrNum, "invalid input gives #NUM!", row->proc);
}
int main(int argc, char **argv) {
  WCHAR wide[MAX_PATH];
  WCHAR full[MAX_PATH];
  if (argc < 2) { (void)fprintf(stderr, "usage: harness <xll>\n"); return 2; }
  const DWORD length = MultiByteToWideChar(CP_ACP, 0, argv[1], -1, wide, MAX_PATH) != 0 ?
                       GetFullPathNameW(wide, MAX_PATH, full, NULL) : 0;
  const int converted = length > 0 && length < MAX_PATH;
  HMODULE xll = converted ? LoadLibraryW(full) : NULL;
  FARPROC open_entry = (xll != NULL) ? GetProcAddress(xll, "xlAutoOpen") : NULL;
  int (*open_function)(void) = NULL;
  check(open_entry != NULL, "XLL loads and exports xlAutoOpen", argv[1]);
  if (open_entry != NULL) {
    memcpy((void *)&open_function, (const void *)&open_entry, sizeof open_function);
    check(open_function() == 1, "xlAutoOpen returns 1", "");
    check_registration();
    check(free_calls == 1, "host module name freed", "");
    for (reject_registration = 1; reject_registration <= 2; reject_registration++) {
      check(open_function() == 0, "failed registration rejects open", "");
    }
    check(free_calls == 3, "failed open frees host module name", "");
    for (size_t i = 0; i < ROW_COUNT; i++) {
      FARPROC entry = GetProcAddress(xll, rows[i].proc);
      check(entry != NULL, "UDF exported", rows[i].proc);
      if (entry != NULL) {
        check_row(&rows[i], entry);
      }
    }
  }
  (void)printf("harness: %d checks, %d failures, %u rows\n", checks, failures, (unsigned)ROW_COUNT);
  return failures == 0 ? 0 : 1;
}
