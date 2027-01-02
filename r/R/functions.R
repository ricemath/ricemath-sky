# Each line: function name | argument names | result field names (empty: one number).
# Angles are radians, times are Julian days, delta T is in seconds.
.rm_table <- "
sun_times|year month day utc_offset_hours latitude_deg longitude_deg|sunrise noon sunset civil_dawn civil_dusk nautical_dawn nautical_dusk astronomical_dawn astronomical_dusk has_sunrise has_noon has_sunset has_civil_dawn has_civil_dusk has_nautical_dawn has_nautical_dusk has_astronomical_dawn has_astronomical_dusk day_length kind delta_t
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
local_solar_eclipse|jd_tt delta_t latitude longitude height_m|has_eclipse has_second_contact has_third_contact kind maximum_jd_tt maximum_sun_altitude magnitude moon_sun_ratio first_contact_jd_tt first_contact_sun_altitude second_contact_jd_tt second_contact_sun_altitude third_contact_jd_tt third_contact_sun_altitude fourth_contact_jd_tt fourth_contact_sun_altitude
next_apsis_kepler|jd_tt apsis epoch_jd_tt mean_anomaly mean_motion semi_major_axis eccentricity|jd_tt distance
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
# Plain numbers take the first path. A value of S3 class "uncertain" takes the second path.
.rm_run <- function(fname, args, fields, env = parent.frame()) {
  if (any(vapply(args, inherits, NA, what = "uncertain"))) {
    return(.rm_run_uncertain(fname, args, fields, env))
  }
  res <- .Call(C_rm_call, fname, as.double(do.call(c, args)))
  if (res$status != 0L) .rm_stop(fname, res)
  if (length(fields) == 0L) return(res$values)
  stats::setNames(as.list(res$values), fields)
}

# Result fields that are whole numbers or flags: they are not uncertain and come from the plain call.
.rm_plain_only <- c(next_moon_quarter = "quarter", next_moon_apsis = "perigee",
                    next_moon_node = "ascending", next_lunar_eclipse = "kind",
                    next_solar_eclipse = "kind")

# Find an accessor function (nominal, std_dev or covariance) from the caller, then from the search path.
.rm_accessor <- function(name, env) get0(name, envir = env, mode = "function", inherits = TRUE)

# Correlation matrix (row-major, as a vector) from the covariance accessor; NULL if none exists.
.rm_correlation <- function(vals, sds, covariance) {
  n <- length(vals)
  if (is.null(covariance)) return(NULL)
  m <- diag(1, n)
  have <- FALSE
  for (i in seq_len(n)) for (j in seq_len(n)) {
    if (i < j && inherits(vals[[i]], "uncertain") && inherits(vals[[j]], "uncertain") &&
        sds[i] > 0 && sds[j] > 0) {
      v <- as.double(covariance(vals[[i]], vals[[j]]))
      if (length(v) == 1L && is.finite(v)) {
        m[i, j] <- m[j, i] <- v / (sds[i] * sds[j])
        have <- TRUE
      }
    }
  }
  if (!have) return(NULL)
  as.double(t(m))
}

.rm_near_limit <- function(fname, field, text, input) {
  msg <- sprintf("%s: %s: %s%s", fname, if (nzchar(field)) field else "value", text,
                 if (nzchar(input)) sprintf(" (input %s)", input) else "")
  warning(structure(class = c("near_limit", "warning", "condition"),
                    list(message = msg, call = NULL, input = input, field = field)))
}

