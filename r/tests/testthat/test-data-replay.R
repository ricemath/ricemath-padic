# Replay of the reference files tests/data/*.tsv (read in place) through R, by exact equality.
dir <- Sys.getenv("RICEMATH_PADIC_DATA", "../../../tests/data")
read_tsv <- function(name, header) {
  read.delim(file.path(dir, paste0(name, ".tsv")), header = header, comment.char = "#",
             colClasses = "character", quote = "", stringsAsFactors = FALSE)
}
to_value <- function(s, p) {
  q <- p
  if (grepl("@", s, fixed = TRUE)) {
    parts <- strsplit(s, "@", fixed = TRUE)[[1]]
    s <- parts[1]
    q <- parts[2]
  }
  f <- strsplit(s, ":", fixed = TRUE)[[1]]
  c(q, f[1], f[2], f[3])
}
fmt_value <- function(v) paste(v[2], v[3], v[4], sep = ":")
values <- function(s, p) if (s %in% c("-", "")) list() else lapply(strsplit(s, ";", fixed = TRUE)[[1]], to_value, p = p)
nums <- function(s) if (s %in% c("-", "")) character(0) else strsplit(s, ";", fixed = TRUE)[[1]]
rep_int <- function(v) {
  # the integer unit * p^val in exact decimal text (limbs of 4 digits, multiplied by p each time)
  p <- as.numeric(v[1])
  limbs <- as.numeric(rev(strsplit(gsub("(?<=.)(?=(.{4})+$)", " ", v[3], perl = TRUE), " ")[[1]]))
  for (k in seq_len(as.numeric(v[2]))) {
    carry <- 0
    for (i in seq_along(limbs)) {
      t <- limbs[i] * p + carry
      limbs[i] <- t %% 10000
      carry <- floor(t / 10000)
    }
    while (carry > 0) { limbs <- c(limbs, carry %% 10000); carry <- floor(carry / 10000) }
  }
  top <- length(limbs)
  paste0(sprintf("%.0f", limbs[top]), paste(sprintf("%04.0f", rev(limbs[-top])), collapse = ""))
}
bool_text <- function(b) if (b) "true" else "false"

# Run one row; return a mismatch text or NULL. `run` gives the text of the result.
check_row <- function(label, err, want, run) {
  res <- tryCatch(list(ok = run()), error = function(e) list(err = conditionMessage(e)))
  if (err == "-") {
    if (!is.null(res$err)) return(paste(label, res$err))
    if (res$ok != want) return(paste(label, res$ok, "want", want))
  } else {
    kind <- if (err == "NoValue") "no_value" else "invalid_input"
    if (is.null(res$err) || !grepl(kind, res$err, fixed = TRUE)) return(paste(label, "no error", err))
  }
  NULL
}
run_rows <- function(d, f, min_rows) {
  bad <- character(0)
  done <- 0L
  for (i in seq_len(nrow(d))) {
    r <- f(d[i, ])
    if (is.null(r)) next  # a row about the size of a caller buffer: R sizes its buffers itself
    done <- done + 1L
    if (!identical(r, FALSE)) bad <- c(bad, r)
  }
  expect_gt(done, min_rows)
  expect_equal(bad[seq_len(min(10, length(bad)))], character(0))
}
wrap <- function(d, label, err, want, run) {
  if (grepl("^InvalidInput:out", err)) return(NULL)
  m <- check_row(paste(label, d[[2]]), err, want, run)
  if (is.null(m)) FALSE else m
}

test_that("factorial_unit, factorial_padic, binomial_padic agree with factorial.tsv", {
  d <- read_tsv("factorial", TRUE)
  run_rows(d, function(r) {
    fn <- r[[1]]
    wrap(r, fn, r[[6]], r[[7]], function() {
      switch(fn,
        factorial_unit = fmt_value(padic_factorial_unit(r[[2]], r[[3]], r[[5]])),
        factorial_padic = fmt_value(padic_factorial_padic(r[[2]], r[[3]], r[[5]])),
        binomial_padic = fmt_value(padic_binomial_padic(r[[2]], r[[3]], r[[4]], r[[5]])))
    })
  }, 400)
})

test_that("hensel_lift_general agrees with general_hensel.tsv", {
  d <- read_tsv("general_hensel", FALSE)
  run_rows(d, function(r) {
    wrap(r, "hensel_lift_general", r[[8]], r[[9]], function() {
      rep_int(padic_hensel_lift_general(r[[3]], nums(r[[4]]), r[[5]], r[[6]], r[[7]]))
    })
  }, 250)
})

