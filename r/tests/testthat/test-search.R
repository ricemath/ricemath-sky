# Given a two-body orbit, when next_apsis_search runs on its distance function, then it finds the apsis of
# next_apsis_kepler within 1e-3 day.
test_that("next_apsis_search agrees with next_apsis_kepler", {
  a <- 1.5; e <- 0.3; n <- 0.01; epoch <- 2460000; m0 <- 1.0
  dist <- function(jd) {
    m <- m0 + n * (jd - epoch); E <- m
    for (i in 1:60) E <- E - (E - e * sin(E) - m) / (1 - e * cos(E))
    c(a * (1 - e * cos(E)))
  }
  for (ap in 0:1) {
    ref <- next_apsis_kepler(epoch + 10, ap, epoch, m0, n, a, e)
    got <- next_apsis_search(epoch + 10, ap, 5, dist)
    expect_lt(abs(got$jd_tt - ref$jd_tt), 1e-3)
    expect_lt(abs(got$distance - ref$distance), 1e-6)
  }
})

# Given a fixed star, when rise_transit_set runs, then the transit is within a day and the flags are 1.
test_that("rise_transit_set finds the transit of a fixed star", {
  body <- function(jd) c(1.0, 0.2, -0.0145)
  r <- rise_transit_set(2460000.5, 69, 0.5, 0.0, body)
  expect_equal(r$has_transit, 1)
  expect_gte(r$transit, 2460000.5); expect_lt(r$transit, 2460001.5)
  expect_equal(r$has_rise, 1); expect_equal(r$has_set, 1)
  expect_true(is.finite(r$rise) && is.finite(r$set))
})

# Given a Sun and a planet that cross, when planet_transit_search runs, then the transit is found with
# its greatest time inside the window; a planet far away gives has_transit 0.
test_that("planet_transit_search finds a made-up transit and none for a far planet", {
  sun <- function(jd) c(1.0, 0.0, 1.0)
  near <- function(jd) c(1.0 + 0.02 * (jd - 2451545.5), 0.0, 0.3)
  far <- function(jd) c(2.0, 0.0, 0.3)
  t <- planet_transit_search(2451545, 2451546, 700000, 6000, sun, near)
  expect_equal(t$has_transit, 1)
  expect_lt(abs(t$greatest - 2451545.5), 1e-4)
  f <- planet_transit_search(2451545, 2451546, 700000, 6000, sun, far)
  expect_equal(f$has_transit, 0)
})

# Given a callback that fails or returns the wrong shape, when a search runs, then a
# ricemath_sky_error is raised and R does not crash.
test_that("callback errors do not cross the C call", {
  expect_error(rise_transit_set(2460000.5, 69, 0.5, 0, function(jd) stop("boom")), class = "ricemath_sky_error")
  expect_error(next_apsis_search(2460000, 0, 5, function(jd) c(1, 2)), class = "ricemath_sky_error")
  expect_error(planet_transit_search(2451545, 2451546, 700000, 6000, function(jd) 1, function(jd) 1),
               class = "ricemath_sky_error")
  expect_error(next_apsis_search(2460000, 0, -5, function(jd) 1), class = "ricemath_sky_error")
})
