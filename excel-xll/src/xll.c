/* Excel XLL (64-bit Windows) over the static library of capi/. Only msvcrt C functions. */
#include <stdlib.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <windows.h> // IWYU pragma: keep (initializes Windows header prerequisites)
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_sky.h"
#include "ricemath_sky_batch.h" // IWYU pragma: keep (batch C calls expand from udf_batch_list.h)
#include "ricemath_sky_uncertain.h"
#include "xll_abi.h"
#include "udf_list.h"
#include "udf_u_abi.h" // IWYU pragma: keep (U row tables)
#include "udf_batch_list.h"
typedef XLOPER12 *XllResult;
#define XLL_EXPORT __declspec(dllexport)
#define XLL_STR_MAX 255U
#define XLL_ARGS 10
static const char *const udf_rows[][5] = {
  {"xll_version", "Q$", "SKY.VERSION", "", "C library version text."},
#define X(c, id, shape, type, args, help) {"xll_" #c, XLL_TYPES_##shape, "SKY." #id, args, help},
#include "udf_list.h"
#undef X
#define XB(c, id, k, scalar, args, help) {"xll_" #c, XLL_TYPES_B##k, "SKY." #id, args, help},
#include "udf_batch_list.h"
#undef XB
#define XU(c, id, n, pre, nin, nout, types, argtext, help, names) \
  {"xll_" #c "_u", types, "SKY." id, argtext, help},
#include "udf_u_list.h"
#undef XU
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
XLL_EXPORT XllResult xll_version(void);
XllResult xll_version(void) {
  static _Thread_local XLOPER12 result;
  static _Thread_local XCHAR text[XLL_STR_MAX + 1U];
  if (!set_text(&result, text, rm_sky_version())) {
    set_kind(&result, xltypeErr);
    result.val.err = xlerrValue;
  }
  return &result;
}
static _Thread_local XLOPER12 udf_result;
static _Thread_local XLOPER12 udf_cells[21];
/* Numeric fields at out: a number, a one-row array, or an error. */
static XLOPER12 *finish(int32_t code, const double *out, size_t count) {
  if (code != RM_SKY_OK || count < 1U || count > 21U) {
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
#define XLL_PROTO_D6(c) XLL_PROTO_S6(c)
#define XLL_PROTO_J3(c) XLL_PROTO_S3(c)
#define XLL_PROTO_I1(c) XLL_PROTO_S1(c)
#define XLL_PROTO_W1(c) XLL_PROTO_S1(c)
#define XLL_PROTO_I2(c) XLL_PROTO_S2(c)
#define XLL_PROTO_I3(c) XLL_PROTO_S3(c)
#define XLL_PROTO_A7(c) XLL_EXPORT XllResult xll_##c(double a, double b, double d, double e, double f, double g, double h)
#define XLL_PROTO_T5(c) XLL_EXPORT XllResult xll_##c(double a, double b, double d, double e, double f)
#define XLL_CALL_S1(c) rm_sky_##c(a, &value, NULL)
#define XLL_CALL_S2(c) rm_sky_##c(a, b, &value, NULL)
#define XLL_CALL_S3(c) rm_sky_##c(a, b, d, &value, NULL)
#define XLL_CALL_S4(c) rm_sky_##c(a, b, d, e, &value, NULL)
#define XLL_CALL_S5(c) rm_sky_##c(a, b, d, e, f, &value, NULL)
#define XLL_CALL_S6(c) rm_sky_##c(a, b, d, e, f, g, &value, NULL)
#define XLL_CALL_D6(c) (!checked_integer(a, INT32_MIN, INT32_MAX) ? 257 : \
  !checked_integer(b, INT32_MIN, INT32_MAX) ? 513 : \
  !checked_integer(d, INT32_MIN, INT32_MAX) ? 769 : \
  rm_sky_##c((int32_t)a, (int32_t)b, (int32_t)d, e, f, g, &value, NULL))
#define XLL_CALL_J3(c) (!checked_integer(a, INT32_MIN, INT32_MAX) ? 257 : \
  !checked_integer(b, 0, UINT32_MAX) ? 513 : rm_sky_##c((int32_t)a, (uint32_t)b, d, &value, NULL))
#define XLL_CALL_I1(c) (!checked_integer(a, INT32_MIN, INT32_MAX) ? 257 : \
  rm_sky_##c((int32_t)a, &value.month, &value.day, NULL))
#define XLL_CALL_W1(c) rm_sky_##c(a, &value.umbra, &value.penumbra, NULL)
#define XLL_CALL_I2(c) (!checked_integer(a, INT32_MIN, INT32_MAX) ? 257 : \
  !checked_integer(b, 0, UINT32_MAX) ? 513 : rm_sky_##c((int32_t)a, (uint32_t)b, &value, NULL))
#define XLL_CALL_I3(c) (!checked_integer(a, INT32_MIN, INT32_MAX) ? 257 : \
  !checked_integer(b, 0, UINT32_MAX) ? 513 : !checked_integer(d, 0, UINT32_MAX) ? 769 : \
  rm_sky_##c((int32_t)a, (uint32_t)b, (uint32_t)d, &value, NULL))
#define XLL_CALL_T5(c) (!checked_integer(f, INT32_MIN, INT32_MAX) ? 1281 : \
  rm_sky_##c(a, b, d, e, (int32_t)f, &value, NULL))
/* apsis is the second argument of the A7 shape. */
#define XLL_CALL_A7(c) (!checked_integer(b, INT32_MIN, INT32_MAX) ? 513 : \
  rm_sky_##c(a, (int32_t)b, d, e, f, g, h, &value, NULL))
#define XLL_PACK_rm_sky_sun_times_values(v) (v).sunrise, (v).noon, (v).sunset, (v).civil_dawn, (v).civil_dusk, (v).nautical_dawn, (v).nautical_dusk, (v).astronomical_dawn, (v).astronomical_dusk, (double)(v).has_sunrise, (double)(v).has_noon, (double)(v).has_sunset, (double)(v).has_civil_dawn, (double)(v).has_civil_dusk, (double)(v).has_nautical_dawn, (double)(v).has_nautical_dusk, (double)(v).has_astronomical_dawn, (double)(v).has_astronomical_dusk, (v).day_length, (double)(v).kind, (v).delta_t
#define XLL_PACK_double(v) (v)
#define XLL_PACK_uint32_t(v) (double)(v)
#define XLL_PACK_xll_month_day(v) (double)(v).month, (double)(v).day
#define XLL_PACK_xll_shadow_radii(v) (v).umbra, (v).penumbra
#define XLL_PACK_rm_sky_moon_apsis(v) (double)(v).perigee, (v).jd_tt, (v).distance
#define XLL_PACK_rm_sky_moon_node(v) (double)(v).ascending, (v).jd_tt
#define XLL_PACK_rm_sky_lunar_eclipse(v) (double)(v).kind, (v).jd_tt, (v).separation, (v).umbral_magnitude, (v).penumbral_magnitude
#define XLL_PACK_rm_sky_solar_eclipse(v) (double)(v).kind, (v).jd_tt, (v).axis_distance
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

/* Table calls: numeric ranges in, one row of three cells for each input row out: value, index of the
 * first invalid input (-1 when none), its error code (0 when none). Lengths must match. */
static _Thread_local XLOPER12 *batch_cells;
static _Thread_local size_t batch_capacity;
static int batch_read_cells(const XLOPER12 *in, double **values, size_t *count) {
  size_t n = 1U;
  const XLOPER12 *cells = in;
  if (in->xltype == xltypeMulti) {
    if (in->val.array.rows < 1 || in->val.array.columns < 1 || in->val.array.lparray == NULL) { return 0; }
    n = (size_t)in->val.array.rows * (size_t)in->val.array.columns;
    cells = in->val.array.lparray;
  } else if (in->xltype != xltypeNum) { return 0; }
  double *copy = malloc(n * sizeof *copy);
  if (copy == NULL) { return 0; }
  for (size_t i = 0; i < n; i++) {
    if (cells[i].xltype != xltypeNum) { free(copy); return 0; }
    copy[i] = cells[i].val.num;
  }
  *values = copy;
  *count = n;
  return 1;
}
/* A number or a range of numbers; a reference is coerced by the host first. */
static int batch_read(const XLOPER12 *in, double **values, size_t *count) {
  if (in == NULL) { return 0; }
  if (in->xltype == xltypeMulti || in->xltype == xltypeNum) { return batch_read_cells(in, values, count); }
  XLOPER12 source = *in;
  XLOPER12 coerced = {0};
  XLOPER12 *input = &source;
  if (excel12v(xlCoerce, &coerced, 1, &input) != xlretSuccess) { return 0; }
  const int ok = batch_read_cells(&coerced, values, count);
  XLOPER12 *release = &coerced;
  (void)excel12v(xlFree, NULL, 1, &release);
  return ok;
}
static XLOPER12 *batch_error(void) {
  set_kind(&udf_result, xltypeErr);
  udf_result.val.err = xlerrValue;
  return &udf_result;
}
static XLOPER12 *batch_finish(int32_t code, const rm_sky_error_detail *detail, const double *out, size_t n) {
  const int element = code != RM_SKY_OK && (detail->set & RM_SKY_DETAIL_INDEX) != 0U;
  if ((code != RM_SKY_OK && !element) || n == 0U || n > (size_t)INT32_MAX / 3U) { return batch_error(); }
  if (batch_capacity < n * 3U) {
    XLOPER12 *grown = realloc(batch_cells, n * 3U * sizeof *grown);
    if (grown == NULL) { return batch_error(); }
    batch_cells = grown;
    batch_capacity = n * 3U;
  }
  const double index = element ? (double)detail->index : -1.0;
  const double status = element ? (double)code : 0.0;
  for (size_t i = 0; i < n; i++) {
    const double row[3] = {out[i], index, status};
    for (size_t j = 0; j < 3U; j++) {
      set_kind(&batch_cells[i * 3U + j], xltypeNum);
      batch_cells[i * 3U + j].val.num = row[j];
    }
  }
  set_kind(&udf_result, xltypeMulti);
  udf_result.val.array.lparray = batch_cells;
  udf_result.val.array.rows = (int32_t)n;
  udf_result.val.array.columns = 3;
  return &udf_result;
}
#define XLL_BATCH_PROTO_1(c) XLL_EXPORT XllResult xll_##c(const XLOPER12 *first)
#define XLL_BATCH_PROTO_2(c) XLL_EXPORT XllResult xll_##c(const XLOPER12 *first, const XLOPER12 *second)
#define XLL_BATCH_VARS_1 double *x = NULL; size_t nx = 0;
#define XLL_BATCH_VARS_2 double *x = NULL; double *y = NULL; size_t nx = 0; size_t ny = 0;
#define XLL_BATCH_FREE_1 free(x)
#define XLL_BATCH_FREE_2 free(x); free(y)
#define XLL_BATCH_READ_1() batch_read(first, &x, &nx)
#define XLL_BATCH_READ_2() (batch_read(first, &x, &nx) && batch_read(second, &y, &ny))
#define XLL_BATCH_CALL_1(c) rm_sky_##c(x, nx, out, n, &detail)
#define XLL_BATCH_CALL_2(c) rm_sky_##c(x, nx, y, ny, out, n, &detail)
#define XB(c, id, k, scalar, args, help) XLL_BATCH_PROTO_##k(c);
#include "udf_batch_list.h"
#undef XB
#define XB(c, id, k, scalar, args, help)                                        \
  XLL_BATCH_PROTO_##k(c) {                                                      \
    XLL_BATCH_VARS_##k                                                          \
    double *out = NULL;                                                         \
    rm_sky_error_detail detail = {0};                                           \
    XLOPER12 *result = batch_error();                                           \
    if (XLL_BATCH_READ_##k()) {                                                 \
      const size_t n = nx;                                                      \
      out = calloc(n, sizeof *out);                                             \
      if (out != NULL) {                                                        \
        const int32_t code = XLL_BATCH_CALL_##k(c);                             \
        result = batch_finish(code, &detail, out, n);                           \
      }                                                                         \
    }                                                                           \
    XLL_BATCH_FREE_##k;                                                         \
    free(out);                                                                  \
    return result;                                                              \
  }
#include "udf_batch_list.h"
#undef XB

/* The _U functions: inputs, then one standard deviation for each real input. The result is one row
 * of three cells for each output: value, std_dev, note. */
#define XLL_UMAX_OUT 8U
static _Thread_local XLOPER12 u_cells[XLL_UMAX_OUT * 3U];
static _Thread_local XCHAR u_text[XLL_UMAX_OUT][XLL_STR_MAX + 1U];
static size_t u_append(char *buffer, size_t used, const char *text) {
  const size_t length = strlen(text);
  const size_t room = XLL_STR_MAX - used;
  const size_t take = length < room ? length : room;
  memcpy(buffer + used, text, take);
  return used + take;
}
/* The name at position (1 based) in a comma list, or "an input". */
static size_t u_name(char *buffer, size_t used, const char *names, int32_t position) {
  const char *start = names;
  for (int32_t i = 1; i < position && start != NULL; i++) {
    const char *comma = strchr(start, ',');
    start = comma == NULL ? NULL : comma + 1;
  }
  if (position < 1 || start == NULL) { return u_append(buffer, used, "an input"); }
  const char *end = strchr(start, ',');
  const size_t length = end == NULL ? strlen(start) : (size_t)(end - start);
  const size_t room = XLL_STR_MAX - used;
  const size_t take = length < room ? length : room;
  memcpy(buffer + used, start, take);
  return used + take;
}
static void u_note(size_t k, int32_t note, const char *names) {
  char text[XLL_STR_MAX + 1U] = {0};
  size_t used = 0;
  const int32_t position = note >> 8;
  if ((note & 0xFF) == RM_SKY_NOTE_NEAR_LIMIT) {
    used = u_append(text, used, "near_limit: ");
    used = u_name(text, used, names, position);
    used = u_append(text, used, " is within two standard deviations of a limit or a corner");
  } else if ((note & 0xFF) == RM_SKY_NOTE_UNAVAILABLE) {
    used = u_append(text, used, "unavailable: ");
    if (position > 0) {
      used = u_append(text, used, "no single slope with respect to ");
      used = u_name(text, used, names, position);
    } else {
      used = u_append(text, used, "the output has a jump");
    }
  }
  u_text[k][0] = (XCHAR)used;
  for (size_t i = 0; i < used; i++) { u_text[k][i + 1U] = (XCHAR)(unsigned char)text[i]; }
  set_kind(&u_cells[k * 3U + 2U], xltypeStr);
  u_cells[k * 3U + 2U].val.str = u_text[k];
}
static XLOPER12 *u_finish(int32_t code, const double *value, const double *deviation,
                          const int32_t *note, size_t count, const char *names) {
  if (code != RM_SKY_OK || count < 1U || count > XLL_UMAX_OUT) { return finish(code != RM_SKY_OK ? code : 1, NULL, 0U); }
  for (size_t k = 0; k < count; k++) {
    const int gone = (note[k] & 0xFF) == RM_SKY_NOTE_UNAVAILABLE;
    set_kind(&u_cells[k * 3U], gone ? xltypeErr : xltypeNum);
    set_kind(&u_cells[k * 3U + 1U], gone ? xltypeErr : xltypeNum);
    if (gone) {
      u_cells[k * 3U].val.err = xlerrNA;
      u_cells[k * 3U + 1U].val.err = xlerrNA;
    } else {
      u_cells[k * 3U].val.num = value[k];
      u_cells[k * 3U + 1U].val.num = deviation[k];
    }
    u_note(k, note[k], names);
  }
  set_kind(&udf_result, xltypeMulti);
  udf_result.val.array.lparray = u_cells;
  udf_result.val.array.rows = (int32_t)count;
  udf_result.val.array.columns = 3;
  return &udf_result;
}
#define XLL_UCALL_0(c, nin) rm_sky_##c##_propagate(a, a + (nin), NULL, ov, os, on, NULL, NULL)
#define XLL_UCALL_2(c, nin) (!checked_integer(a[0], INT32_MIN, INT32_MAX) ? 257 : \
  !checked_integer(a[1], 0, UINT32_MAX) ? 513 : \
  rm_sky_##c##_propagate((int32_t)a[0], (uint32_t)a[1], a + 2, a + 2 + (nin), NULL, ov, os, on, NULL, NULL))
#define XU(c, id, n, pre, nin, nout, types, argtext, help, names) XLL_UPROTO_##n(c);
#include "udf_u_list.h"
#undef XU
#define XU(c, id, n, pre, nin, nout, types, argtext, help, names)             \
  XLL_UPROTO_##n(c) {                                                      \
    const double a[] = {XLL_UARGV_##n};                                    \
    double ov[nout] = {0};                                                 \
    double os[nout] = {0};                                                 \
    int32_t on[nout] = {0};                                                \
    const int32_t code = XLL_UCALL_##pre(c, nin);                          \
    return u_finish(code, ov, os, on, nout, names);                        \
  }
#include "udf_u_list.h"
#undef XU
