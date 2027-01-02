/* Console harness for the XLL: a stand-in host (MdCallBack12), registration and UDF checks.
 * Usage: harness.exe <xll> <results> <fixtures> */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h> // IWYU pragma: keep (initializes Windows header prerequisites)
#include <minwindef.h>
#include <libloaderapi.h>
#include <winnt.h>
#include <fileapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include "ricemath_sky.h" // IWYU pragma: keep (C calls expand from udf_list.h)
#include "ricemath_sky_uncertain.h" // IWYU pragma: keep (rm_sky_note_text and the note kinds)
#include "xll_abi.h"
#include "udf_list.h"
#include "udf_batch_list.h"
#include "udf_u_abi.h" // IWYU pragma: keep (U row tables)
enum {
#define XB(c, id, k, scalar, args, help) BATCH_ENUM_##c,
#include "udf_batch_list.h"
#undef XB
  BATCH_TOTAL
};
_Static_assert(sizeof(XLOPER12) == 32U, "Excel x64 ABI size");
_Static_assert(offsetof(XLOPER12, xltype) == 24U, "Excel x64 ABI type offset");
#define MAX_CALLS 128U
#define TEXT_MAX 256U
typedef struct {
  char text[4][TEXT_MAX]; /* procedure, type text, Excel name, category */
  int args;
} Registration;
static Registration registered[MAX_CALLS];
static size_t registered_count;
static int failures, checks, reject_registration, free_calls;
static void check(int condition, const char *what, const char *detail) {
  checks++;
  if (!condition) { failures++; (void)printf("FAIL: %s %s\n", what, detail); }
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
    for (size_t i = 0; i < 4U; i++) { copy_text(entry->text[i], opers[slots[i]]); }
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
/* Replay arrays contain fixed arguments followed by four numbers per boundary. */
static size_t constellation_nargs;
static int32_t constellation_reference(const double *args, double *out, int epoch) {
  const size_t fixed = epoch != 0 ? 3U : 2U;
  const size_t count = (constellation_nargs - fixed) / 4U;
  rm_sky_constellation_boundary boundaries[256];
  if (count > 256U) { return -1; }
  for (size_t i = 0; i < count; i++) {
    const double *r = args + fixed + i * 4U;
    const uint32_t label = (uint32_t)r[3];
    boundaries[i].ra_low = r[0]; boundaries[i].ra_high = r[1]; boundaries[i].dec_low = r[2];
    boundaries[i].abbreviation[0] = (uint8_t)(label >> 16);
    boundaries[i].abbreviation[1] = (uint8_t)((label >> 8) & 255U);
    boundaries[i].abbreviation[2] = (uint8_t)(label & 255U);
  }
  rm_sky_constellation value = {0};
  const int32_t code = epoch != 0 ? rm_sky_constellation_at(args[0], args[1], args[2], boundaries, count, &value, NULL) :
                                  rm_sky_constellation_at_b1875(args[0], args[1], boundaries, count, &value, NULL);
  out[0] = value.has_match;
  out[1] = (double)((uint32_t)value.abbreviation[0] * 65536U + (uint32_t)value.abbreviation[1] * 256U + value.abbreviation[2]);
  return code;
}
static XLOPER12 *constellation_invoke(FARPROC entry, const double *args, int epoch) {
  XLOPER12 cells[1024] = {0};
  const size_t fixed = epoch != 0 ? 3U : 2U;
  const size_t count = constellation_nargs - fixed;
  if (count > 1024U) { return NULL; }
  for (size_t i = 0; i < count; i++) { cells[i].xltype = xltypeNum; cells[i].val.num = args[fixed + i]; }
  XLOPER12 matrix = {0};
  matrix.xltype = count == 0U ? xltypeNil : xltypeMulti;
  matrix.val.array.lparray = cells;
  matrix.val.array.rows = (int32_t)(count / 4U);
  matrix.val.array.columns = 4;
  XLOPER12 *(*udf2)(double, double, const XLOPER12 *) = NULL;
  XLOPER12 *(*udf3)(double, double, double, const XLOPER12 *) = NULL;
  memcpy((void *)&udf2, (const void *)&entry, sizeof udf2);
  memcpy((void *)&udf3, (const void *)&entry, sizeof udf3);
  return epoch != 0 ? udf3(args[0], args[1], args[2], &matrix) : udf2(args[0], args[1], &matrix);
}
#define HCALL_C2(c) constellation_reference(args, out, 0)
#define HCALL_C3(c) constellation_reference(args, out, 1)
#define HPROTO_C2 XLOPER12 *(*udf)(double, double, const XLOPER12 *)
#define HPROTO_C3 XLOPER12 *(*udf)(double, double, double, const XLOPER12 *)
#define HINVOKE_C2 constellation_invoke(entry, args, 0)
#define HINVOKE_C3 constellation_invoke(entry, args, 1)
#define HCOUNT_rm_sky_constellation 2U
#define HOUT_rm_sky_constellation(v) (void)(v)
#define HCALL_S1(c) rm_sky_##c(args[0], &value, NULL)
#define HCALL_S2(c) rm_sky_##c(args[0], args[1], &value, NULL)
#define HCALL_S4(c) rm_sky_##c(args[0], args[1], args[2], args[3], &value, NULL)
#define HCALL_S5(c) rm_sky_##c(args[0], args[1], args[2], args[3], args[4], &value, NULL)
#define HCALL_S6(c) rm_sky_##c(args[0], args[1], args[2], args[3], args[4], args[5], &value, NULL)
#define HCALL_A7(c) rm_sky_##c(args[0], (int32_t)args[1], args[2], args[3], args[4], args[5], args[6], &value, NULL)
#define HCALL_D6(c) rm_sky_##c((int32_t)args[0], (int32_t)args[1], (int32_t)args[2], args[3], args[4], args[5], &value, NULL)
#define HCALL_J3(c) rm_sky_##c((int32_t)args[0], (uint32_t)args[1], args[2], &value, NULL)
#define HCALL_I1(c) rm_sky_##c((int32_t)args[0], &value.month, &value.day, NULL)
#define HCALL_W1(c) rm_sky_##c(args[0], &value.umbra, &value.penumbra, NULL)
#define HCALL_I2(c) rm_sky_##c((int32_t)args[0], (uint32_t)args[1], &value, NULL)
#define HCALL_I3(c) rm_sky_##c((int32_t)args[0], (uint32_t)args[1], (uint32_t)args[2], &value, NULL)
#define HCALL_T5(c) rm_sky_##c(args[0], args[1], args[2], args[3], (int32_t)args[4], &value, NULL)
#define HCALL_S3(c) rm_sky_##c(args[0], args[1], args[2], &value, NULL)
#define HPROTO_S1 XLOPER12 *(*udf)(double)
#define HPROTO_S2 XLOPER12 *(*udf)(double, double)
#define HPROTO_S4 XLOPER12 *(*udf)(double, double, double, double)
#define HPROTO_S5 XLOPER12 *(*udf)(double, double, double, double, double)
#define HPROTO_S6 XLOPER12 *(*udf)(double, double, double, double, double, double)
#define HPROTO_D6 HPROTO_S6
#define HPROTO_J3 HPROTO_S3
#define HPROTO_I1 HPROTO_S1
#define HPROTO_W1 HPROTO_S1
#define HPROTO_I2 HPROTO_S2
#define HPROTO_I3 HPROTO_S3
#define HPROTO_A7 XLOPER12 *(*udf)(double, double, double, double, double, double, double)
#define HPROTO_T5 XLOPER12 *(*udf)(double, double, double, double, double)
#define HPROTO_S3 XLOPER12 *(*udf)(double, double, double)
#define HINVOKE_S1 udf(args[0])
#define HINVOKE_S2 udf(args[0], args[1])
#define HINVOKE_S4 udf(args[0], args[1], args[2], args[3])
#define HINVOKE_S5 udf(args[0], args[1], args[2], args[3], args[4])
#define HINVOKE_S6 udf(args[0], args[1], args[2], args[3], args[4], args[5])
#define HINVOKE_D6 HINVOKE_S6
#define HINVOKE_J3 HINVOKE_S3
#define HINVOKE_I1 HINVOKE_S1
#define HINVOKE_W1 HINVOKE_S1
#define HINVOKE_I2 HINVOKE_S2
#define HINVOKE_I3 HINVOKE_S3
#define HINVOKE_A7 udf(args[0], args[1], args[2], args[3], args[4], args[5], args[6])
#define HINVOKE_T5 udf(args[0], args[1], args[2], args[3], args[4])
#define HINVOKE_S3 udf(args[0], args[1], args[2])
#define HCOUNT_rm_sky_sun_times_values 21U
#define HCOUNT_double 1U
#define HCOUNT_uint32_t 1U
#define HCOUNT_xll_month_day 2U
#define HCOUNT_xll_shadow_radii 2U
#define HCOUNT_rm_sky_moon_apsis 3U
#define HCOUNT_rm_sky_moon_node 2U
#define HCOUNT_rm_sky_lunar_eclipse 5U
#define HCOUNT_rm_sky_solar_eclipse 3U
#define HCOUNT_rm_sky_apsis_event 2U
#define HCOUNT_rm_sky_equatorial 2U
#define HCOUNT_rm_sky_horizontal 2U
#define HCOUNT_rm_sky_nutation_values 2U
#define HCOUNT_rm_sky_ecliptic 2U
#define HCOUNT_rm_sky_galactic 2U
#define HCOUNT_rm_sky_hour_angle_declination 2U
#define HCOUNT_rm_sky_observer_position 2U
#define HCOUNT_rm_sky_calendar_date_values 3U
#define HCOUNT_rm_sky_moon_quarter 2U
#define HCOUNT_rm_sky_day_events 6U
#define HCOUNT_rm_sky_local_eclipse 16U
#define HCOUNT_rm_sky_sun_position_values 5U
#define HCOUNT_rm_sky_moon_position_values 7U
#define HCOUNT_rm_sky_moon_illumination_values 3U
#define HOUT_rm_sky_sun_times_values(v) out[0] = (v).sunrise; out[1] = (v).noon; out[2] = (v).sunset; out[3] = (v).civil_dawn; out[4] = (v).civil_dusk; out[5] = (v).nautical_dawn; out[6] = (v).nautical_dusk; out[7] = (v).astronomical_dawn; out[8] = (v).astronomical_dusk; out[9] = (double)(v).has_sunrise; out[10] = (double)(v).has_noon; out[11] = (double)(v).has_sunset; out[12] = (double)(v).has_civil_dawn; out[13] = (double)(v).has_civil_dusk; out[14] = (double)(v).has_nautical_dawn; out[15] = (double)(v).has_nautical_dusk; out[16] = (double)(v).has_astronomical_dawn; out[17] = (double)(v).has_astronomical_dusk; out[18] = (v).day_length; out[19] = (double)(v).kind; out[20] = (v).delta_t
#define HOUT_double(v) memcpy(out, &(v), sizeof(v))
#define HOUT_uint32_t(v) out[0] = (double)(v)
#define HOUT_xll_month_day(v) out[0] = (double)(v).month; out[1] = (double)(v).day
#define HOUT_xll_shadow_radii(v) out[0] = (v).umbra; out[1] = (v).penumbra
#define HOUT_rm_sky_moon_apsis(v) out[0] = (v).perigee; out[1] = (v).jd_tt; out[2] = (v).distance
#define HOUT_rm_sky_moon_node(v) out[0] = (v).ascending; out[1] = (v).jd_tt
#define HOUT_rm_sky_lunar_eclipse(v) out[0] = (v).kind; out[1] = (v).jd_tt; out[2] = (v).separation; \
  out[3] = (v).umbral_magnitude; out[4] = (v).penumbral_magnitude
#define HOUT_rm_sky_solar_eclipse(v) out[0] = (v).kind; out[1] = (v).jd_tt; out[2] = (v).axis_distance
#define HOUT_rm_sky_apsis_event(v) memcpy(out, &(v), sizeof(v))
#define HOUT_rm_sky_equatorial(v) memcpy(out, &(v), sizeof(v))
#define HOUT_rm_sky_horizontal(v) memcpy(out, &(v), sizeof(v))
#define HOUT_rm_sky_nutation_values(v) memcpy(out, &(v), sizeof(v))
#define HOUT_rm_sky_ecliptic(v) memcpy(out, &(v), sizeof(v))
#define HOUT_rm_sky_galactic(v) memcpy(out, &(v), sizeof(v))
#define HOUT_rm_sky_hour_angle_declination(v) memcpy(out, &(v), sizeof(v))
#define HOUT_rm_sky_observer_position(v) memcpy(out, &(v), sizeof(v))
#define HOUT_rm_sky_sun_position_values(v) memcpy(out, &(v), sizeof(v))
#define HOUT_rm_sky_moon_position_values(v) memcpy(out, &(v), sizeof(v))
#define HOUT_rm_sky_moon_illumination_values(v) memcpy(out, &(v), sizeof(v))
#define HOUT_rm_sky_calendar_date_values(v) out[0] = (v).year; out[1] = (v).month; out[2] = (v).day
#define HOUT_rm_sky_moon_quarter(v) out[0] = (v).quarter; out[1] = (v).jd_tt
#define HOUT_rm_sky_local_eclipse(v) out[0] = (v).has_eclipse; out[1] = (v).has_second_contact; \
  out[2] = (v).has_third_contact; out[3] = (v).kind; out[4] = (v).maximum_jd_tt; \
  out[5] = (v).maximum_sun_altitude; out[6] = (v).magnitude; out[7] = (v).moon_sun_ratio; \
  out[8] = (v).first_contact_jd_tt; out[9] = (v).first_contact_sun_altitude; \
  out[10] = (v).second_contact_jd_tt; out[11] = (v).second_contact_sun_altitude; \
  out[12] = (v).third_contact_jd_tt; out[13] = (v).third_contact_sun_altitude; \
  out[14] = (v).fourth_contact_jd_tt; out[15] = (v).fourth_contact_sun_altitude
#define HOUT_rm_sky_day_events(v) out[0] = (v).rise; out[1] = (v).transit; out[2] = (v).set; \
  out[3] = (v).has_rise; out[4] = (v).has_transit; out[5] = (v).has_set
#define X(c, id, shape, type, arg_names, help)                    \
  static int32_t reference_##c(const double *args, double *out) { \
    type value = {0};                                             \
    const int32_t code = HCALL_##shape(c);                        \
    HOUT_##type(value);                            \
    return code;                                                  \
  }                                                              \
  static XLOPER12 *invoke_##c(FARPROC entry, const double *args) {   \
    HPROTO_##shape; memcpy((void *)&udf, (const void *)&entry, sizeof udf); \
    return HINVOKE_##shape;                                       \
  }
