# Measured scalar inputs of the R binding, with offline S3 test doubles.
# A double is a linear object: a value and its derivative to each independent input (by name).

lin <- function(val, d, nominal = NULL, std_dev = NULL, covariance = NULL) {
  x <- list(val = val, d = d)
  x$nominal <- nominal
  x$std_dev <- std_dev
  x$covariance <- covariance
  structure(x, class = "uncertain")
}

as_lin <- function(x) {
  if (inherits(x, "uncertain")) x else lin(as.numeric(x), numeric(0))
}

Ops.uncertain <- function(e1, e2) {
  a <- as_lin(e1)
  b <- as_lin(e2)
  ids <- union(names(a$d), names(b$d))
  pick <- function(x) {
    out <- stats::setNames(numeric(length(ids)), ids)
    out[names(x$d)] <- x$d
    out
  }
  switch(.Generic,
    "+" = lin(a$val + b$val, pick(a) + pick(b)),
    "-" = lin(a$val - b$val, pick(a) - pick(b)),
    "*" = if (length(a$d) == 0L) {
      lin(a$val * b$val, a$val * pick(b))
    } else {
      lin(a$val * b$val, b$val * pick(a))
    },
    stop("operator not supported")
  )
}

# The package calls the operators from its own namespace: register the double's method.
registerS3method("Ops", "uncertain", Ops.uncertain)

inp <- function(id, nominal, sd, covariance = NULL) {
  lin(nominal, stats::setNames(1, as.character(id)), nominal, sd, covariance)
}

deriv <- function(x, id) {
  v <- x$d[as.character(id)]
  if (is.na(v)) 0 else unname(v)
}

comp0 <- list(tc = 190.564, pc = 4599200, omega = 0.01142)

test_that("Plain R compatibility", {
  expect_identical(names(formals(pure_a)), c("family", "comp", "t"))
  expect_identical(names(formals(z_phase)), c("family", "a", "b", "phase"))
  expect_identical(names(formals(alpha_derivs)), c("form", "f1", "f2", "f3", "tc", "t"))
  expect_null(utils::packageDescription("cubiceos")$Imports)
  expect_type(pure_b(0L, comp0), "double")
  expect_identical(pure_b(0L, comp0), pure_b(0L, comp0))
  expect_error(m_factor(1L, "x"), "'omega' must be a numeric vector")
  expect_error(m_factor(1L, NULL), "'omega' must be a numeric vector")
})

split_row <- function(line) strsplit(line, "\t", fixed = TRUE)[[1L]]

form_args <- function(form) {
  if (form == "-" || form == "rk") {
    return(c(0, 0, 0, 0))
  }
  kind <- sub(":.*", "", form)
  a <- as.numeric(strsplit(sub("^[a-z]+:", "", form), ",")[[1L]])
  c(c(twu = 1, mc = 2)[[kind]], a)
}

call_row <- function(name, row, make) {
  xs <- as.numeric(strsplit(row[5L], ",")[[1L]])
  made <- lapply(seq_along(xs), function(i) make(i, xs[i]))
  fa <- form_args(row[3L])
  family <- as.integer(row[2L])
  phase <- if (row[4L] == "-") 0L else as.integer(row[4L])
  it <- 0L
  nxt <- function() {
    it <<- it + 1L
    made[[it]]
  }
  args <- list()
  for (p in names(formals(get(name, envir = asNamespace("cubiceos"))))) {
    args[[p]] <- switch(p,
      family = family, form = as.integer(fa[1L]), f1 = fa[2L], f2 = fa[3L], f3 = fa[4L],
      phase = phase, comp = list(tc = nxt(), pc = nxt(), omega = nxt()), nxt()
    )
  }
  list(args = args, xs = xs)
}

pick_output <- function(name, output, result, value) {
  if (name == "z_roots") {
    vals <- vapply(result, function(r) r$val, numeric(1L))
    return(result[[which.min(abs(vals - value))]])
  }
  idx <- c(z_l = 1L, z_v = 2L, value = 1L, d1 = 2L, d2 = 3L, ln_phi = 1L)[output]
  if (name %in% c("saturation_z", "alpha_derivs", "pure_a_derivs", "ln_phi_alpha")) {
    return(result[[if (is.na(idx)) 2L else idx]])
  }
  result
}

