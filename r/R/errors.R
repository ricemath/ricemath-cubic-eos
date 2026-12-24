# Turn the integer that a failed call returns into an R error that a program can catch.
.rm_result <- function(x, output = "") {
  if (is.integer(x)) {
    code <- bitwAnd(x, 255L)
    # The measured path adds the kinds 7 to 9 (bad_std_dev, bad_correlation, unavailable).
    kind <- if (code >= 7L && code <= 9L) {
      c("bad_std_dev", "bad_correlation", "unavailable")[code - 6L]
    } else {
      error_kind_name(code)
    }
    field <- attr(x, "field")
    reason <- attr(x, "reason")
    if (!nzchar(field)) {
      field <- output
    }
    text <- paste0(
      "cubiceos: ", kind, " (status ", x, ")",
      if (nzchar(field)) paste0(", argument '", field, "'") else "",
      if (nzchar(reason)) paste0(": ", reason) else ""
    )
    stop(structure(
      class = c("cubiceos_error", "error", "condition"),
      list(message = text, call = sys.call(-1L), status = as.integer(x),
           kind = kind, field = field, reason = reason)
    ))
  }
  x
}

# The names of the six error kinds of the C library.
error_kind_name <- function(code) {
  kinds <- c("ok", "invalid_input", "no_value", "no_convergence", "null_pointer", "panic",
             "unknown_error")
  code <- as.integer(code)
  if (length(code) != 1L || is.na(code) || code < 0L || code > 6L) {
    return("unknown_error")
  }
  kinds[code + 1L]
}

# The kind (1 to 6) that a status holds.
error_kind <- function(code) {
  bitwAnd(as.integer(code), 255L)
}
