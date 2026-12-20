/* Excel XLL (64-bit Windows) over the static library of capi/. Only msvcrt C functions. */
#include <stdlib.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <windows.h> // IWYU pragma: keep (initializes Windows header prerequisites)
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_sky.h"
#include "xll_abi.h"
#include "udf_list.h"
typedef XLOPER12 *XllResult;
#define XLL_EXPORT __declspec(dllexport)
#define XLL_STR_MAX 255U
#define XLL_ARGS 10
static const char *const udf_rows[][5] = {
#define X(c, id, shape, type, args, help) {"xll_" #c, XLL_TYPES_##shape, "SKY." #id, args, help},
#include "udf_list.h"
#undef X
};
static int excel12v(int function, XLOPER12 *result, int count, XLOPER12 **opers) {
  HMODULE host = GetModuleHandleW(NULL);
  FARPROC entry = (host == NULL) ? NULL : GetProcAddress(host, "MdCallBack12");
  XllCallback12 callback = NULL;
  if (entry == NULL) { return -1; }
  memcpy((void *)&callback, (const void *)&entry, sizeof callback);
  return callback(function, count, opers, result);
}
static void set_kind(XLOPER12 *oper, uint32_t kind) {
  memset(oper, 0, sizeof *oper);
  oper->xltype = kind;
}
/* A counted string in buffer (256 units); 0 when the text is too long. */
static int set_text(XLOPER12 *oper, XCHAR *buffer, const char *text) {
  const size_t length = strlen(text);
  if (length > XLL_STR_MAX) { return 0; }
  buffer[0] = (XCHAR)length;
  for (size_t i = 0; i < length; i++) {
    buffer[i + 1U] = (XCHAR)(unsigned char)text[i];
  }
  oper->val.str = buffer;
  oper->xltype = xltypeStr;
  return 1;
}
static int register_row(const char *const *row, const XLOPER12 *dll) {
  XCHAR buffers[6][XLL_STR_MAX + 1U];
  XLOPER12 opers[XLL_ARGS];
  XLOPER12 *pointers[XLL_ARGS];
  XLOPER12 result;
  const char *const texts[6] = {row[0], row[1], row[2], row[3], "ricemath sky", row[4]};
  const int slots[6] = {1, 2, 3, 4, 6, 9};
  int ok = 1;
  for (int i = 0; i < XLL_ARGS; i++) {
    set_kind(&opers[i], xltypeMissing);
    pointers[i] = &opers[i];
  }
  opers[0] = *dll;
  for (size_t i = 0; i < 6U; i++) { ok = ok && set_text(&opers[slots[i]], buffers[i], texts[i]); }
  set_kind(&opers[5], xltypeNum);
  opers[5].val.num = 1.0; /* macro type 1: a function */
  set_kind(&result, xltypeNil);
  return ok && excel12v(xlfRegister, &result, XLL_ARGS, pointers) == xlretSuccess &&
         result.xltype == xltypeNum;
}
XLL_EXPORT int xlAutoOpen(void);
XLL_EXPORT int xlAutoClose(void);
XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action);
int xlAutoOpen(void) { /* registers every row of udf_list.h */
  XLOPER12 dll;
  XLOPER12 *dll_pointer = &dll;
  set_kind(&dll, xltypeNil);
  if (excel12v(xlGetName, &dll, 0, NULL) != xlretSuccess) { return 0; }
  int ok = dll.xltype == xltypeStr && dll.val.str != NULL;
  for (size_t i = 0; ok && i < sizeof udf_rows / sizeof udf_rows[0]; i++) {
    ok = register_row(udf_rows[i], &dll);
  }
  (void)excel12v(xlFree, NULL, 1, &dll_pointer);
  return ok;
}
int xlAutoClose(void) { return 1; }
XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action) {
  static XCHAR title[] = {12, 'r', 'i', 'c', 'e', 'm', 'a', 't', 'h', ' ', 's', 'k', 'y'};
  static _Thread_local XLOPER12 info;
  const int wanted = action != NULL && ((action->xltype == xltypeNum && action->val.num == 1.0) ||
                                        (action->xltype == xltypeInt && action->val.w == 1));
  set_kind(&info, xltypeErr);
  info.val.err = xlerrValue;
  if (wanted) { info.val.str = title; info.xltype = xltypeStr; }
  return &info;
}
static _Thread_local XLOPER12 udf_result;
static _Thread_local XLOPER12 udf_cells[16];
/* Numeric fields at out: a number, a one-row array, or an error. */
static XLOPER12 *finish(int32_t code, const double *out, size_t count) {
  if (code != RM_SKY_OK || count < 1U || count > 16U) {
    const int32_t kind = code & 0xFF;
    set_kind(&udf_result, xltypeErr);
    udf_result.val.err = (kind == RM_SKY_INVALID_INPUT || kind == RM_SKY_NO_VALUE) ? xlerrNum : xlerrValue;
    return &udf_result;
  }
  for (size_t i = 0; i < count; i++) {
    set_kind(&udf_cells[i], xltypeNum);
    udf_cells[i].val.num = out[i];
  }
  if (count == 1U) {
    udf_result = udf_cells[0];
    return &udf_result;
  }
  set_kind(&udf_result, xltypeMulti);
  udf_result.val.array.lparray = udf_cells;
  udf_result.val.array.rows = 1;
  udf_result.val.array.columns = (int32_t)count;
  return &udf_result;
}
/* Integer conversions check the range before the cast, including NaN. */
static int checked_integer(double value, double low, double high) {
  return value >= low && value <= high && (double)(int64_t)value == value;
}
static int boundary_row(const XLOPER12 *cells, rm_sky_constellation_boundary *row) {
  for (size_t j = 0; j < 4U; j++) {
    if (cells[j].xltype != xltypeNum) { return 0; }
  }
  if (!checked_integer(cells[3].val.num, 0, 16777215)) { return 0; }
  const uint32_t label = (uint32_t)cells[3].val.num;
  row->ra_low = cells[0].val.num;
  row->ra_high = cells[1].val.num;
  row->dec_low = cells[2].val.num;
  row->abbreviation[0] = (uint8_t)(label >> 16);
  row->abbreviation[1] = (uint8_t)((label >> 8) & 255U);
  row->abbreviation[2] = (uint8_t)(label & 255U);
  return 1;
}
/* Convert a numeric four-column range; nil/missing is an empty boundary table. */
static int32_t lookup_rows(double ra, double dec, double jd, int epoch,
                      const XLOPER12 *matrix, rm_sky_constellation *value) {
  const int32_t invalid = epoch != 0 ? 1025 : 769;
  size_t count = 0;
  if (matrix == NULL) { return invalid; }
  if (matrix->xltype == xltypeMulti) {
    if (matrix->val.array.rows < 0 || matrix->val.array.columns != 4 ||
        (matrix->val.array.rows > 0 && matrix->val.array.lparray == NULL)) { return invalid; }
    count = (size_t)matrix->val.array.rows;
  } else if (matrix->xltype != xltypeNil && matrix->xltype != xltypeMissing) { return invalid; }
  if (count > SIZE_MAX / sizeof(rm_sky_constellation_boundary)) { return invalid; }
  rm_sky_constellation_boundary *rows = NULL;
  if (count != 0U) {
    rows = malloc(count * sizeof *rows);
    if (rows == NULL) { return invalid; }
  }
  for (size_t i = 0; i < count; i++) {
    if (!boundary_row(&matrix->val.array.lparray[i * 4U], &rows[i])) { free(rows); return invalid; }
  }
  const int32_t code = epoch != 0 ? rm_sky_constellation_at(ra, dec, jd, rows, count, value, NULL) :
                                  rm_sky_constellation_at_b1875(ra, dec, rows, count, value, NULL);
  free(rows);
  return code;
}
static int32_t lookup(double ra, double dec, double jd, int epoch,
                      const XLOPER12 *matrix, rm_sky_constellation *value) {
  if (matrix == NULL || matrix->xltype == xltypeMulti || matrix->xltype == xltypeNil ||
      matrix->xltype == xltypeMissing) { return lookup_rows(ra, dec, jd, epoch, matrix, value); }
  /* Excel may pass a range reference. Ask the host for its cell values. */
  XLOPER12 source = *matrix;
  XLOPER12 coerced = {0};
  XLOPER12 *input = &source;
  if (excel12v(xlCoerce, &coerced, 1, &input) != xlretSuccess) { return epoch != 0 ? 1025 : 769; }
  const int32_t code = lookup_rows(ra, dec, jd, epoch, &coerced, value);
  XLOPER12 *release = &coerced;
  (void)excel12v(xlFree, NULL, 1, &release);
  return code;
}
#define XLL_PROTO_C2(c) XLL_EXPORT XllResult xll_##c(double a, double b, const XLOPER12 *matrix)
#define XLL_PROTO_C3(c) XLL_EXPORT XllResult xll_##c(double a, double b, double d, const XLOPER12 *matrix)
#define XLL_CALL_C2(c) lookup(a, b, 0.0, 0, matrix, &value)
#define XLL_CALL_C3(c) lookup(a, b, d, 1, matrix, &value)
#define XLL_PACK_rm_sky_constellation(v) (v).has_match, \
  (double)((uint32_t)(v).abbreviation[0] * 65536U + (uint32_t)(v).abbreviation[1] * 256U + (v).abbreviation[2])