test_that("hilbert_symbol and square_class agree with hilbert.tsv", {
  d <- read_tsv("hilbert", TRUE)
  run_rows(d, function(r) {
    a <- values(r[[4]], r[[3]])
    wrap(r, r[[1]], r[[5]], r[[6]], function() {
      if (r[[1]] == "hilbert_symbol") as.character(padic_hilbert_symbol(a[[1]], a[[2]]))
      else padic_square_class(a[[1]])
    })
  }, 300)
})

test_that("form_discriminant, hasse_invariant, is_isotropic agree with quadratic_form.tsv", {
  d <- read_tsv("quadratic_form", FALSE)
  run_rows(d, function(r) {
    diag <- values(r[[3]], r[[2]])
    wrap(r, r[[1]], r[[4]], r[[5]], function() {
      switch(r[[1]],
        form_discriminant = padic_form_discriminant(diag),
        hasse_invariant = as.character(padic_hasse_invariant(diag)),
        is_isotropic = bool_text(padic_is_isotropic(diag)))
    })
  }, 60)
})

test_that("nth_root, nth_root_count, is_nth_power agree with nth_root.tsv", {
  d <- read_tsv("nth_root", TRUE)
  run_rows(d, function(r) {
    x <- to_value(r[[4]], r[[3]])
    wrap(r, r[[1]], r[[6]], r[[7]], function() {
      switch(r[[1]],
        nth_root = fmt_value(padic_nth_root(x, r[[5]])),
        nth_root_count = padic_nth_root_count(r[[3]], r[[5]]),
        is_nth_power = as.character(as.integer(padic_is_nth_power(x, r[[5]]))))
    })
  }, 50)
})

test_that("unit_power, principal_unit, principal_root agree with unit_power.tsv", {
  d <- read_tsv("unit_power", TRUE)
  run_rows(d, function(r) {
    x <- to_value(r[[4]], r[[3]])
    wrap(r, r[[1]], r[[6]], r[[7]], function() {
      switch(r[[1]],
        unit_power = fmt_value(padic_unit_power(x, to_value(r[[5]], r[[3]]))),
        principal_unit = fmt_value(padic_principal_unit(x)),
        principal_root = fmt_value(padic_principal_root(x, r[[5]])))
    })
  }, 400)
})

test_that("mahler_coefficients and mahler_values agree with mahler.tsv", {
  d <- read_tsv("mahler", TRUE)
  run_rows(d, function(r) {
    v <- values(r[[5]], r[[3]])
    wrap(r, r[[1]], r[[6]], r[[7]], function() {
      out <- if (r[[1]] == "mahler_coefficients") padic_mahler_coefficients(v) else padic_mahler_values(v)
      if (length(out) == 0) "-" else paste(vapply(out, fmt_value, ""), collapse = ";")
    })
  }, 200)
})

test_that("newton_polygon and root_valuations agree with newton.tsv", {
  d <- read_tsv("newton", FALSE)
  run_rows(d, function(r) {
    wrap(r, r[[1]], r[[6]], r[[7]], function() {
      if (r[[1]] == "newton_polygon") {
        o <- padic_newton_polygon(r[[3]], nums(r[[4]]))
        paste(sprintf("%.0f:%.0f", o$degree, o$valuation), collapse = ";")
      } else {
        o <- padic_root_valuations(r[[3]], nums(r[[4]]))
        paste(sprintf("%.0f:%.0f:%.0f", o$numerator, o$denominator, o$multiplicity), collapse = ";")
      }
    })
  }, 250)
})

test_that("roots_in_zp agrees with roots_in_zp.tsv", {
  d <- read_tsv("roots_in_zp", FALSE)
  run_rows(d, function(r) {
    wrap(r, "roots_in_zp", r[[7]], r[[8]], function() {
      o <- padic_roots_in_zp(r[[3]], nums(r[[4]]), r[[5]])
      if (length(o) == 0) "-" else paste(vapply(o, rep_int, ""), collapse = ";")
    })
  }, 30)
})

test_that("an invalid input gives a library error, not a crash", {
  expect_error(padic_nth_root_count("4", "2"), "invalid_input")
  expect_error(padic_hilbert_symbol(c("2", "0", "1", "4"), c("3", "0", "1", "4")), "invalid_input")
  expect_error(padic_principal_root(c("2", "0", "5", "12"), "2"), "invalid_input")
  expect_error(padic_mahler_values("x"), "invalid_input")
})
