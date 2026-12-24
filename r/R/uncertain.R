# Measured scalar inputs. The generated functions call .rm_uncertain only when a scalar argument
# is an object or a list; a plain call never reaches this file.
#
# A measured value is an S3 object of class "uncertain". Its accessors are `x$nominal` and
# `x$std_dev`; an optional function `x$covariance(other)` gives the covariance with another
# measured value. The result is built with the caller's operators only:
# value + sum(gradient * (input - nominal)).

.rm_is_measured <- function(x) {
  is.object(x) && inherits(x, "uncertain")
}

# Does a component list hold an object or a list in tc, pc or omega?
.rm_comp_special <- function(comp) {
  is.list(comp) && (
    is.object(comp[["tc"]]) || is.list(comp[["tc"]]) ||
      is.object(comp[["pc"]]) || is.list(comp[["pc"]]) ||
      is.object(comp[["omega"]]) || is.list(comp[["omega"]])
  )
}

.rm_type_error <- function(text) {
  stop(structure(
    class = c("cubiceos_type_error", "error", "condition"),
    list(message = text, call = NULL)
  ))
}

.rm_number <- function(x, name, what) {
  if (!(is.numeric(x) || is.logical(x)) || length(x) != 1L) {
    .rm_type_error(paste0(name, ": ", what, " is not a number"))
  }
  as.numeric(x)
}

# The C call: one place for a test double to observe the arguments.
.rm_call <- function(name, exact, value, std, corr, nout) {
  .Call(C_rm_r_propagate, name, exact, value, std, corr, nout)
}

.rm_note_text <- function(note) {
  .Call(C_rm_r_note_text, as.integer(note))
}

# The covariance matrix as correlations (row-major), or NULL when no input has covariance.
.rm_correlation <- function(inputs, measured, std) {
  n <- length(inputs)
  has_cov <- vapply(seq_len(n), function(i) {
    measured[i] && is.function(inputs[[i]]$covariance)
  }, logical(1L))
  if (!any(has_cov)) {
    return(NULL)
  }
  corr <- matrix(0, n, n)
  diag(corr) <- 1
  for (i in seq_len(n)) {
    for (j in seq_len(n)) {
      if (i == j || !has_cov[i] || !measured[j] || !(std[i] > 0 && std[j] > 0)) {
        next
      }
      cov <- .rm_number(inputs[[i]]$covariance(inputs[[j]]), names(inputs)[i], "covariance")
      corr[i, j] <- cov / (std[i] * std[j])
    }
  }
  as.numeric(t(corr))
}

.rm_warn_near_limit <- function(name, field) {
  warning(structure(
    class = c("near_limit", "cubiceos_near_limit", "warning", "condition"),
    list(
      message = paste0("near_limit: ", name, ": input ", field, " is near a limit or corner"),
      call = NULL, input = field, fn = name
    )
  ))
}

# Returns NULL when no argument is measured (the plain path then runs), else list(result).
.rm_uncertain <- function(name, exact, reals, outputs, comp = NULL) {
  inputs <- reals
  if (!is.null(comp)) {
    inputs <- c(list(tc = comp[["tc"]], pc = comp[["pc"]], omega = comp[["omega"]]), reals)
  }
  measured <- vapply(inputs, .rm_is_measured, logical(1L))
  for (field in names(inputs)) {
    x <- inputs[[field]]
    if (is.list(x) && !.rm_is_measured(x) && any(vapply(x, .rm_is_measured, logical(1L)))) {
      .rm_type_error(paste0(field, ": a measured value is not accepted as an array element"))
    }
  }
  if (!any(measured)) {
    return(NULL)
  }
  n <- length(inputs)
  nominal <- numeric(n)
  std <- numeric(n)
  for (i in seq_len(n)) {
    field <- names(inputs)[i]
    if (measured[i]) {
      nominal[i] <- .rm_number(inputs[[i]]$nominal, field, "nominal")
      std[i] <- .rm_number(inputs[[i]]$std_dev, field, "std_dev")
      if (!is.finite(std[i]) || std[i] < 0) {
        stop(structure(
          class = c("cubiceos_error", "error", "condition"),
          list(message = paste0(field, ": std_dev must be finite and not negative"),
               call = NULL, status = 7L, kind = "bad_std_dev", field = "std_dev",
               reason = "std_dev must be finite and not negative")
        ))
      }
    } else {
      nominal[i] <- .rm_number(inputs[[i]], field, "value")
    }
  }
  corr <- .rm_correlation(inputs, measured, std)
  m <- length(outputs)
  out <- .rm_call(name, as.numeric(unlist(exact)), nominal, std, corr, m)
  .rm_result(out, paste(outputs, collapse = ", "))
  list(.rm_build(name, exact, outputs, inputs, measured, nominal, out))
}

.rm_build <- function(name, exact, outputs, inputs, measured, nominal, out) {
  n <- length(inputs)
  m <- length(outputs)
  count <- m
  if (name == "z_roots") {
    count <- length(z_roots(exact[[1L]], nominal[1L], nominal[2L]))
  }
  results <- list()
  unavailable <- character(0)
  for (k in seq_len(m)) {
    note <- out[[3L]][k]
    kind <- bitwAnd(note, 255L)
    position <- bitwShiftR(note, 8L) - 1L
    if (k > count) {
      next
    }
    if (kind == 2L) {
      unavailable[outputs[k]] <- .rm_note_text(note)
      results[[length(results) + 1L]] <- NA_real_
      next
    }
    if (kind == 1L) {
      field <- if (position >= 0L && position < n) names(inputs)[position + 1L] else "input"
      .rm_warn_near_limit(name, field)
    }
    total <- NULL
    for (i in which(measured)) {
      term <- out[[2L]][(k - 1L) * n + i] * (inputs[[i]] - nominal[i])
      total <- if (is.null(total)) term else total + term
    }
    results[[length(results) + 1L]] <- out[[1L]][k] + total
  }
  if (m == 1L) {
    return(results[[1L]])
  }
  names(results) <- if (name == "z_roots") NULL else outputs
  attr(results, "unavailable") <- unavailable
  results
}
