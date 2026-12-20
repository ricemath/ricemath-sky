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
#define HCALL_J3(c) rm_sky_##c((int32_t)args[0], (uint32_t)args[1], args[2], &value, NULL)
#define HCALL_T5(c) rm_sky_##c(args[0], args[1], args[2], args[3], (int32_t)args[4], &value, NULL)
#define HCALL_S3(c) rm_sky_##c(args[0], args[1], args[2], &value, NULL)
#define HPROTO_S1 XLOPER12 *(*udf)(double)
#define HPROTO_S2 XLOPER12 *(*udf)(double, double)
#define HPROTO_S4 XLOPER12 *(*udf)(double, double, double, double)
#define HPROTO_S5 XLOPER12 *(*udf)(double, double, double, double, double)
#define HPROTO_S6 XLOPER12 *(*udf)(double, double, double, double, double, double)
#define HPROTO_J3 HPROTO_S3
#define HPROTO_A7 XLOPER12 *(*udf)(double, double, double, double, double, double, double)
#define HPROTO_T5 XLOPER12 *(*udf)(double, double, double, double, double)
#define HPROTO_S3 XLOPER12 *(*udf)(double, double, double)
#define HINVOKE_S1 udf(args[0])
#define HINVOKE_S2 udf(args[0], args[1])
#define HINVOKE_S4 udf(args[0], args[1], args[2], args[3])
#define HINVOKE_S5 udf(args[0], args[1], args[2], args[3], args[4])
#define HINVOKE_S6 udf(args[0], args[1], args[2], args[3], args[4], args[5])
#define HINVOKE_J3 HINVOKE_S3
#define HINVOKE_A7 udf(args[0], args[1], args[2], args[3], args[4], args[5], args[6])
#define HINVOKE_T5 udf(args[0], args[1], args[2], args[3], args[4])
#define HINVOKE_S3 udf(args[0], args[1], args[2])
#define HCOUNT_double 1U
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
#define HOUT_double(v) memcpy(out, &(v), sizeof(v))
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
  check(registered_count == ROW_COUNT, "no other registration", "");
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
  if (strcmp(row->proc, "xll_local_solar_eclipse") == 0) { good[0] = 2460409.26; good[1] = 69.0; good[2] = 0.57; good[3] = -1.69; good[4] = 150.0; }
  if (strcmp(row->proc, "xll_next_apsis_kepler") == 0) {
    const double orbit[7] = {2460000.0, 0.0, 2451545.0, 0.5, 0.07, 0.387, 0.2};
    memcpy(good, orbit, sizeof orbit);
  }
}
static void check_row(const Row *row, FARPROC entry) {
  if (strstr(row->proc, "constellation_at") != NULL) { return; } // Covered by oracle matrix replay.
  double good[7];
  good_arguments(row, good);
  double bad[7]; memcpy(bad, good, sizeof bad);
  bad[0] = strcmp(row->proc, "xll_julian_day") == 0 ? 10000.0 : (double)NAN;
  double reference[16] = {0};
  const XLOPER12 *result = row->invoke(entry, good);
  check(row->reference(good, reference) == 0, "C function code 0", row->proc);
  check(result->xltype == ((row->nout == 1U) ? xltypeNum : xltypeMulti), "result shape", row->proc);
  const int scalar = row->nout == 1U && result->xltype == xltypeNum;
  const int multi = row->nout > 1U && result->xltype == xltypeMulti && result->val.array.rows == 1 &&
                    result->val.array.columns == (int32_t)row->nout && result->val.array.lparray != NULL;
  check(scalar || multi, "one scalar or one row of numeric cells", row->proc);
  for (size_t i = 0; i < row->nout && i < 16U && (scalar || multi); i++) {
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
    check_docs(xll);
    check_coverage();
    check_constellation_matrices(xll);
    check_integer_inputs(xll);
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
