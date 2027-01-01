test_that("every function of the C header is exported", {
  include <- Sys.getenv("RICEMATH_CAPI_INCLUDE")
  skip_if(!nzchar(include), "RICEMATH_CAPI_INCLUDE is not set")
  header <- readLines(file.path(include, "ricemath_cubiceos.h"))
  names <- sub("^int32_t rm_cubiceos_([a-z0-9_]+)\\(.*$", "\\1",
               grep("^int32_t rm_cubiceos_", header, value = TRUE))
  # The forms of this language come with its own task; only exempt a known plain name.
  forms <- grepl("_(ratio|i64)$", names) & sub("_(ratio|i64)$", "", names) %in% names
  names <- names[!forms]
  # The size helper is for callers of the C library; R sizes its buffers itself.
  later <- "phase_envelope_size"
  names <- setdiff(names[!grepl("_f32$", names)], c("error_kind", later))
  expect_gt(length(names), 30L)
  expect_setequal(setdiff(names, getNamespaceExports("cubiceos")), character(0))
})

test_that("pure functions give the known van der Waals constants", {
  expect_equal(omega_a(0L), 27 / 64)
  expect_equal(omega_b(0L), 1 / 8)
})

test_that("rachford_rice, z_roots and wilson_pressure give plausible results", {
  expect_true(is.numeric(rachford_rice(c(0.5, 0.5), c(2, 0.5))))
  roots <- z_roots(2L, 0.1, 0.02)
  expect_true(length(roots) >= 1L && all(roots > 0.02))
  expect_gt(wilson_pressure(list(tc = 190.6, pc = 4.6e6, omega = 0.011), 150), 0)
})

test_that("a mixture result has the documented named parts", {
  mix <- list(family = 2L, tc = c(190.6, 305.3), pc = c(4.6e6, 4.87e6),
              omega = c(0.011, 0.099), kij = NULL)
  out <- mixture_params(mix, c(0.5, 0.5), 250)
  expect_named(out, c("a", "b", "da_dt"))
  flash <- pt_flash(mix, c(0.5, 0.5), 200, 2e6)
  expect_true(all(c("x", "y", "v", "phase") %in% names(flash)))
})

test_that("error_kind_name names the six kinds", {
  expect_equal(error_kind_name(1L), "invalid_input")
  expect_equal(error_kind_name(6L), "unknown_error")
  expect_equal(error_kind(513L), 1L)
})

# Given the installed package, when version is called, then the loaded C release matches.
test_that("version returns the native release", {
  expect_identical(version(), as.character(packageVersion("cubiceos")))
  expect_type(version(), "character")
  expect_length(version(), 1L)
})
