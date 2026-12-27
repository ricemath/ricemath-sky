# Runs the R examples of r/README.md in order, in one new environment.
# Only the ```r blocks are run: installation commands are ```sh blocks and are left out.
test_that("the examples of the R page run in order", {
  page <- test_path("..", "..", "README.md")
  expect_true(file.exists(page), info = "r/README.md is missing")
  skip_if_not(file.exists(page))
  lines <- readLines(page, warn = FALSE)
  starts <- which(lines == "```r")
  expect_true(length(starts) > 0, info = "r/README.md has no ```r example")
  env <- new.env(parent = globalenv())
  for (s in starts) {
    e <- s + which(lines[(s + 1):length(lines)] == "```")[1]
    code <- lines[(s + 1):(e - 1)]
    err <- tryCatch({
      eval(parse(text = code), envir = env)
      NULL
    }, error = function(err) conditionMessage(err))
    expect_null(err, info = paste("example at r/README.md line", s, "stopped"))
  }
})
