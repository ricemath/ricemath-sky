/* Included by harness.c so the existing gate compiles and checks the replay. */
#include <stdlib.h>
static int replay_hex(char *text, double *values, size_t *count) {
  *count = 0;
  if (strcmp(text, "-") == 0) { return 1; }
  char *context = NULL;
  for (const char *part = strtok_s(text, ",", &context); part != NULL; part = strtok_s(NULL, ",", &context)) {
    char *end = NULL;
    const uint64_t bits = strtoull(part, &end, 16);
    if (*count == 7U || strlen(part) != 16U || end == NULL || *end != '\0') { return 0; }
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
  double args[7] = {0};
  double want[7] = {0};
  size_t nargs = 0;
  size_t nout = 0;
  char *end = NULL;
  const long code = strtol(fields[4], &end, 10);
  FARPROC entry = GetProcAddress(xll, row->proc);
  if (entry == NULL || end == NULL || *end != '\0' || code < 0 || 
      !replay_hex(fields[3], args, &nargs) || !replay_hex(fields[5], want, &nout)) { return -1; }
  if (nargs != strlen(row->types) - 2U) { return -1; }
  return replay_equal(row->invoke(entry, args), (int)code, want, nout) ? 1 : -1;
}
static void check_coverage(void) {
  const char *const required[] = {
    "mean_obliquity", "nutation", "ecliptic_to_equatorial", "equatorial_to_ecliptic",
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
  char line[2048];
  char original[2048];
  unsigned total = 0;
  unsigned matched = 0;
  unsigned skipped = 0;
  unsigned differences = 0;
  unsigned declared = 0;
  int ended = 0;
  while (fgets(line, sizeof line, stream) != NULL) {
    if (strncmp(line, "END ", 4) == 0) {
      char *end = NULL;
      declared = (unsigned)strtoul(line + 4, &end, 10);
      ended = end != line + 4 && end != NULL && (*end == '\n' || *end == '\r');
      break;
    }
    total++;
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
  (void)fclose(stream);
  (void)printf("replay: %u lines, %u equal, %u unregistered, %u differences\n", total, matched, skipped, differences);
}