#include "udf_list.h"
#undef X
static const Row rows[] = {
#define X(c, id, shape, type, arg_names, help) \
  {"xll_" #c, XLL_TYPES_##shape, "SKY." #id, HCOUNT_##type, reference_##c, invoke_##c},
#include "udf_list.h"
#undef X
};
#define ROW_COUNT (sizeof rows / sizeof rows[0])
typedef struct {
  const char *proc, *types, *name, *base;
  size_t nin, nout, count;
  XLOPER12 *(*invoke)(FARPROC entry, const double *args);
} URow;
#define XU(c, id, n, pre, nin, nout, types, argtext, help, names)                      \
  static XLOPER12 *invoke_u_##c(FARPROC entry, const double *args) {              \
    XLOPER12 *(*udf)(XLL_UTYPES_##n) = NULL;                                       \
    memcpy((void *)&udf, (const void *)&entry, sizeof udf);                        \
    return XLL_UCALLV_##n(udf, args);                                              \
  }
#include "udf_u_list.h"
#undef XU
static const URow u_rows[] = {
#define XU(c, id, n, pre, nin, nout, types, argtext, help, names) \
  {"xll_" #c "_u", types, "SKY." id, #c, nin, nout, n, invoke_u_##c},
#include "udf_u_list.h"
#undef XU
};
#define U_COUNT (sizeof u_rows / sizeof u_rows[0])
static int replay_hex(char *text, double *values, size_t *count) {
  *count = 0;
  if (strcmp(text, "-") == 0) { return 1; }
  char *context = NULL;
  for (const char *part = strtok_s(text, ",", &context); part != NULL; part = strtok_s(NULL, ",", &context)) {
    char *end = NULL;
    const uint64_t bits = strtoull(part, &end, 16);
    if (*count == 1030U || strlen(part) != 16U || end == NULL || *end != '\0') { return 0; }
    memcpy(&values[*count], &bits, sizeof bits);
    (*count)++;
  }
  return *count != 0U;
}
static int replay_equal(const XLOPER12 *result, int code, const double *want, size_t count) {
  if (result == NULL) { return 0; }
  if (code != 0) {
    const int kind = code & 255;
    return result->xltype == xltypeErr && result->val.err == ((kind == 1 || kind == 2) ? xlerrNum : xlerrValue);
  }
  const XLOPER12 *cells = result;
  if (count > 1U) {
    if (result->xltype != xltypeMulti || result->val.array.rows != 1 ||
        result->val.array.columns != (int32_t)count || result->val.array.lparray == NULL) { return 0; }
    cells = result->val.array.lparray;
  }
  if (count == 0U) { return 0; }
  for (size_t i = 0; i < count; i++) {
    uint64_t got_bits = 0;
    uint64_t want_bits = 0;
    memcpy(&got_bits, &cells[i].val.num, sizeof got_bits);
    memcpy(&want_bits, &want[i], sizeof want_bits);
    if (cells[i].xltype != xltypeNum || got_bits != want_bits) { return 0; }
  }
  return 1;
}
static const Row *replay_row(const char *name) {
  for (size_t i = 0; i < ROW_COUNT; i++) {
    if (strcmp(rows[i].proc + 4, name) == 0) { return &rows[i]; }
  }
  return NULL;
}
static int replay_line(HMODULE xll, char *line) {
  char *fields[7] = {NULL};
  char *context = NULL;
  size_t count = 0;
  for (char *part = strtok_s(line, "\t\r\n", &context); part != NULL && count < 7U;
       part = strtok_s(NULL, "\t\r\n", &context)) { fields[count++] = part; }
  if (count < 6U || strcmp(fields[0], "R") != 0) { return -1; }
  const Row *row = replay_row(fields[1]);
  if (row == NULL) { return 0; }
  double args[1030] = {0};
  double want[1030] = {0};
  size_t nargs = 0;
  size_t nout = 0;
  char *end = NULL;
  const long code = strtol(fields[4], &end, 10);
  FARPROC entry = GetProcAddress(xll, row->proc);
  if (entry == NULL || end == NULL || *end != '\0' || code < 0 || 
      !replay_hex(fields[3], args, &nargs) || !replay_hex(fields[5], want, &nout)) { return -1; }
  if (strncmp(fields[1], "constellation_at", 16U) == 0) {
    const size_t fixed = strcmp(fields[1], "constellation_at") == 0 ? 3U : 2U;
    if (nargs < fixed || (nargs - fixed) % 4U != 0U) { return -1; }
    constellation_nargs = nargs;
    double native[2] = {0};
    if (row->reference(args, native) != code) { return -1; }
  } else if (nargs != strlen(row->types) - 2U) { return -1; }
  return replay_equal(row->invoke(entry, args), (int)code, want, nout) ? 1 : -1;
}
static void check_coverage(void) {
  const char *const required[] = {
    "constellation_at", "constellation_at_b1875", "mean_obliquity", "nutation", "ecliptic_to_equatorial", "equatorial_to_ecliptic",
    "equatorial_to_horizontal", "horizontal_to_equatorial", "parallactic_angle",
    "greenwich_mean_sidereal_time", "greenwich_apparent_sidereal_time", "angular_separation",
    "precess_equatorial", "equatorial_to_galactic", "galactic_to_equatorial", "phase_angle",
    "illuminated_fraction", "bright_limb_angle", "geocentric_observer", "topocentric_equatorial",
    "refraction_from_apparent", "refraction_from_true", "julian_day", "calendar_date", "delta_t",
    "tt_from_ut1", "ut1_from_tt", "moon_position", "moon_rise_set", "sun_position",
    "moon_illumination", "next_moon_quarter", "sun_rise_set", "twilight"
  };
  for (size_t i = 0; i < sizeof required / sizeof required[0]; i++) {
    check(replay_row(required[i]) != NULL, "C export missing UDF row: rm_sky_", required[i]);
  }
}
static void replay(HMODULE xll, const char *path) {
  FILE *stream = path != NULL ? fopen(path, "r") : NULL;
  check(stream != NULL, "results file opens", path != NULL ? path : "(missing)");
  if (stream == NULL) { return; }
  char line[20000];
  char original[20000];
  unsigned total = 0;
  unsigned matched = 0;
  unsigned skipped = 0;
  unsigned differences = 0;
  unsigned declared = 0;
  unsigned constellation_rows = 0;
  int ended = 0;
  while (fgets(line, sizeof line, stream) != NULL) {
    if (strncmp(line, "END ", 4) == 0) {
      char *end = NULL;
      declared = (unsigned)strtoul(line + 4, &end, 10);
      ended = end != line + 4 && end != NULL && (*end == '\n' || *end == '\r');
      break;
    }
    total++;
    if (strncmp(line, "R\tconstellation_at", 18U) == 0) { constellation_rows++; }
    memcpy(original, line, strlen(line) + 1U);
    const int status = replay_line(xll, line);
    if (status > 0) { matched++; }
    else if (status == 0) { skipped++; }
    else {
      differences++;
      if (differences <= 10U) { (void)printf("replay difference at R line %u: %s\n", total, original); }
    }
  }
  check(ended && declared == total && total > 0U && ferror(stream) == 0 && fgetc(stream) == EOF,
        "R count matches END and stream ends", "");
  check(differences == 0U, "fixture replay bits and errors", "");
  check(constellation_rows == 67U, "all representable constellation fixtures replay", "");
  (void)fclose(stream);
  (void)printf("replay: %u lines, %u equal, %u unregistered, %u differences\n", total, matched, skipped, differences);
}
int docs_check(HMODULE xll, const char *const *ids, size_t id_count); /* docs.c, a separate translation unit */
/* Given the exported version, when called, then counted UTF-16 equals the C text. */
/* Parse one generated TSV row, rejecting partial numeric conversions. */
static int clock_row(char *line, char **name, double *args, char **expected, double *tolerance) {
  char *fields[10] = {NULL};
  char *context = NULL;
  size_t count = 0;
  for (char *part = strtok_s(line, "\t\r\n", &context); part != NULL;
       part = strtok_s(NULL, "\t\r\n", &context)) {
    if (count == 10U) { return 0; }
    fields[count++] = part;
  }
  if (count != 10U || strcmp(fields[0], "sun_times") != 0) { return 0; }
  for (size_t i = 0; i < 6U; i++) {
    char *end = NULL;
    args[i] = strtod(fields[i + 2U], &end);
    if (end == fields[i + 2U] || *end != '\0') { return 0; }
  }
  char *end = NULL;
  *tolerance = strtod(fields[9], &end);
  if (end == fields[9] || *end != '\0') { return 0; }
  *name = fields[1];
  *expected = fields[8];
  return 1;
}
/* Given oracle clock hours, when the worksheet export runs, then all fields replay. */
static void check_sun_times(HMODULE xll) {
  FARPROC entry = GetProcAddress(xll, "xll_sun_times");
  HPROTO_S6 = NULL;
  check(entry != NULL, "sun times export", "");
  if (entry == NULL) { return; }
  memcpy((void *)&udf, (const void *)&entry, sizeof udf);
  FILE *file = fopen("tests/data/whole_task.tsv", "r");
  check(file != NULL, "sun times oracle opens", "");
  if (file == NULL) { return; }
  const char *const names[] = {"sunrise", "noon", "sunset", "civil_dawn", "civil_dusk",
    "nautical_dawn", "nautical_dusk", "astronomical_dawn", "astronomical_dusk"};
  char line[512];
  size_t count = 0;
  while (fgets(line, (int)sizeof line, file) != NULL) {
    char *name = NULL;
    char *expected = NULL;
    double args[6];
    double tolerance;
    if (!clock_row(line, &name, args, &expected, &tolerance)) { continue; }
    const XLOPER12 *result = udf(args[0], args[1], args[2], args[3], args[4], args[5]);
    const int shape = result->xltype == xltypeMulti && result->val.array.columns == 21 &&
      result->val.array.rows == 1 && result->val.array.lparray != NULL;
    check(shape, "sun times row shape", name);
    if (!shape) { continue; }
    for (size_t i = 0; i < 9U; i++) {
      if (strcmp(name, names[i]) != 0) { continue; }
      const int absent = strcmp(expected, "-") == 0;
      const XLOPER12 *cells = result->val.array.lparray;
      check(cells[i + 9U].val.num == (absent ? 0.0 : 1.0), "sun times presence", name);
      check(absent || fabs(cells[i].val.num - strtod(expected, NULL)) <= tolerance, "sun times hour", name);
      count++;
    }
  }
  check(ferror(file) == 0 && count == 45U, "all sun times oracle rows", "");
  (void)fclose(file);
  const XLOPER12 *bad = udf(2026.0, 2.0, 30.0, 0.0, 0.0, 0.0);
  check(bad->xltype == xltypeErr && bad->val.err == xlerrNum, "sun times invalid date", "");
}
static void check_version(HMODULE xll) {
  FARPROC entry = GetProcAddress(xll, "xll_version");
  XLOPER12 *(*udf)(void) = NULL;
  check(entry != NULL, "version export", "");
  if (entry == NULL) { return; }
  memcpy((void *)&udf, (const void *)&entry, sizeof udf);
  char text[TEXT_MAX];
  copy_text(text, udf());
  check(strcmp(text, rm_sky_version()) == 0, "version matches C", "");
  size_t seen = 0;
  for (size_t i = 0; i < registered_count; i++) {
    seen += strcmp(registered[i].text[0], "xll_version") == 0 &&
      strcmp(registered[i].text[1], "Q$") == 0 && strcmp(registered[i].text[2], "SKY.VERSION") == 0;
  }
  check(seen == 1U, "version registered once", "");
}
static void check_docs(HMODULE xll) {
  const char *ids[MAX_CALLS] = {NULL};
  for (size_t i = 0; i < registered_count; i++) { ids[i] = registered[i].text[2]; }
  const int failed = docs_check(xll, ids, registered_count);
  check(failed == 0, "documentation check failures:", failed == 0 ? "none" : "see lines above");
}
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
  for (size_t i = 0; i < U_COUNT; i++) {
    int seen = 0;
    for (size_t j = 0; j < registered_count; j++) {
      const Registration *entry = &registered[j];
      if (strcmp(entry->text[0], u_rows[i].proc) != 0) { continue; }
      seen++;
      check(strcmp(entry->text[1], u_rows[i].types) == 0 && strchr(entry->text[1], '$') != NULL, "type text", u_rows[i].proc);
      check(strcmp(entry->text[2], u_rows[i].name) == 0, "Excel name", u_rows[i].proc);
    }
    check(seen == 1, "registered once", u_rows[i].proc);
  }
  check(registered_count == ROW_COUNT + BATCH_TOTAL + U_COUNT + 1U, "no other registration", "");
}
static void good_arguments(const Row *row, double *good) {
  const double initial[7] = {0.4, 0.4, 0.4, 0.4, 0.4, 0.4, 0.0};
  memcpy(good, initial, sizeof initial);
  if (strstr(row->types, "QB$") != NULL) { good[0] = 2451545.0; }
  if (strcmp(row->proc, "xll_illuminated_fraction") == 0) { good[0] = 0.4; }
  if (strcmp(row->proc, "xll_delta_t") == 0) { good[0] = 2024.0; }
  if (strstr(row->proc, "sidereal_time") != NULL || strstr(row->proc, "_from_ut1") != NULL ||
      strstr(row->proc, "ut1_from_tt") != NULL || strstr(row->proc, "rise_set") != NULL ||
      strcmp(row->proc, "xll_twilight") == 0) { good[0] = 2451545.0; good[1] = 64.0; }
  if (strcmp(row->proc, "xll_greenwich_apparent_sidereal_time") == 0) { good[1] = 2451545.0; }
  if (strcmp(row->proc, "xll_precess_equatorial") == 0) { good[2] = 2451545.0; good[3] = 2452000.0; }
  if (strcmp(row->proc, "xll_phase_angle") == 0) { good[1] = 149597870.7; good[2] = 384400.0; }
  if (strcmp(row->proc, "xll_topocentric_equatorial") == 0) { good[2] = 384400.0; }
  if (strcmp(row->proc, "xll_julian_day") == 0) { good[0] = 2024.0; good[1] = 6.0; good[2] = 21.0; }
  if (strcmp(row->proc, "xll_twilight") == 0) { good[4] = 0.0; }
  if (strstr(row->proc, "sun_h") != NULL || strstr(row->proc, "moon_h") != NULL ||
      strstr(row->proc, "moon_topo") != NULL || strcmp(row->proc, "xll_sun_hour_angle") == 0) { good[0] = 2451545.0; good[1] = 64.0; }
  if (strcmp(row->proc, "xll_day_of_year") == 0) { good[0] = 2024.0; good[1] = 6.0; good[2] = 21.0; }
  if (strcmp(row->proc, "xll_gregorian_easter") == 0) { good[0] = 2024.0; }
  if (strcmp(row->proc, "xll_equinox_solstice") == 0) { good[0] = 2024.0; good[1] = 1.0; }
  if (strcmp(row->proc, "xll_next_solar_longitude") == 0) { good[0] = 2451545.0; }
  if (strcmp(row->proc, "xll_jd_from_unix") == 0) { good[0] = 1700000000.0; }
  if (strcmp(row->proc, "xll_local_solar_eclipse") == 0) { good[0] = 2460409.26; good[1] = 69.0; good[2] = 0.57; good[3] = -1.69; good[4] = 150.0; }
  if (strcmp(row->proc, "xll_next_apsis_kepler") == 0) {
    const double orbit[7] = {2460000.0, 0.0, 2451545.0, 0.5, 0.07, 0.387, 0.2};
    memcpy(good, orbit, sizeof orbit);
  }
}
static void check_row(const Row *row, FARPROC entry) {
  if (strcmp(row->proc, "xll_sun_times") == 0) { return; } // Covered by generated clock-hour replay.
  if (strstr(row->proc, "constellation_at") != NULL) { return; } // Covered by oracle matrix replay.
  double good[7];
  good_arguments(row, good);
  double bad[7]; memcpy(bad, good, sizeof bad);
  bad[0] = (strcmp(row->proc, "xll_julian_day") == 0 || strcmp(row->proc, "xll_day_of_year") == 0 ||
            strcmp(row->proc, "xll_gregorian_easter") == 0 || strcmp(row->proc, "xll_equinox_solstice") == 0) ? 10000.0 : (double)NAN;
  double reference[21] = {0};
  const XLOPER12 *result = row->invoke(entry, good);
  check(row->reference(good, reference) == 0, "C function code 0", row->proc);
  check(result->xltype == ((row->nout == 1U) ? xltypeNum : xltypeMulti), "result shape", row->proc);
  const int scalar = row->nout == 1U && result->xltype == xltypeNum;
  const int multi = row->nout > 1U && result->xltype == xltypeMulti && result->val.array.rows == 1 &&
                    result->val.array.columns == (int32_t)row->nout && result->val.array.lparray != NULL;
  check(scalar || multi, "one scalar or one row of numeric cells", row->proc);
  for (size_t i = 0; i < row->nout && i < 21U && (scalar || multi); i++) {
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
static void check_integer_inputs(HMODULE xll) {
  const char *const names[] = {"julian_day", "twilight"};
  const double invalid[] = {1.5, (double)NAN, (double)INFINITY, 4294967296.0};
  for (size_t i = 0; i < 2U; i++) {
    const Row *row = replay_row(names[i]);
    FARPROC entry = row != NULL ? GetProcAddress(xll, row->proc) : NULL;
    if (entry == NULL) { continue; }
    double args[7]; good_arguments(row, args);
    for (size_t j = 0; j < sizeof invalid / sizeof invalid[0]; j++) {
      args[i == 0U ? 0 : 4] = invalid[j];
      const XLOPER12 *result = row->invoke(entry, args);
      check(result->xltype == xltypeErr && result->val.err == xlerrNum, "integer input rejected", names[i]);
    }
  }
}

static const URow *u_row(const char *base) {
  for (size_t i = 0; i < U_COUNT; i++) {
    if (strcmp(u_rows[i].base, base) == 0) { return &u_rows[i]; }
  }
  return NULL;
}
static int cell_bits_equal(double a, double b) {
  uint64_t x = 0;
  uint64_t y = 0;
  _Static_assert(sizeof x == sizeof a, "double is 64 bits");
  (void)memcpy(&x, &a, sizeof x);
  (void)memcpy(&y, &b, sizeof y);
  return x == y;
}
static int note_is(const XLOPER12 *cell, const char *prefix) {
  const size_t length = strlen(prefix);
  if (cell->xltype != xltypeStr || cell->val.str == NULL || cell->val.str[0] < length) { return 0; }
  for (size_t i = 0; i < length; i++) {
    if (cell->val.str[i + 1U] != (XCHAR)(unsigned char)prefix[i]) { return 0; }
  }
  return 1;
}
/* One reference row: the tab separated fields function, output, x0..x3, g0..g3 (some empty). */
static void check_reference_row(HMODULE xll, char *line) {
  char *fields[10] = {NULL};
  size_t count = 0;
  for (char *at = line; count < 10U; ) {
    fields[count++] = at;
    char *tab = strchr(at, '\t');
    if (tab == NULL) { break; }
    *tab = '\0';
    at = tab + 1;
  }
  const URow *row = count == 10U ? u_row(fields[0]) : NULL;
  const Row *plain = count == 10U ? replay_row(fields[0]) : NULL;
  check(row != NULL && plain != NULL, "reference function has a _U row", fields[0]);
  if (row == NULL || plain == NULL) { return; }
  const size_t output = (size_t)strtoul(fields[1], NULL, 10);
  double args[12] = {0};
  double gradient[4] = {0};
  for (size_t i = 0; i < row->nin; i++) {
    args[row->count - 2U * row->nin + i] = strtod(fields[2U + i], NULL);
    gradient[i] = strtod(fields[6U + i], NULL);
  }
  const size_t first = row->count - 2U * row->nin;
  double plain_args[7] = {0};
  memcpy(plain_args, args + 0, (first + row->nin) * sizeof(double));
  double variance = 0.0;
  for (size_t i = 0; i < row->nin; i++) {
    args[first + row->nin + i] = 0.001 * (double)(i + 1U);
    variance += (gradient[i] * args[first + row->nin + i]) * (gradient[i] * args[first + row->nin + i]);
  }
  FARPROC entry = GetProcAddress(xll, row->proc);
  check(entry != NULL, "UDF exported", row->proc);
  if (entry == NULL) { return; }
  const XLOPER12 *result = row->invoke(entry, args);
  check(result->xltype == xltypeMulti && result->val.array.rows == (int32_t)row->nout &&
        result->val.array.columns == 3 && result->val.array.lparray != NULL, "U result is nout rows of 3 cells", row->proc);
  if (!(result->xltype == xltypeMulti && result->val.array.lparray != NULL && output < row->nout)) { return; }
  const XLOPER12 *cells = result->val.array.lparray + output * 3U;
  double want[16] = {0};
  check(plain->reference(plain_args, want) == 0, "plain C function code 0", row->proc);
  check(cells[0].xltype == xltypeNum && cell_bits_equal(cells[0].val.num, want[output]), "value has the bits of the plain result", row->proc);
  const double expect = sqrt(variance);
  check(cells[1].xltype == xltypeNum && fabs(cells[1].val.num - expect) <= 1e-9 * (expect > 1.0 ? expect : 1.0), "std_dev agrees with the reference gradient", row->proc);
  check(note_is(&cells[2], "") && cells[2].val.str[0] == 0, "note is empty", row->proc);
}
static void replay_reference_table(HMODULE xll) {
  FILE *stream = fopen("tests/data/uncertain_reference.tsv", "r");
  check(stream != NULL, "reference table opens", "tests/data/uncertain_reference.tsv");
  if (stream != NULL) {
    char line[2000];
    unsigned rows_read = 0;
    int header = 1;
    while (fgets(line, sizeof line, stream) != NULL) {
      const size_t eol = strcspn(line, "\r\n");
      if (eol < sizeof line) { line[eol] = '\0'; }
      if (line[0] == '#' || line[0] == '\0') { continue; }
      if (header) { header = 0; continue; }
      check_reference_row(xll, line);
      rows_read++;
    }
    (void)fclose(stream);
    check(rows_read >= 20U, "reference rows replayed", "");
  }
}
static void check_uncertain(HMODULE xll) {
  replay_reference_table(xll);
  const URow *delta = u_row("delta_t");
  FARPROC entry = delta != NULL ? GetProcAddress(xll, delta->proc) : NULL;
  if (entry == NULL) { check(0, "delta_t_u export", ""); return; }
  double args[2] = {2024.5, 0.0};
  const XLOPER12 *result = delta->invoke(entry, args);
  check(result->xltype == xltypeMulti && result->val.array.lparray[1].val.num == 0.0, "exact input: std_dev 0", "");
  args[1] = -1.0;
  result = delta->invoke(entry, args);
  check(result->xltype == xltypeErr && result->val.err == xlerrNum, "negative std_dev gives #NUM!", "");
  args[1] = (double)NAN;
  result = delta->invoke(entry, args);
  check(result->xltype == xltypeErr && result->val.err == xlerrNum, "NaN std_dev gives #NUM!", "");
  args[0] = (double)NAN; args[1] = 0.0;
  result = delta->invoke(entry, args);
  check(result->xltype == xltypeErr && result->val.err == xlerrNum, "invalid value gives #NUM!", "");
  const URow *observer = u_row("geocentric_observer");
  FARPROC observer_entry = observer != NULL ? GetProcAddress(xll, observer->proc) : NULL;
  if (observer_entry == NULL) { check(0, "geocentric_observer_u export", ""); return; }
  const double near_pole[4] = {1.5705963267948966, 0.0, 0.001, 0.0};
  result = observer->invoke(observer_entry, near_pole);
  check(result->xltype == xltypeMulti && result->val.array.rows == 2 && note_is(&result->val.array.lparray[2], "near_limit: latitude"), "near_limit note names the input", "");
}
static void check_constellation_matrices(HMODULE xll) {
  FARPROC entry = GetProcAddress(xll, "xll_constellation_at_b1875");
  XLOPER12 *(*udf)(double, double, const XLOPER12 *) = NULL;
  if (entry == NULL) { check(0, "constellation export", ""); return; }
  memcpy((void *)&udf, (const void *)&entry, sizeof udf);
  XLOPER12 matrix = {0};
  matrix.xltype = xltypeMulti;
  matrix.val.array.rows = 1; matrix.val.array.columns = 3;
  const XLOPER12 *result = udf(1.0, 0.0, &matrix);
  check(result->xltype == xltypeErr && result->val.err == xlerrNum, "ragged boundary matrix rejected", "");
  matrix.val.array.columns = 4;
  result = udf(1.0, 0.0, &matrix);
  check(result->xltype == xltypeErr && result->val.err == xlerrNum, "null matrix cells rejected", "");
  XLOPER12 cells[4] = {0};
  matrix.val.array.lparray = cells;
  result = udf(1.0, 0.0, &matrix);
  check(result->xltype == xltypeErr && result->val.err == xlerrNum, "nonnumeric boundary cells rejected", "");
  for (size_t i = 0; i < 4U; i++) { cells[i].xltype = xltypeNum; }
  cells[3].val.num = 16777216.0;
  result = udf(1.0, 0.0, &matrix);
  check(result->xltype == xltypeErr && result->val.err == xlerrNum, "packed label overflow rejected", "");
}
/* Table calls: each row has the bits of the scalar call; a bad row is NaN with its index and code. */
typedef struct {
  const char *proc;
  int inputs;
  int32_t (*scalar)(double, double, double *);
} BatchRow;
#define HB_1(s) rm_sky_##s(a, v, NULL)
#define HB_2(s) rm_sky_##s(a, b, v, NULL)
#define XB(c, id, k, scalar, args, help) \
  static int32_t batch_ref_##c(double a, double b, double *v) { (void)b; return HB_##k(scalar); }
#include "udf_batch_list.h"
#undef XB
static const BatchRow batch_rows[] = {
#define XB(c, id, k, scalar, args, help) {"xll_" #c, k, batch_ref_##c},
#include "udf_batch_list.h"
#undef XB
};
#define BATCH_COUNT (sizeof batch_rows / sizeof batch_rows[0])
#define BATCH_MAX 65U
static void batch_matrix(XLOPER12 *matrix, XLOPER12 *cells, const double *values, size_t n) {
  for (size_t i = 0; i < n; i++) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
  matrix->xltype = xltypeMulti;
  matrix->val.array.lparray = cells;
  matrix->val.array.rows = (int32_t)n;
  matrix->val.array.columns = 1;
}
static XLOPER12 *batch_invoke(FARPROC entry, int inputs, const XLOPER12 *first, const XLOPER12 *second) {
  XLOPER12 *(*udf1)(const XLOPER12 *) = NULL;
  XLOPER12 *(*udf2)(const XLOPER12 *, const XLOPER12 *) = NULL;
  memcpy((void *)&udf1, (const void *)&entry, sizeof udf1);
  memcpy((void *)&udf2, (const void *)&entry, sizeof udf2);
  return inputs == 1 ? udf1(first) : udf2(first, second);
}
static void batch_inputs(const BatchRow *row, size_t n, double *first, double *second) {
  for (size_t i = 0; i < n; i++) {
    first[i] = strstr(row->proc, "illuminated") != NULL ? 0.01 * (double)i : 2451545.0 + 10.0 * (double)i;
    second[i] = 64.0 + (double)i;
  }
}
static int same_bits(double a, double b) {
  uint64_t ua = 0;
  uint64_t ub = 0;
  memcpy(&ua, &a, sizeof ua);
  memcpy(&ub, &b, sizeof ub);
  return ua == ub;
}
static void check_batch_size(const BatchRow *row, FARPROC entry, size_t n) {
  double first[BATCH_MAX];
  double second[BATCH_MAX];
  XLOPER12 cells_a[BATCH_MAX] = {0};
  XLOPER12 cells_b[BATCH_MAX] = {0};
  XLOPER12 a = {0};
  XLOPER12 b = {0};
  batch_inputs(row, n, first, second);
  batch_matrix(&a, cells_a, first, n);
  batch_matrix(&b, cells_b, second, n);
  const XLOPER12 *result = batch_invoke(entry, row->inputs, &a, &b);
  int same = result->xltype == xltypeMulti && result->val.array.rows == (int32_t)n && result->val.array.columns == 3;
  for (size_t i = 0; same && i < n; i++) {
    double expected = 0.0;
    const XLOPER12 *cells = &result->val.array.lparray[i * 3U];
    same = row->scalar(first[i], second[i], &expected) == RM_SKY_OK && cells[0].xltype == xltypeNum &&
           same_bits(cells[0].val.num, expected) && cells[1].val.num == -1.0 && cells[2].val.num == 0.0;
  }
  check(same, "table rows have the bits of the scalar call", row->proc);
}
static void check_batch_invalid(const BatchRow *row, FARPROC entry) {
  double first[3];
  double second[3];
  XLOPER12 cells_a[3] = {0};
  XLOPER12 cells_b[3] = {0};
  XLOPER12 a = {0};
  XLOPER12 b = {0};
  batch_inputs(row, 3U, first, second);
  first[1] = (double)NAN;
  batch_matrix(&a, cells_a, first, 3U);
  batch_matrix(&b, cells_b, second, 3U);
  const XLOPER12 *result = batch_invoke(entry, row->inputs, &a, &b);
  int same = result->xltype == xltypeMulti && result->val.array.rows == 3;
  if (same) {
    const XLOPER12 *cells = result->val.array.lparray;
    double expected = 0.0;
    same = isnan(cells[3].val.num) && cells[1].val.num == 1.0 && cells[2].val.num != 0.0 &&
           cells[4].val.num == 1.0 && row->scalar(first[2], second[2], &expected) == RM_SKY_OK &&
           same_bits(cells[6].val.num, expected);
  }
  check(same, "an invalid row is NaN with its index and code", row->proc);
}
static void check_batch_errors(const BatchRow *row, FARPROC entry) {
  const double first[2] = {2451545.0, 2451546.0};
  const double second[2] = {64.0, 65.0};
  XLOPER12 cells_a[2] = {0};
  XLOPER12 cells_b[2] = {0};
  XLOPER12 a = {0};
  XLOPER12 b = {0};
  batch_matrix(&a, cells_a, first, 2U);
  batch_matrix(&b, cells_b, second, 1U);
  const XLOPER12 *result = batch_invoke(entry, row->inputs, &a, &b);
  int bad = row->inputs == 2 ? result->xltype == xltypeErr && result->val.err == xlerrValue : 1;
  batch_matrix(&a, cells_a, first, 0U);
  result = batch_invoke(entry, row->inputs, &a, &b);
  bad = bad && result->xltype == xltypeErr && result->val.err == xlerrValue;
  check(bad, "unequal or empty ranges give #VALUE!", row->proc);
}
static void check_batch(HMODULE xll) {
  for (size_t i = 0; i < BATCH_COUNT; i++) {
    FARPROC entry = GetProcAddress(xll, batch_rows[i].proc);
    check(entry != NULL, "UDF exported", batch_rows[i].proc);
    if (entry == NULL) { continue; }
    for (size_t n = 1; n <= BATCH_MAX; n += (n == 1U ? 63U : 1U)) { check_batch_size(&batch_rows[i], entry, n); }
    check_batch_invalid(&batch_rows[i], entry);
    check_batch_errors(&batch_rows[i], entry);
  }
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
    check_version(xll);
    check_sun_times(xll);
    check_docs(xll);
    check_coverage();
    check_constellation_matrices(xll);
    check_batch(xll);
    check_integer_inputs(xll);
    check_uncertain(xll);
    replay(xll, argc > 2 ? argv[2] : NULL);
    check(free_calls == 1, "host module name freed", "");
    for (reject_registration = 1; reject_registration <= 2; reject_registration++) {
      check(open_function() == 0, "failed registration rejects open", "");
    }
    check(free_calls == 3, "failed open frees host module name", "");
    for (size_t i = 0; i < ROW_COUNT; i++) {
      FARPROC entry = GetProcAddress(xll, rows[i].proc);
      check(entry != NULL, "UDF exported", rows[i].proc);
      if (entry != NULL) { check_row(&rows[i], entry); }
    }
  }
  (void)printf("harness: %d checks, %d failures, %u rows\n", checks, failures, (unsigned)ROW_COUNT);
  return failures == 0 ? 0 : 1;
}
