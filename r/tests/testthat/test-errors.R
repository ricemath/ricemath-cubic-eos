test_that("input that the C library rejects gives an R error and the session goes on", {
  e <- tryCatch(omega_a(99L), error = function(e) e)
  expect_s3_class(e, "cubiceos_error")
  expect_equal(e$kind, "invalid_input")
  expect_gt(e$status, 0L)
  expect_match(conditionMessage(e), "invalid_input")
  expect_equal(omega_b(0L), 1 / 8)
})

test_that("the error names the argument and a bad value does not stop the process", {
  mix <- list(family = 2L, tc = 190.6, pc = 4.6e6, omega = 0.011, kij = NULL)
  e <- tryCatch(ln_phi(mix, 1, -5, 1e5, 1), error = function(e) e)
  expect_s3_class(e, "cubiceos_error")
  expect_true(nzchar(e$field))
  expect_error(m_factor(2L, NaN), class = "cubiceos_error")
})

test_that("a wrong R value is an R error, not a crash", {
  expect_error(omega_a("a"), "numeric")
  expect_error(m_factor(2L, c(1, 2)), "one number")
  expect_error(pure_a(2L, list(tc = 1), 300), "numeric vector")
  expect_error(ln_phi(list(), 1, 1, 1, 1))
})

test_that("more components than the library allows are an error", {
  n <- 100L
  mix <- list(family = 2L, tc = rep(300, n), pc = rep(4e6, n), omega = rep(0.1, n))
  expect_error(pressure(mix, rep(1 / n, n), 300, 1e-3), class = "cubiceos_error")
})
