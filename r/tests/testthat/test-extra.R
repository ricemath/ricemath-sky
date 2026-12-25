# Given the reference rows of tests/reference/local_solar_eclipse.tsv, when local_solar_eclipse runs from R,
# then each field is within the tolerance of its row.
test_that("local_solar_eclipse agrees with the reference rows", {
  root <- Sys.getenv("RICEMATH_SKY_ROOT")
  skip_if(root == "", "RICEMATH_SKY_ROOT is not set")
  lines <- readLines(file.path(root, "tests", "reference", "local_solar_eclipse.tsv"))
  rows <- strsplit(lines[!startsWith(lines, "#") & startsWith(lines, "local_solar_eclipse")], "\t", fixed = TRUE)
  expect_gt(length(rows), 10)
  map <- c(max = "maximum_jd_tt", max_alt = "maximum_sun_altitude", magnitude = "magnitude",
           ratio = "moon_sun_ratio", c1 = "first_contact_jd_tt", c1_alt = "first_contact_sun_altitude",
           c2 = "second_contact_jd_tt", c2_alt = "second_contact_sun_altitude",
           c3 = "third_contact_jd_tt", c3_alt = "third_contact_sun_altitude",
           c4 = "fourth_contact_jd_tt", c4_alt = "fourth_contact_sun_altitude", kind = "kind")
  n <- 0L
  for (r in rows) {
    a <- as.numeric(r[3:7])
    res <- local_solar_eclipse(a[1], a[2], a[3], a[4], a[5])
    f <- map[[r[2]]]
    got <- res[[f]]
    if (r[2] == "kind") {
      # The C kind is 0 partial, 1 annular, 2 total; the reference is 0 none, 1, 2, 3.
      expect_equal(if (res$has_eclipse == 1) got + 1 else 0, as.numeric(r[8]), info = paste(r, collapse = " "))
    } else if (is.finite(as.numeric(r[8]))) {
      expect_lte(abs(got - as.numeric(r[8])), as.numeric(r[10]), label = paste(r, collapse = " "))
    }
    n <- n + 1L
  }
  expect_gt(n, 10L)
})

test_that("local_solar_eclipse rejects a latitude out of range", {
  expect_error(local_solar_eclipse(2460409.26, 69, 9, 0, 0), class = "ricemath_sky_error")
})

# Given a two-body orbit with perihelion at the epoch, when next_apsis_kepler runs, then the apsis time and
# distance equal the closed form.
test_that("next_apsis_kepler matches the closed form and rejects a bad eccentricity", {
  t0 <- 2451600.25; a <- 0.387; e <- 0.2056; p <- 87.969
  peri <- next_apsis_kepler(t0 + 1, 0, t0, 0, 2 * pi / p, a, e)
  expect_lt(abs(peri$jd_tt - (t0 + p)), 1e-8)
  expect_lt(abs(peri$distance - a * (1 - e)), 1e-15)
  ap <- next_apsis_kepler(t0 + 1, 1, t0, 0, 2 * pi / p, a, e)
  expect_lt(abs(ap$jd_tt - (t0 + p / 2)), 1e-8)
  expect_error(next_apsis_kepler(t0, 0, t0, 0, 2 * pi / p, a, 1.5), class = "ricemath_sky_error")
})