#define XLL_PROTO_S1(c) XLL_EXPORT XllResult xll_##c(double a)
#define XLL_PROTO_S2(c) XLL_EXPORT XllResult xll_##c(double a, double b)
#define XLL_PROTO_S3(c) XLL_EXPORT XllResult xll_##c(double a, double b, double d)
#define XLL_PROTO_S4(c) XLL_EXPORT XllResult xll_##c(double a, double b, double d, double e)
#define XLL_PROTO_S5(c) XLL_EXPORT XllResult xll_##c(double a, double b, double d, double e, double f)
#define XLL_PROTO_S6(c) XLL_EXPORT XllResult xll_##c(double a, double b, double d, double e, double f, double g)
#define XLL_PROTO_J3(c) XLL_PROTO_S3(c)
#define XLL_PROTO_A7(c) XLL_EXPORT XllResult xll_##c(double a, double b, double d, double e, double f, double g, double h)
#define XLL_PROTO_T5(c) XLL_EXPORT XllResult xll_##c(double a, double b, double d, double e, double f)
#define XLL_CALL_S1(c) rm_sky_##c(a, &value, NULL)
#define XLL_CALL_S2(c) rm_sky_##c(a, b, &value, NULL)
#define XLL_CALL_S3(c) rm_sky_##c(a, b, d, &value, NULL)
#define XLL_CALL_S4(c) rm_sky_##c(a, b, d, e, &value, NULL)
#define XLL_CALL_S5(c) rm_sky_##c(a, b, d, e, f, &value, NULL)
#define XLL_CALL_S6(c) rm_sky_##c(a, b, d, e, f, g, &value, NULL)
#define XLL_CALL_J3(c) (!checked_integer(a, INT32_MIN, INT32_MAX) ? 257 : \
  !checked_integer(b, 0, UINT32_MAX) ? 513 : rm_sky_##c((int32_t)a, (uint32_t)b, d, &value, NULL))
