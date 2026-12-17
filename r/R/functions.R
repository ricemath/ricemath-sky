# Each line: function name | argument names | result field names (empty: one number).
# Angles are radians, times are Julian days, delta T is in seconds.
.rm_table <- "
calendar_date|jd|year month day
delta_t|year|
tt_from_ut1|jd_ut1 delta_t|
ut1_from_tt|jd_tt delta_t|
mean_obliquity|jd_tt|
nutation|jd_tt|longitude obliquity
ecliptic_to_equatorial|longitude latitude obliquity|right_ascension declination
equatorial_to_horizontal|hour_angle declination latitude|azimuth altitude
greenwich_mean_sidereal_time|jd_ut1|
greenwich_apparent_sidereal_time|jd_ut1 jd_tt|
angular_separation|ra1 dec1 ra2 dec2|
sun_position|jd_tt|true_longitude apparent_longitude distance right_ascension declination
moon_position|jd_tt|longitude latitude distance parallax apparent_longitude right_ascension declination
geocentric_observer|latitude height_m|rho_sin rho_cos
topocentric_equatorial|right_ascension declination distance_km latitude height_m local_sidereal_time|right_ascension declination
refraction_from_apparent|altitude pressure_hpa temperature_c|
refraction_from_true|altitude pressure_hpa temperature_c|
phase_angle|elongation sun_distance_km moon_distance_km|
illuminated_fraction|phase_angle|
bright_limb_angle|sun_right_ascension sun_declination moon_right_ascension moon_declination|
moon_illumination|jd_tt|elongation phase_angle illuminated_fraction
next_moon_quarter|jd_tt|quarter jd_tt
sun_rise_set|jd_ut1_start delta_t latitude longitude|rise transit set has_rise has_transit has_set
moon_rise_set|jd_ut1_start delta_t latitude longitude|rise transit set has_rise has_transit has_set
twilight|jd_ut1_start delta_t latitude longitude kind|rise transit set has_rise has_transit has_set
julian_day|year month day|
day_of_year|year month day|
gregorian_easter|year|month day
day_of_week|jd|
jd_from_unix|seconds|
unix_from_jd|jd|
moon_topocentric|jd_ut1 delta_t latitude longitude height_m|right_ascension declination
moon_horizontal|jd_ut1 delta_t latitude longitude height_m|azimuth altitude
equation_of_time|jd_tt|
sun_hour_angle|jd_ut1 delta_t longitude|
sun_horizontal|jd_ut1 delta_t latitude longitude|azimuth altitude
next_moon_apsis|jd_tt|perigee jd_tt distance
next_moon_node|jd_tt|ascending jd_tt
next_lunar_eclipse|jd_tt|kind jd_tt separation umbral_magnitude penumbral_magnitude
next_solar_eclipse|jd_tt|kind jd_tt axis_distance
next_solar_longitude|jd_tt longitude|
equinox_solstice|year k|
lunar_shadow_radii|jd_tt|umbra penumbra
parallactic_angle|hour_angle declination latitude|
equatorial_to_ecliptic|right_ascension declination obliquity|longitude latitude
horizontal_to_equatorial|azimuth altitude latitude|hour_angle declination
precess_equatorial|right_ascension declination jd_tt_from jd_tt_to|right_ascension declination
equatorial_to_galactic|right_ascension declination|longitude latitude
galactic_to_equatorial|longitude latitude|right_ascension declination
"

# Raise an error of class ricemath_sky_error that carries the status, kind, field and reason.
.rm_stop <- function(fname, res) {
  kind <- .Call(C_rm_kind_name, res$status)
  msg <- sprintf("%s: %s (status %d)%s%s", fname, kind, res$status,
                 if (nzchar(res$field)) paste0(", argument ", res$field) else "",
                 if (nzchar(res$reason)) paste0(": ", res$reason) else "")
  stop(structure(class = c("ricemath_sky_error", "error", "condition"),
                 list(message = msg, call = NULL, status = res$status, kind = kind,
                      field = res$field, reason = res$reason)))
}

# Call the C function by name with numbers; return the numbers or raise the error.
.rm_run <- function(fname, args, fields) {
  res <- .Call(C_rm_call, fname, as.double(args))
  if (res$status != 0L) .rm_stop(fname, res)
  if (length(fields) == 0L) return(res$values)
  stats::setNames(as.list(res$values), fields)
}

# Same call, but return the status and the details instead of an error.
.rm_try <- function(fname, args) {
  res <- .Call(C_rm_call, fname, as.double(args))
  list(status = res$status, values = res$values, field = res$field, reason = res$reason)
}

.rm_make <- function(line) {
  p <- strsplit(line, "|", fixed = TRUE)[[1]]
  fname <- p[1]
  argn <- strsplit(p[2], " ", fixed = TRUE)[[1]]
  fields <- if (length(p) >= 3L) strsplit(p[3], " ", fixed = TRUE)[[1]] else character(0)
  f <- function() NULL
  formals(f) <- stats::setNames(rep(list(quote(expr = )), length(argn)), argn)
  body(f) <- bquote(.rm_run(.(fname), c(..(lapply(argn, as.name))), .(fields)),
                    splice = TRUE)
  environment(f) <- asNamespace("ricemathsky")
  f
}

for (.line in Filter(nzchar, strsplit(.rm_table, "\n", fixed = TRUE)[[1]])) {
  assign(strsplit(.line, "|", fixed = TRUE)[[1]][1], .rm_make(.line))
}
rm(.line)

#' The version of the C library.
sky_version <- function() .Call(C_rm_version)

#' Call a function and return a list with status, values, field and reason; it never raises.
sky_try <- function(name, ...) .rm_try(name, c(...))
