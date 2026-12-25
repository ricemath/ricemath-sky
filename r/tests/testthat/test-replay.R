# Given the result rows of the C library for the repository fixtures, when each row is called
# from R, then the status, the result bits and the field name agree.
hex_to_double <- function(h) {
  if (h == "-" || h == "") return(numeric(0))
  vapply(strsplit(h, ",", fixed = TRUE)[[1]], function(x) {
    b <- as.raw(strtoi(substring(x, seq(1, 15, 2), seq(2, 16, 2)), 16L))
    readBin(rev(b), "double", endian = "little")
  }, numeric(1), USE.NAMES = FALSE)
}
double_to_hex <- function(v) {
  paste(vapply(v, function(x) {
    paste(rev(as.character(writeBin(x, raw(), endian = "little"))), collapse = "")
  }, character(1)), collapse = ",")
}

test_that("every fixture row of the C library replays from R", {
  path <- Sys.getenv("RICEMATH_SKY_RESULTS")
  skip_if(path == "", "RICEMATH_SKY_RESULTS is not set")
  rows <- strsplit(readLines(path), "\t", fixed = TRUE)
  rows <- Filter(function(r) r[1] == "R", rows)
  expect_gt(length(rows), 1000)
  done <- 0L
  for (r in rows) {
    name <- r[2]
    if (!exists(name, envir = asNamespace("ricemathsky"), inherits = FALSE)) next
    # These take R functions or boundary rows, not plain numbers: test-search.R and test-constellations.R cover them.
    if (name %in% c("rise_transit_set", "next_apsis_search", "planet_transit_search",
                    "constellation_at", "constellation_at_b1875")) next
    got <- sky_try(name, hex_to_double(r[4]))
    code <- as.integer(r[5])
    id <- paste(name, r[3])
    expect_identical(got$status, code, info = id)
    if (code == 0L) {
      expect_identical(double_to_hex(got$values), r[6], info = id)
    } else {
      expect_identical(if (nzchar(got$field)) got$field else "-", r[7], info = id)
    }
    done <- done + 1L
  }
  expect_gt(done, 1000)
})