#define XLL_CALL_T5(c) (!checked_integer(f, INT32_MIN, INT32_MAX) ? 1281 : \
  rm_sky_##c(a, b, d, e, (int32_t)f, &value, NULL))
/* apsis is the second argument of the A7 shape. */
#define XLL_CALL_A7(c) (!checked_integer(b, INT32_MIN, INT32_MAX) ? 513 : \
  rm_sky_##c(a, (int32_t)b, d, e, f, g, h, &value, NULL))
#define XLL_PACK_double(v) (v)
#define XLL_PACK_rm_sky_apsis_event(v) (v).jd_tt, (v).distance
#define XLL_PACK_rm_sky_equatorial(v) (v).right_ascension, (v).declination
#define XLL_PACK_rm_sky_horizontal(v) (v).azimuth, (v).altitude
#define XLL_PACK_rm_sky_nutation_values(v) (v).longitude, (v).obliquity
#define XLL_PACK_rm_sky_ecliptic(v) (v).longitude, (v).latitude
#define XLL_PACK_rm_sky_galactic(v) (v).longitude, (v).latitude
#define XLL_PACK_rm_sky_hour_angle_declination(v) (v).hour_angle, (v).declination
#define XLL_PACK_rm_sky_observer_position(v) (v).rho_sin, (v).rho_cos
#define XLL_PACK_rm_sky_calendar_date_values(v) (double)(v).year, (double)(v).month, (v).day
#define XLL_PACK_rm_sky_moon_quarter(v) (double)(v).quarter, (v).jd_tt
#define XLL_PACK_rm_sky_local_eclipse(v) (double)(v).has_eclipse, (double)(v).has_second_contact, (double)(v).has_third_contact, (double)(v).kind, (v).maximum_jd_tt, (v).maximum_sun_altitude, (v).magnitude, (v).moon_sun_ratio, (v).first_contact_jd_tt, (v).first_contact_sun_altitude, (v).second_contact_jd_tt, (v).second_contact_sun_altitude, (v).third_contact_jd_tt, (v).third_contact_sun_altitude, (v).fourth_contact_jd_tt, (v).fourth_contact_sun_altitude
#define XLL_PACK_rm_sky_day_events(v) (v).rise, (v).transit, (v).set, (double)(v).has_rise, (double)(v).has_transit, (double)(v).has_set
#define XLL_PACK_rm_sky_moon_illumination_values(v) (v).elongation, (v).phase_angle, (v).illuminated_fraction
#define XLL_PACK_rm_sky_sun_position_values(v) (v).true_longitude, (v).apparent_longitude, (v).distance, (v).right_ascension, (v).declination
#define XLL_PACK_rm_sky_moon_position_values(v) (v).longitude, (v).latitude, (v).distance, (v).parallax, (v).apparent_longitude, (v).right_ascension, (v).declination
#define X(c, id, shape, type, args, help) XLL_PROTO_##shape(c);
#include "udf_list.h"
#undef X
#define X(c, id, shape, type, args, help)                         \
  XLL_PROTO_##shape(c) {                                          \
    type value = {0};                                            \
    const int32_t code = XLL_CALL_##shape(c);                     \
    const double out[] = {XLL_PACK_##type(value)};                \
    return finish(code, out, sizeof out / sizeof out[0]);         \
  }
#include "udf_list.h"
#undef X