test_that("R measured scalar inputs", {
  path <- Sys.getenv("RICEMATH_UNCERTAIN_REFERENCE")
  skip_if(!nzchar(path), "RICEMATH_UNCERTAIN_REFERENCE is not set")
  lines <- readLines(path)
  lines <- lines[!grepl("^(#|function)", lines)]
  count <- 0L
  for (line in lines) {
    row <- split_row(line)
    name <- row[1L]
    value <- as.numeric(row[7L])
    grad <- as.numeric(strsplit(row[8L], ",")[[1L]])
    made <- call_row(name, row, function(i, x) inp(i, x, abs(x) * 1e-6 + 1e-12))
    result <- suppressWarnings(do.call(name, made$args))
    r <- pick_output(name, row[6L], result, value)
    expect_lt(abs(r$val - value), 1e-9 * max(abs(r$val), abs(value)) + 1e-300)
    plain <- call_row(name, row, function(i, x) x)
    if (!(name %in% c("z_roots", "saturation_z", "alpha_derivs", "pure_a_derivs", "ln_phi_alpha"))) {
      expect_identical(r$val, do.call(name, plain$args))
    }
    for (i in seq_along(grad)) {
      tol <- 1e-6 * max(abs(grad[i]), abs(value) / max(abs(made$xs[i]), 1e-300)) + 1e-14
      expect_lte(abs(deriv(r, i) - grad[i]), tol)
    }
    count <- count + 1L
  }
  expect_gt(count, 300L)
  r <- pure_a(1L, comp0, inp(7, 150, 1))
  expect_identical(names(r$d), "7")
  r0 <- pure_a(1L, comp0, inp(7, 150, 0))
  expect_identical(r0$val, r$val)
  expect_identical(r$val, pure_a(1L, comp0, 150))
  mixed <- pure_a(1L, list(tc = inp(1, 190.564, 0.1), pc = 4599200, omega = 0.01142), 150)
  expect_identical(names(mixed$d), "1")
})

test_that("R preserves correlations", {
  seen <- NULL
  original <- cubiceos:::.rm_call
  spy <- function(name, exact, value, std, corr, nout) {
    seen <<- corr
    original(name, exact, value, std, corr, nout)
  }
  testthat::local_mocked_bindings(.rm_call = spy, .package = "cubiceos")
  wilson_k(comp0, inp(0, 150, 1), inp(1, 1e6, 1e4))
  expect_null(seen)
  cov <- function(other) 0.5 * 1 * 1e4
  wilson_k(comp0, inp(0, 150, 1, cov), inp(1, 1e6, 1e4, cov))
  expect_identical(length(seen), 25L)
  expect_identical(seen[4L * 5L + 5L], 1)
  expect_equal(seen[3L * 5L + 5L], 0.5)
  expect_equal(seen[4L * 5L + 4L], 0.5)
  shared <- inp(2, 150, 1)
  a <- pure_a(1L, comp0, shared)
  b <- pure_a(1L, comp0, shared)
  expect_identical(deriv(a - b, 2), 0)
  c1 <- pure_a(1L, comp0, inp(3, 150, 1))
  expect_gt(abs(deriv(a - c1, 2)), 0)
})

test_that("R rejects invalid inputs", {
  for (bad in c(-1, Inf, NaN)) {
    expect_error(pure_a(1L, comp0, inp(0, 150, bad)), "std_dev")
  }
  err <- tryCatch(pure_a(1L, comp0, inp(0, -5, 1)), error = function(e) e)
  expect_s3_class(err, "cubiceos_error")
  expect_match(conditionMessage(err), "argument 't'")
  batch <- tryCatch(z_roots(1L, list(inp(0, 0.5, 0.1), 0.5), 0.02), error = function(e) e)
  expect_s3_class(batch, "cubiceos_type_error")
  expect_match(conditionMessage(batch), "array element")
  expect_error(pure_a(1L, comp0, structure(list(nominal = "a", std_dev = 1), class = "uncertain")),
               "nominal")
})

test_that("R limits and corners", {
  expect_warning(alpha(2L, 0.2, inp(0, 0.8, 0.5)), class = "near_limit")
  w <- tryCatch(alpha(2L, 0.2, inp(0, 0.8, 0.5)), warning = function(w) w)
  expect_match(conditionMessage(w), "near_limit")
  expect_identical(w$input, "tr")
})

test_that("R jump handling", {
  r <- suppressWarnings(alpha_derivs(2L, 0.7, 0.2, 0.1, 190, inp(0, 190, 0.5)))
  expect_false(is.na(r$value$val))
  expect_true(is.na(r$d2))
  expect_match(attr(r, "unavailable")[["d2"]], "^unavailable")
  expect_output(print(attr(r, "unavailable")), "d2")
})
