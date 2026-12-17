# Replay of the Rust results file. Each line has eight tab-separated fields: R, the type
# (f64 or f32), the function number, the row, the arguments and the results (16 hex digits per
# value, comma-separated, "-" when empty), the status and the name of the argument of an error.

FUNCTION_NAMES <- c(
  "omega_a", "omega_b", "m_factor", "alpha", "pure_a", "pure_da_dt", "pure_b",
  "mixture_params", "mixture_d2a_dt2", "rachford_rice", "phase_compositions",
  "residual_enthalpy", "residual_entropy", "residual_gibbs", "z_roots", "z_phase",
  "pressure", "translated_volume", "ln_phi_shift", "wilson_k", "wilson_ln_k",
  "wilson_pressure", "wilson_bubble_pressure", "wilson_dew_pressure",
  "wilson_bubble_temperature", "wilson_dew_temperature", "wilson_vapor_fraction",
  "wilson_flash", "ln_phi", "tangent_plane_distance", "stability_test",
  "saturation_pressure", "saturation_z", "saturation_temperature", "bubble_pressure",
  "dew_pressure", "pt_flash"
)

# The kinds of the R arguments: F family, I other code, L count only, R real, C component,
# S count then components, M mixture, V vector of the counted length.
ARGUMENT_KINDS <- list(
  omega_a = "F", omega_b = "F", m_factor = "F R", alpha = "F R R", pure_a = "F C R",
  pure_da_dt = "F C R", pure_b = "F C", mixture_params = "M V R", mixture_d2a_dt2 = "M V R",
  rachford_rice = "L V V", phase_compositions = "L V V R", residual_enthalpy = "M V R R R",
  residual_entropy = "M V R R R", residual_gibbs = "M V R R R", z_roots = "F R R",
  z_phase = "F R R I", pressure = "M V R R", translated_volume = "L V V R",
  ln_phi_shift = "R R R", wilson_k = "C R R", wilson_ln_k = "C R R", wilson_pressure = "C R",
  wilson_bubble_pressure = "S V R", wilson_dew_pressure = "S V R",
  wilson_bubble_temperature = "S V R", wilson_dew_temperature = "S V R",
  wilson_vapor_fraction = "S V R R", wilson_flash = "S V R R", ln_phi = "M V R R R",
  tangent_plane_distance = "M V V R R", stability_test = "M V R R",
  saturation_pressure = "F C R", saturation_z = "F C R", saturation_temperature = "F C R",
  bubble_pressure = "M V R", dew_pressure = "M V R", pt_flash = "M V R R"
)

hex_to_double <- function(hex) {
  vapply(hex, function(h) {
    bytes <- as.raw(strtoi(substring(h, seq(1L, 15L, 2L), seq(2L, 16L, 2L)), 16L))
    readBin(bytes, "double", endian = "big")
  }, numeric(1), USE.NAMES = FALSE)
}

double_to_hex <- function(values) {
  vapply(values, function(v) {
    paste(sprintf("%02x", as.integer(writeBin(v, raw(), endian = "big"))), collapse = "")
  }, character(1), USE.NAMES = FALSE)
}

split_hex <- function(text) if (text == "-") character(0) else strsplit(text, ",", fixed = TRUE)[[1]]

read_results <- function(path) {
  text <- readLines(path)
  end <- grep("^END ", text)
  stopifnot(length(end) == 1L, end == length(text))
  rows <- strsplit(text[seq_len(end - 1L)], "\t", fixed = TRUE)
  stopifnot(all(lengths(rows) == 8L), all(vapply(rows, `[`, "", 1L) == "R"))
  list(rows = rows, end = as.integer(substring(text[end], 5L)))
}

build_arguments <- function(name, values) {
  at <- 0L
  size <- 0L
  take <- function() {
    at <<- at + 1L
    stopifnot(at <= length(values))
    values[[at]]
  }
  takes <- function(n) vapply(seq_len(n), function(i) take(), numeric(1))
  comps <- function() {
    size <<- as.integer(take())
    flat <- takes(3L * size)
    list(tc = flat[seq(1L, by = 3L, length.out = size)],
         pc = flat[seq(2L, by = 3L, length.out = size)],
         omega = flat[seq(3L, by = 3L, length.out = size)])
  }
  kinds <- strsplit(ARGUMENT_KINDS[[name]], " ", fixed = TRUE)[[1]]
  args <- list()
  for (kind in kinds) {
    item <- switch(kind,
      F = , I = take(),
      L = {
        size <<- as.integer(take())
        NULL
      },
      R = take(),
      C = list(tc = take(), pc = take(), omega = take()),
      S = comps(),
      M = {
        family <- take()
        parts <- comps()
        parts$family <- family
        parts$kij <- takes(as.integer(take()))
        parts
      },
      V = takes(size)
    )
    if (kind != "L") args[[length(args) + 1L]] <- item
  }
  stopifnot(at == length(values))
  args
}

flatten_result <- function(name, r) {
  switch(name,
    mixture_params = c(r$a, r$b, r$da_dt),
    phase_compositions = c(r$x, r$y),
    z_roots = c(length(r), r),
    wilson_flash = c(r$out, r$x, r$y),
    stability_test = c(r$tm, r$out),
    bubble_pressure = c(r$out, r$y),
    dew_pressure = c(r$out, r$x),
    pt_flash = c(r$phase, r$v, r$z_liquid, r$z_vapor, r$iterations, r$x, r$y),
    wilson_vapor_fraction = r$out,
    r
  )
}

# Replay one row. Give NULL when the row agrees, else a message.
replay_row <- function(row) {
  name <- FUNCTION_NAMES[as.integer(row[[3L]]) + 1L]
  want <- split_hex(row[[6L]])
  status <- as.integer(row[[7L]])
  field <- row[[8L]]
  call <- tryCatch({
    args <- build_arguments(name, hex_to_double(split_hex(row[[5L]])))
    list(value = do.call(getExportedValue("cubiceos", name), args))
  }, cubiceos_error = function(e) list(error = e))
  if (!is.null(call$error)) {
    e <- call$error
    got_status <- e$status
    got_field <- if (nzchar(e$field)) e$field else "-"
    got <- character(0)
  } else {
    got_status <- 0L
    got_field <- "-"
    got <- double_to_hex(as.double(flatten_result(name, call$value)))
    if (name == "z_roots" && length(want) > length(got)) {
      zero <- paste(rep("0", 16L), collapse = "")
      if (all(want[-seq_along(got)] == zero)) want <- want[seq_along(got)]
    }
  }
  same <- bitwAnd(got_status, 255L) == bitwAnd(status, 255L) &&
    (got_status >= 256L) == (status >= 256L) && identical(got, want) && got_field == field
  if (same) NULL else sprintf("%s %s: expected %d/%s/%s, got %d/%s/%s", row[[4L]], name, status,
                              paste(want, collapse = ","), field, got_status,
                              paste(got, collapse = ","), got_field)
}