# Run a function with some uncertain arguments through the C propagate call.
.rm_run_uncertain <- function(fname, args, fields, env) {
  argn <- names(formals(get(fname, envir = environment(.rm_run))))
  nominal <- .rm_accessor("nominal", env)
  std_dev <- .rm_accessor("std_dev", env)
  if (is.null(nominal) || is.null(std_dev)) {
    stop("uncertain arguments need nominal() and std_dev() accessors", call. = FALSE)
  }
  covariance <- .rm_accessor("covariance", env)
  is_u <- vapply(args, inherits, NA, what = "uncertain")
  for (a in args[is_u]) {
    if (length(nominal(a)) != 1L || length(std_dev(a)) != 1L) {
      stop(sprintf("%s: uncertain arrays and batch samples are not supported; use one scalar", fname),
           call. = FALSE)
    }
  }
  ints <- if (fname == "julian_day") 1:2 else integer(0)
  if (any(is_u[ints])) {
    stop(sprintf("%s: argument %s must be a plain number", fname, argn[ints[is_u[ints]][1]]),
         call. = FALSE)
  }
  real <- setdiff(seq_along(args), ints)
  vals <- args[real]
  nom <- vapply(vals, function(v) if (inherits(v, "uncertain")) as.double(nominal(v)) else as.double(v), 0)
  sds <- vapply(vals, function(v) if (inherits(v, "uncertain")) as.double(std_dev(v)) else 0, 0)
  plain_args <- vapply(seq_along(args), function(i) {
    if (is_u[i]) as.double(nominal(args[[i]])) else as.double(args[[i]])
  }, 0)
  skip <- .rm_plain_only[fname]
  out_fields <- if (length(fields) == 0L) "" else fields[!(fields %in% skip)]
  if (fname == "next_moon_quarter") out_fields <- "jd_tt"
  res <- .Call(C_rm_propagate, fname, nom, sds,
               .rm_correlation(vals, sds, covariance), as.double(unlist(args[ints])),
               length(out_fields))
  if (res$status == 8L && !nzchar(res$field)) res$field <- out_fields[1]
  if (res$status != 0L) .rm_stop(fname, res)
  size <- length(real)
  values <- list(); unavailable <- character(0)
  for (k in seq_along(out_fields)) {
    f <- out_fields[k]
    note <- res$note[k]
    kind <- bitwAnd(note, 255L)
    if (kind == 2L) {
      values[[f]] <- NA_real_
      unavailable[f] <- res$note_text[k]
      next
    }
    if (kind != 0L) {
      idx <- bitwShiftR(note, 8L) - 1L
      who <- if (idx >= 0L && idx < size) argn[real[idx + 1L]] else ""
      .rm_near_limit(fname, f, res$note_text[k], who)
    }
    result <- res$value[k]
    for (i in seq_len(size)) {
      if (inherits(vals[[i]], "uncertain")) {
        result <- result + res$grad[(k - 1L) * size + i] * (vals[[i]] - nom[i])
      }
    }
    values[[f]] <- result
  }
  if (length(values) == 0L || all(vapply(values, function(v) !inherits(v, "uncertain") && is.na(v), NA))) {
    .rm_stop(fname, list(status = 8L, field = out_fields[1], reason = "every output is unavailable"))
  }
  if (length(fields) == 0L) return(values[[1L]])
  plain <- .Call(C_rm_call, fname, plain_args)
  all_values <- stats::setNames(as.list(plain$values), fields)
  for (f in names(values)) all_values[[f]] <- values[[f]]
  all_values$unavailable <- as.list(unavailable)
  all_values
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
  body(f) <- bquote(.rm_run(.(fname), list(..(lapply(argn, as.name))), .(fields), parent.frame()),
                    splice = TRUE)
  f
}

for (.line in Filter(nzchar, strsplit(.rm_table, "\n", fixed = TRUE)[[1]])) {
  assign(strsplit(.line, "|", fixed = TRUE)[[1]][1], .rm_make(.line))
}
rm(.line)

# Batch calls. One call of the C batch function per R call; no loop over the scalar call.
# The result is list(values, error): values has the length of the input, an invalid element is NaN,
# and error is NULL or the ricemath_sky_error of the first invalid element. Its `index` field
# is the position of that element counted from 1.
.rm_batch <- function(fname, a, b = NULL) {
  res <- .Call(C_rm_batch, fname, as.double(a), if (is.null(b)) NULL else as.double(b))
  err <- NULL
  if (res$status != 0L) {
    err <- tryCatch(.rm_stop(fname, res), error = function(e) e)
    err$index <- if (res$has_index) res$index + 1 else NA_real_
  }
  list(values = res$values, error = err)
}

#' Mean obliquity for a vector of TT Julian days.
mean_obliquity_batch <- function(jd_tt) .rm_batch("mean_obliquity", jd_tt)

