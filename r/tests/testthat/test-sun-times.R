# Given generated clock-day rows, when called, then all event fields match their tolerance.
test_that("sun_times replays all generated rows", {
  root <- Sys.getenv("RICEMATH_SKY_ROOT")
  rows <- read.delim(file.path(root, "tests/data/whole_task.tsv"), comment.char = "#",
                     stringsAsFactors = FALSE, check.names = FALSE)
  expect_equal(nrow(rows), 45L)
  for (i in seq_len(nrow(rows))) {
    row <- rows[i, ]
    got <- sun_times(row$year, row$month, row$day, row$offset,
                     row$latitude_deg, row$longitude_deg)
    field <- row$variant
    if (row$o == "-") {
      expect_equal(got[[paste0("has_", field)]], 0)
      expect_true(is.nan(got[[field]]))
    } else {
      expect_equal(got[[paste0("has_", field)]], 1)
      expect_lte(abs(got[[field]] - as.double(row$o)), row$tol)
    }
  }
})

# Given polar days and invalid input, when called, then kind, length and error are preserved.
test_that("sun_times preserves polar days and errors", {
  summer <- sun_times(2026, 6, 21, 1, 69.65, 18.96)
  winter <- sun_times(2026, 12, 21, 1, 69.65, 18.96)
  expect_equal(summer$kind, 1)
  expect_equal(summer$day_length, 24)
  expect_equal(winter$kind, 2)
  expect_equal(winter$day_length, 0)
  expect_error(sun_times(2026, 2, 31, 0, 0, 0), class = "ricemath_sky_error")
  expect_error(sun_times(2026, 6, 21, NaN, 0, 0), class = "ricemath_sky_error")
  expect_error(sun_times(2026, 6.5, 21, 0, 0, 0), "integers")
})
