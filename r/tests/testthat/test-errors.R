# Given input the C library rejects, when a function is called, then R gets an error and goes on.
test_that("a bad argument raises a ricemath_sky_error and the session goes on", {
  err <- tryCatch(julian_day(2024, 13, 1), error = function(e) e)
  expect_s3_class(err, "ricemath_sky_error")
  expect_identical(err$kind, "invalid_input")
  expect_true(nzchar(err$field))
  expect_equal(julian_day(2000, 1, 1.5), 2451545)
})

test_that("sky_try returns the status and never raises for a rejected input", {
  res <- sky_try("julian_day", 2024, 13, 1)
  expect_gt(res$status, 0L)
  expect_length(res$values, 0L)
  expect_error(sky_try("julian_day", 1, 2), "needs 3 numbers")
  expect_error(sky_try("no_such_function", 1), "unknown function")
})

test_that("not-a-number input gives an error, not a crash", {
  expect_error(sun_position(NaN), class = "ricemath_sky_error")
})

test_that("results come back as plain numbers and named lists", {
  d <- calendar_date(2451545)
  expect_named(d, c("year", "month", "day"))
  expect_equal(d$year, 2000)
  expect_match(sky_version(), "^[0-9]")
})
