/* Excel XLL (64-bit Windows) over the static library of capi/. Registration, error
 * mapping and the UDFs listed in udf_list.h. Only C library functions that msvcrt has. */
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <windows.h>

#include "ricemath_sky.h"
#include "xll_abi.h"
#include "udf_list.h"

#define XLL_EXPORT __declspec(dllexport)
#define XLL_STR_MAX 255U
#define XLL_REGISTER_ARGS 10

typedef struct {
  const char *proc;
  const char *types;
  const char *name;
  const char *args;
  const char *help;
} UdfRow;

static const UdfRow udf_rows[] = {
#define X(c, id, shape, type, args, help) {"xll_" #c, XLL_TYPES_##shape, "SKY." #id, args, help},
#include "udf_list.h"
#undef X
};

/* Calls the host. A host without MdCallBack12 (not Excel) gives -1. */
static int excel12v(int function, XLOPER12 *result, int count, XLOPER12 **opers) {
  HMODULE host = GetModuleHandleW(NULL);
  FARPROC entry = (host == NULL) ? NULL : GetProcAddress(host, "MdCallBack12");
  XllCallback12 callback = NULL;
  if (entry == NULL) {
    return -1;
  }
  memcpy(&callback, &entry, sizeof callback);
  return callback(function, count, opers, result);
}

/* A counted string in buffer (256 units). Returns 0 when text is too long. */
static int set_text(XLOPER12 *oper, XCHAR *buffer, const char *text) {
  size_t length = strlen(text);
  if (length > XLL_STR_MAX) {
    return 0;
  }
  buffer[0] = (XCHAR)length;
  for (size_t i = 0; i < length; i++) {
    buffer[i + 1U] = (XCHAR)(unsigned char)text[i];
  }
  oper->val.str = buffer;
  oper->xltype = xltypeStr;
  return 1;
}

static void set_kind(XLOPER12 *oper, uint32_t kind) {
  memset(oper, 0, sizeof *oper);
  oper->xltype = kind;
}

static int register_row(const UdfRow *row, const XLOPER12 *dll) {
  XCHAR buffers[6][XLL_STR_MAX + 1U];
  XLOPER12 opers[XLL_REGISTER_ARGS];
  XLOPER12 *pointers[XLL_REGISTER_ARGS];
  XLOPER12 result;
  const char *texts[6] = {row->proc, row->types, row->name, row->args, "ricemath sky", row->help};
  const int slots[6] = {1, 2, 3, 4, 6, 9};
  int ok = 1;
  for (int i = 0; i < XLL_REGISTER_ARGS; i++) {
    set_kind(&opers[i], xltypeMissing);
    pointers[i] = &opers[i];
  }
  opers[0] = *dll;
  for (size_t i = 0; i < 6U; i++) {
    ok = ok && set_text(&opers[slots[i]], buffers[i], texts[i]);
  }
  set_kind(&opers[5], xltypeNum);
  opers[5].val.num = 1.0; /* macro type 1: a function */
  set_kind(&result, xltypeNil);
  return ok && excel12v(xlfRegister, &result, XLL_REGISTER_ARGS, pointers) == xlretSuccess;
}

XLL_EXPORT int xlAutoOpen(void);
XLL_EXPORT int xlAutoClose(void);
XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action);

int xlAutoOpen(void) {
  XLOPER12 dll;
  XLOPER12 *dll_pointer = &dll;
  set_kind(&dll, xltypeNil);
  if (excel12v(xlGetName, &dll, 0, NULL) != xlretSuccess) {
    return 0;
  }
  for (size_t i = 0; i < sizeof udf_rows / sizeof udf_rows[0]; i++) {
    (void)register_row(&udf_rows[i], &dll);
  }
  (void)excel12v(xlFree, NULL, 1, &dll_pointer);
  return 1;
}

int xlAutoClose(void) { return 1; }

XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action) {
  static XCHAR title[] = {12, 'r', 'i', 'c', 'e', 'm', 'a', 't', 'h', ' ', 's', 'k', 'y'};
  static XLOPER12 info;
  const int wanted = (action != NULL) &&
                     ((action->xltype == xltypeNum && action->val.num == 1.0) ||
                      (action->xltype == xltypeInt && action->val.w == 1));
  set_kind(&info, xltypeErr);
  info.val.err = xlerrValue;
  if (wanted) {
    info.val.str = title;
    info.xltype = xltypeStr;
  }
  return &info;
}

/* The result of a UDF: one value per thread, no xlbitDLLFree. */
static _Thread_local XLOPER12 udf_result;
static _Thread_local XLOPER12 udf_cells[2];

static XLOPER12 *fail(int32_t code) {
  const int32_t kind = code & 0xFF;
  set_kind(&udf_result, xltypeErr);
  udf_result.val.err = (kind == RM_SKY_INVALID_INPUT || kind == RM_SKY_NO_VALUE) ? xlerrNum : xlerrValue;
  return &udf_result;
}

/* Code 0 and size bytes of doubles (1 or 2 of them) at out: a number or a one-row array. */
static XLOPER12 *finish(int32_t code, const void *out, size_t size) {
  double values[2] = {0.0, 0.0};
  const size_t count = size / sizeof(double);
  if (code != RM_SKY_OK) {
    return fail(code);
  }
  if (count < 1U || count > 2U || size > sizeof values) {
    return fail(RM_SKY_UNKNOWN_ERROR);
  }
  memcpy(values, out, size);
  if (count == 1U) {
    set_kind(&udf_result, xltypeNum);
    udf_result.val.num = values[0];
    return &udf_result;
  }
  for (size_t i = 0; i < count; i++) {
    set_kind(&udf_cells[i], xltypeNum);
    udf_cells[i].val.num = values[i];
  }
  set_kind(&udf_result, xltypeMulti);
  udf_result.val.array.lparray = udf_cells;
  udf_result.val.array.rows = 1;
  udf_result.val.array.columns = (int32_t)count;
  return &udf_result;
}

#define XLL_PROTO_S1(c) XLL_EXPORT XLOPER12 *xll_##c(double a)
#define XLL_PROTO_S3(c) XLL_EXPORT XLOPER12 *xll_##c(double a, double b, double d)
#define XLL_CALL_S1(c) rm_sky_##c(a, &out, NULL)
#define XLL_CALL_S3(c) rm_sky_##c(a, b, d, &out, NULL)

#define X(c, id, shape, type, args, help) XLL_PROTO_##shape(c);
#include "udf_list.h"
#undef X

#define X(c, id, shape, type, args, help) \
  XLL_PROTO_##shape(c) {                  \
    type out = {0};                       \
    return finish(XLL_CALL_##shape(c), &out, sizeof out); \
  }
#include "udf_list.h"
#undef X
