# Given the rows of tests/fixtures/constellations.tsv, when constellation_at and constellation_at_b1875
# run from R, then each label equals the fixture match and each error row raises an error.
test_that("constellation lookups replay the fixture rows", {
  root <- Sys.getenv("RICEMATH_SKY_ROOT")
  skip_if(root == "", "RICEMATH_SKY_ROOT is not set")
  lines <- readLines(file.path(root, "tests", "fixtures", "constellations.tsv"))
  lines <- lines[!startsWith(lines, "#")][-1]
  n <- 0L
  for (ln in lines) {
    f <- strsplit(ln, "\t", fixed = TRUE)[[1]]
    if (startsWith(f[6], "NULL:")) next
    items <- if (f[6] == "-") character(0) else strsplit(f[6], ";", fixed = TRUE)[[1]]
    parts <- strsplit(items, ",", fixed = TRUE)
    b <- list(ra_low = as.numeric(vapply(parts, `[`, "", 1)), ra_high = as.numeric(vapply(parts, `[`, "", 2)),
              dec_low = as.numeric(vapply(parts, `[`, "", 3)), abbreviation = vapply(parts, `[`, "", 4))
    ra <- as.numeric(f[3]); dec <- as.numeric(f[4])
    run <- function() if (f[1] == "constellation_at") constellation_at(ra, dec, as.numeric(f[5]), b)
                      else constellation_at_b1875(ra, dec, b)
    if (startsWith(f[7], "InvalidInput:")) {
      expect_error(run(), class = "ricemath_sky_error", info = ln)
    } else if (f[8] == "-") {
      expect_null(run(), info = ln)
    } else {
      expect_identical(run(), f[8], info = ln)
    }
    n <- n + 1L
  }
  expect_gte(n, 60L)
})

# Given a boundary label of two characters, when constellation_at_b1875 runs, then it stops with an error.
test_that("a bad label is refused", {
  b <- list(ra_low = 0, ra_high = 1, dec_low = 0, abbreviation = "Aa")
  expect_error(constellation_at_b1875(0.5, 0.5, b))
})
