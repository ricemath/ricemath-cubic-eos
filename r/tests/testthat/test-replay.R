results_path <- function() {
  path <- Sys.getenv("RICEMATH_CUBIC_EOS_RESULTS")
  if (!nzchar(path)) stop("RICEMATH_CUBIC_EOS_RESULTS is not set: it names fixture_results.tsv")
  path
}

test_that("every double-precision row of the results file replays with equal bits", {
  results <- read_results(results_path())
  rows <- Filter(function(row) row[[2L]] == "f64", results$rows)
  expect_gt(length(rows), 100L)
  differences <- Filter(Negate(is.null), lapply(rows, replay_row))
  expect_equal(length(differences), 0L, info = paste(head(unlist(differences), 10L), collapse = "\n"))
})

test_that("every function of the results file has a row and the count equals END", {
  results <- read_results(results_path())
  expect_equal(length(results$rows), results$end)
  seen <- unique(FUNCTION_NAMES[as.integer(vapply(
    Filter(function(row) row[[2L]] == "f64", results$rows), `[`, "", 3L)) + 1L])
  expect_setequal(seen, FUNCTION_NAMES)
})