#' Greenwich mean sidereal time for a vector of UT1 Julian days.
greenwich_mean_sidereal_time_batch <- function(jd_ut1) .rm_batch("greenwich_mean_sidereal_time", jd_ut1)

#' Illuminated fraction for a vector of phase angles (radians).
illuminated_fraction_batch <- function(phase_angle) .rm_batch("illuminated_fraction", phase_angle)

#' TT Julian days from UT1 Julian days and TT minus UT1 in seconds; both vectors have one length.
tt_from_ut1_batch <- function(jd_ut1, delta_t) .rm_batch("tt_from_ut1", jd_ut1, delta_t)

#' UT1 Julian days from TT Julian days and TT minus UT1 in seconds; both vectors have one length.
ut1_from_tt_batch <- function(jd_tt, delta_t) .rm_batch("ut1_from_tt", jd_tt, delta_t)

#' The version of the C library.
sky_version <- function() .Call(C_rm_version)

#' Call a function and return a list with status, values, field and reason; it never raises.
sky_try <- function(name, ...) .rm_try(name, c(...))

# Boundary rows: a data frame or list with ra_low, ra_high, dec_low (radians, B1875.0) and abbreviation
# (three ASCII characters). The result is the abbreviation of the first row that contains the direction,
# or NULL when no row does.
.rm_constellation <- function(fname, args, boundaries) {
  b <- as.list(boundaries)
  need <- c("ra_low", "ra_high", "dec_low", "abbreviation")
  if (!all(need %in% names(b))) stop("boundaries need ra_low, ra_high, dec_low and abbreviation", call. = FALSE)
  res <- .Call(C_rm_constellation, fname, as.double(args), as.double(b$ra_low), as.double(b$ra_high),
               as.double(b$dec_low), as.character(b$abbreviation))
  if (res$status != 0L) .rm_stop(fname, res)
  res$label
}

#' Look up a direction of any epoch (radians, TT Julian days) in caller-supplied boundary rows.
constellation_at <- function(right_ascension, declination, jd_tt, boundaries) {
  .rm_constellation("constellation_at", c(right_ascension, declination, jd_tt), boundaries)
}

#' Look up a B1875.0 direction (radians) in caller-supplied boundary rows.
constellation_at_b1875 <- function(right_ascension, declination, boundaries) {
  .rm_constellation("constellation_at_b1875", c(right_ascension, declination), boundaries)
}

.rm_search <- function(fname, args, fn, fn2 = NULL) {
  res <- .Call(C_rm_search, fname, as.double(args), fn, fn2)
  if (res$status != 0L) .rm_stop(fname, res)
  res$values
}

#' Rise, transit and set of a body. `body(jd_tt)` returns c(right_ascension, declination, standard_altitude)
#' in radians. An R error in `body` gives a ricemath_sky_error, never a crash.
rise_transit_set <- function(jd_ut1_start, delta_t, latitude, longitude, body) {
  v <- .rm_search("rise_transit_set", c(jd_ut1_start, delta_t, latitude, longitude), body)
  stats::setNames(as.list(v), c("rise", "transit", "set", "has_rise", "has_transit", "has_set"))
}

#' Next apsis by search. `apsis` is 0 for the minimum distance and 1 for the maximum (as in next_apsis_kepler).
#' `distance(jd_tt)` returns one number.
next_apsis_search <- function(jd_tt, apsis, step_days, distance) {
  v <- .rm_search("next_apsis_search", c(jd_tt, apsis, step_days), distance)
  stats::setNames(as.list(v), c("jd_tt", "distance"))
}

#' Transit of a planet over the Sun. `sun(jd_tt)` and `planet(jd_tt)` return
#' c(right_ascension, declination, distance_km).
planet_transit_search <- function(jd_tt_start, jd_tt_end, sun_radius_km, planet_radius_km, sun, planet) {
  v <- .rm_search("planet_transit_search", c(jd_tt_start, jd_tt_end, sun_radius_km, planet_radius_km), sun, planet)
  stats::setNames(as.list(v), c("has_transit", "has_interior", "exterior_ingress", "interior_ingress",
                                "greatest", "interior_egress", "exterior_egress", "min_separation"))
}
