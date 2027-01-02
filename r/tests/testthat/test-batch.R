# Given valid inputs of length 0, 1, 64 and 65, when a batch call runs, then the result has the
# input length and the same bits as the scalar call. Given one invalid element, it is NaN and the
# error carries its index.
cases <- list(
  list("mean_obliquity", mean_obliquity_batch, mean_obliquity, 1L, 2451545, 1e30),
  list("greenwich_mean_sidereal_time", greenwich_mean_sidereal_time_batch,
       greenwich_mean_sidereal_time, 1L, 2451545, Inf),
  list("illuminated_fraction", illuminated_fraction_batch, illuminated_fraction, 1L, 0.5, Inf),
  list("tt_from_ut1", tt_from_ut1_batch, tt_from_ut1, 2L, 2451545, Inf),
  list("ut1_from_tt", ut1_from_tt_batch, ut1_from_tt, 2L, 2451545, Inf)
)

bits <- function(x) vapply(x, function(v) paste(as.character(writeBin(v, raw())), collapse = ""), "")

call_batch <- function(f, count, a, b) if (count == 1L) f(a) else f(a, b)
call_scalar <- function(f, count, a, b) {
  vapply(seq_along(a), function(i) if (count == 1L) f(a[i]) else f(a[i], b[i]), 0)
}

test_that("batch calls match the scalar calls bit for bit", {
  for (case in cases) {
    for (n in c(0L, 1L, 64L, 65L)) {
      a <- case[[5]] + 0.01 * seq_len(n)
      b <- 69 + 0.001 * seq_len(n)
      res <- call_batch(case[[2]], case[[4]], a, b)
      expect_null(res$error)
      expect_length(res$values, n)
      expect_identical(bits(res$values), bits(call_scalar(case[[3]], case[[4]], a, b)), info = case[[1]])
    }
  }
})

test_that("an invalid element is NaN and the error names the first one", {
  for (case in cases) {
    a <- case[[5]] + 0.01 * seq_len(5)
    b <- 69 + 0.001 * seq_len(5)
    a[4] <- case[[6]]
    res <- call_batch(case[[2]], case[[4]], a, b)
    expect_true(is.nan(res$values[4]), info = case[[1]])
    expect_s3_class(res$error, "ricemath_sky_error")
    expect_equal(res$error$index, 4)
    ok <- c(1, 2, 3, 5)
    expect_identical(bits(res$values[ok]),
                     bits(call_scalar(case[[3]], case[[4]], a[ok], b[ok])), info = case[[1]])
  }
})

test_that("arrays of different lengths are refused", {
  expect_error(tt_from_ut1_batch(c(1, 2), 69), "differ in length")
})
