# The PH and PS flash, the critical point and the phase envelope against the reference data.
# The data files are read in place from tests/data and tests/fixtures of the repository.

data_dir <- function() {
  path <- Sys.getenv("RICEMATH_UNCERTAIN_REFERENCE")
  if (!nzchar(path)) skip("RICEMATH_UNCERTAIN_REFERENCE is not set")
  dirname(path)
}

data_rows <- function(name) {
  lines <- readLines(file.path(data_dir(), name))
  lines <- lines[nzchar(lines) & !startsWith(lines, "#")]
  strsplit(lines, "\t", fixed = TRUE)
}

case_mixture <- function(code, family) {
  lines <- readLines(file.path(data_dir(), "..", "fixtures", "cases.tsv"))
  fields <- strsplit(lines[!startsWith(lines, "#")], "\t", fixed = TRUE)
  fields <- Filter(function(f) length(f) == 3L && f[1L] == as.character(code), fields)
  get <- function(name) {
    hit <- Filter(function(f) f[2L] == name, fields)
    if (length(hit) == 0L || hit[[1L]][3L] == "-") return(NULL)
    as.numeric(strsplit(hit[[1L]][3L], ",", fixed = TRUE)[[1L]])
  }
  list(mixture = list(family = as.integer(family), tc = get("tc"), pc = get("pc"),
                      omega = get("omega"), kij = get("kij")), z = get("x"))
}

near <- function(got, want, relative, absolute = 0) {
  expect_true(all(abs(got - want) <= absolute + relative * abs(want)),
              info = paste(got, want, collapse = " "))
}

test_that("ph_flash and ps_flash agree with the reference data", {
  rows <- data_rows("flash_energy.tsv")[-1L]
  expect_equal(length(rows), 64L)
  for (f in rows) {
    num <- function(i) as.numeric(f[i])
    m <- case_mixture(num(3L), num(2L))
    n <- length(m$z)
    idx <- seq_len(n) - 1
    coefficients <- as.vector(rbind(30 + 5 * idx, 0.01, 0.00001))
    reference <- as.vector(rbind(300, 1e5, 100 * idx, idx))
    solve <- if (f[1L] == "ph_flash") ph_flash else ps_flash
    r <- solve(m$mixture, m$z, coefficients, reference, num(6L), num(7L), num(5L) * 0.95, num(5L) * 1.05)
    near(r$t, num(5L), 2e-8, 1e-8)
    near(c(r$v, r$z_liquid, r$z_vapor), c(num(9L), num(10L), num(11L)), 2e-8, 1e-8)
    near(r$x, as.numeric(strsplit(f[12L], "~", fixed = TRUE)[[1L]]), 2e-8, 1e-8)
    near(r$y, as.numeric(strsplit(f[13L], "~", fixed = TRUE)[[1L]]), 2e-8, 1e-8)
  }
})

test_that("critical_point and critical_point_from agree with the reference data", {
  count <- 0L
  for (f in data_rows("critical_replay.tsv")) {
    if (!(f[1L] %in% c("critical_point", "critical_point_from"))) next
    num <- function(i) as.numeric(f[i])
    m <- case_mixture(num(3L), num(2L))
    r <- if (f[1L] == "critical_point") {
      critical_point(m$mixture, m$z)
    } else {
      critical_point_from(m$mixture, m$z, num(4L) * 1.01, num(6L) * 1.01)
    }
    near(c(r$t, r$p, r$v), c(num(4L), num(5L), num(6L)), 1e-5)
    count <- count + 1L
  }
  expect_equal(count, 12L)
})

test_that("phase_envelope and phase_envelope_with_options agree with the reference data", {
  checked <- 0L
  for (f in data_rows("envelope.tsv")) {
    if (!(f[1L] %in% c("phase_envelope", "phase_envelope_with_options")) || f[5L] != "64") next
    m <- case_mixture(2, as.numeric(f[2L]))
    e <- if (f[1L] == "phase_envelope") {
      phase_envelope(m$mixture, m$z, 180, 8)
    } else {
      phase_envelope_with_options(m$mixture, m$z, 180, as.integer(f[4L]), 1 / 32, 8)
    }
    i <- as.integer(f[6L]) + 1L
    want <- as.numeric(strsplit(f[8L], ",", fixed = TRUE)[[1L]])
    near(c(e$points[i, 1:2], e$incipient[i, ]), want, 32768 * .Machine$double.eps)
    checked <- checked + 1L
  }
  expect_equal(checked, 72L)
})

test_that("full_phase_envelope finds the critical point", {
  m <- case_mixture(2, 2)
  f <- full_phase_envelope(m$mixture, m$z, 250, 1 / 32, 400)
  c0 <- critical_point(m$mixture, m$z)
  near(f$critical, c(c0$t, c0$p, c0$v), 1e-5)
  expect_equal(f$points[f$critical_index, 1L], f$critical[1L])
  expect_true(f$max_temperature[1L] >= max(f$points[, 1L]) - 1e-9)
})

test_that("an invalid input gives an R error and the session goes on", {
  m <- case_mixture(2, 2)
  expect_error(phase_envelope(m$mixture, m$z, -1, 8), "invalid_input")
  expect_error(phase_envelope(m$mixture, m$z, 180, 0), "invalid_input|npoints")
  expect_error(critical_point(m$mixture, c(0, 0)), "invalid_input")
  expect_error(ph_flash(m$mixture, m$z, c(30, 0.01, 1e-5), c(300, 1e5, 0, 0), 1e5, 1, 250, 400), "invalid_input")
  expect_error(critical_point_from(m$mixture, m$z, NaN, 1e-4), "invalid_input")
})
