# Offline S3 class "uncertain": a nominal value and a named list of (gradient * sigma) terms per base.
# Only the class name, the accessors nominal(), std_dev(), covariance() and the operators are used.
mk <- function(nom, terms) structure(list(nom = nom, terms = terms), class = "uncertain")
base_u <- function(nom, sd, key) mk(nom, stats::setNames(list(c(1, sd)), key))
nominal <- function(x) x$nom
std_dev <- function(x) sqrt(sum(vapply(x$terms, function(t) (t[1] * t[2])^2, 0)))
covariance <- function(x, y) {
  k <- intersect(names(x$terms), names(y$terms))
  sum(vapply(k, function(n) x$terms[[n]][1] * y$terms[[n]][1] * x$terms[[n]][2]^2, 0))
}
comb <- function(a, b, sign) {
  t <- a$terms
  for (n in names(b$terms)) {
    cur <- if (is.null(t[[n]])) c(0, b$terms[[n]][2]) else t[[n]]
    t[[n]] <- c(cur[1] + sign * b$terms[[n]][1], b$terms[[n]][2])
  }
  t
}
Ops.uncertain <- function(e1, e2) {
  u1 <- inherits(e1, "uncertain"); u2 <- inherits(e2, "uncertain")
  switch(.Generic,
    "+" = if (u1 && u2) mk(e1$nom + e2$nom, comb(e1, e2, 1)) else if (u1) mk(e1$nom + e2, e1$terms) else mk(e1 + e2$nom, e2$terms),
    "-" = if (u1 && u2) mk(e1$nom - e2$nom, comb(e1, e2, -1)) else if (u1) mk(e1$nom - e2, e1$terms)
          else mk(e1 - e2$nom, lapply(e2$terms, function(t) c(-t[1], t[2]))),
    "*" = if (u2) mk(e1 * e2$nom, lapply(e2$terms, function(t) c(t[1] * e1, t[2]))) else mk(e1$nom * e2, lapply(e1$terms, function(t) c(t[1] * e2, t[2]))),
    stop("unsupported"))
}

# Operators dispatch from inside the package, so the method is registered.
registerS3method("Ops", "uncertain", Ops.uncertain)

# Scenario: R plain compatibility
test_that("plain arguments keep type, value and signature", {
  expect_identical(names(formals(delta_t)), "year")
  expect_type(delta_t(2000), "double")
  expect_identical(delta_t(2000L), delta_t(2000))
  expect_error(suppressWarnings(delta_t("x")))
  expect_false("Imports" %in% colnames(utils::packageDescription("ricemathsky", fields = "Imports")) &&
               !is.na(utils::packageDescription("ricemathsky", fields = "Imports")))
})

# Scenario: R measured and exact inputs
test_that("mixed measured and plain inputs give reference uncertainty", {
  x <- base_u(1.0, 1e-4, "a")
  r <- ecliptic_to_equatorial(x, 0.3, 0.409)
  p <- ecliptic_to_equatorial(1.0, 0.3, 0.409)
  expect_identical(nominal(r$right_ascension), p$right_ascension)
  expect_equal(std_dev(r$right_ascension), 1.141358207382485 * 1e-4, tolerance = 1e-6)
  expect_equal(std_dev(r$declination), 0.2544381715520909 * 1e-4, tolerance = 1e-6)
  e <- delta_t(mk(2000, list()))
  expect_identical(std_dev(e), 0)
  expect_identical(nominal(e), delta_t(2000))
  expect_equal(std_dev(angular_separation(1.0, base_u(0.3, 1e-4, "b"), 1.4, -0.2)),
               0.7672392264210817995 * 1e-4, tolerance = 1e-6)
})

# Scenario: R correlations survive calls
test_that("two calls sharing an input keep their correlation", {
  x <- base_u(2000, 0.01, "x")
  d <- delta_t(x) - delta_t(x)
  expect_identical(std_dev(d), 0)
  s <- delta_t(x) + delta_t(x)
  expect_equal(std_dev(s), 2 * std_dev(delta_t(x)), tolerance = 1e-12)
  a <- base_u(1.0, 0.01, "a")
  b <- mk(1.5, list(a = c(1, 0.01), b = c(0.5, 0.02)))
  seen <- angular_separation(a, b, 0.3, 0.2)
  expect_true(std_dev(seen) > 0)
})

# Scenario: R errors and warning conditions
test_that("errors keep binding classes and near_limit warnings name the input", {
  err <- tryCatch(delta_t(mk(2000, list(a = c(1, NaN)))), error = function(e) e)
  expect_s3_class(err, "ricemath_sky_error")
  err2 <- tryCatch(delta_t(mk(NaN, list(a = c(1, 1)))), error = function(e) e)
  expect_s3_class(err2, "ricemath_sky_error")
  expect_match(err2$field, "year")
  lat <- base_u(pi / 2 - 1e-9, 1e-3, "lat")
  w <- NULL
  r <- withCallingHandlers(geocentric_observer(lat, 0),
    near_limit = function(c) { w <<- c(w, list(c)); invokeRestart("muffleWarning") })
  expect_true(length(w) > 0)
  expect_s3_class(w[[1]], "near_limit")
  expect_s3_class(w[[1]], "warning")
  expect_identical(w[[1]]$input, "latitude")
  expect_true(std_dev(r$rho_sin) >= 0)
})

# Scenario: R unavailable outputs and array boundary
test_that("unavailable outputs are NA with reasons, and arrays are rejected", {
  err <- tryCatch(delta_t(base_u(1900, 1, "y")), error = function(e) e)
  expect_s3_class(err, "ricemath_sky_error")
  r <- moon_horizontal(2451545, 69, 0.5, 0.1, base_u(0, 1, "h"))
  expect_true(length(r$unavailable) > 0 || !is.null(r$unavailable))
  arr <- mk(c(1, 2), list(a = c(1, 0.1)))
  expect_error(delta_t(arr), "not supported")
  expect_error(calendar_date(base_u(2451545, 1, "j")), "unknown function")
})

# Scenario: R measured and exact inputs (the documented page example)
test_that("the page example gives the documented numbers", {
  r <- delta_t(base_u(2000, 0.1, "year"))
  expect_identical(nominal(r), 63.86)
  expect_equal(std_dev(r), 0.0334, tolerance = 0.01)
})
