# Replay of the rows of tests/fixtures/exact.tsv (made by the repository's generator) through R.
path <- Sys.getenv("RICEMATH_PADIC_FIXTURES", "../../../tests/fixtures/exact.tsv")
rows <- read.delim(path, comment.char = "#", colClasses = "character", quote = "")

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
split_args <- function(a) if (a %in% c("-", "")) character(0) else strsplit(a, ";", fixed = TRUE)[[1]]
plain <- function(v) ifelse(v == "-", NA, v)

call_row <- function(fn, p, a) {
  v <- function(i) to_value(a[i], p)
  switch(fn,
    valuation = padic_valuation(p, a[1]),
    rational_valuation = padic_rational_valuation(p, a[1], a[2]),
    padic_abs = padic_abs(p, a[1], a[2]),
    factorial_valuation = padic_factorial_valuation(p, a[1]),
    binomial_valuation = padic_binomial_valuation(p, a[1], a[2]),
    from_integer = padic_from_integer(p, a[1], a[2]),
    from_rational = padic_from_rational(p, a[1], a[2], a[3]),
    add = padic_add(v(1), v(2)), sub = padic_sub(v(1), v(2)),
    mul = padic_mul(v(1), v(2)), div = padic_div(v(1), v(2)),
    neg = padic_neg(v(1)), inverse = padic_inverse(v(1)),
    pow = padic_pow(v(1), a[2]),
    digits = padic_digits(v(1)),
    from_digits = padic_from_digits(p, a[1], a[-1]),
    to_rational = padic_to_rational(v(1)),
    roots_mod_p = padic_roots_mod_p(p, a[-1]),
    simple_roots = padic_simple_roots(p, a[-(1:2)], a[1]),
    hensel_lift = padic_hensel_lift(p, a[-(1:2)], a[1], a[2]),
    sqrt = padic_sqrt(v(1)), is_square = padic_is_square(v(1)),
    teichmuller = padic_teichmuller(p, a[1], a[2]),
    log = padic_log(v(1)), exp = padic_exp(v(1)),
    morita_gamma = padic_morita_gamma(v(1)),
    NULL)
}

show <- function(fn, r) {
  if (is.logical(r)) return(as.character(as.integer(r)))
  if (is.list(r)) return(if (length(r) == 0) "-" else paste(vapply(r, fmt_value, ""), collapse = ";"))
  if (fn %in% c("valuation", "rational_valuation", "factorial_valuation", "binomial_valuation"))
    return(as.character(r))
  if (fn %in% c("from_integer", "from_rational", "add", "sub", "mul", "div", "neg", "inverse", "pow",
                "from_digits", "hensel_lift", "sqrt", "teichmuller", "log", "exp", "morita_gamma"))
    return(fmt_value(r))
  if (length(r) == 0) return("-")
  paste(r, collapse = ";")
}

test_that("every replayable fixture row agrees with the C library", {
  done <- 0L
  replayed <- c("valuation", "rational_valuation", "padic_abs", "factorial_valuation",
                "binomial_valuation", "from_integer", "from_rational", "add", "sub", "mul", "div",
                "neg", "inverse", "pow", "digits", "from_digits", "to_rational", "roots_mod_p",
                "simple_roots", "hensel_lift", "sqrt", "is_square", "teichmuller", "log", "exp",
                "morita_gamma")
  bad <- character(0)
  for (i in seq_len(nrow(rows))) {
    fn <- rows$function.[i]
    if (!(fn %in% replayed)) next
    # "out" rows pass a too short C output buffer; R sizes its buffers itself.
    if (rows$error[i] == "InvalidInput:out") next
    p <- rows$p[i]
    a <- split_args(rows$args[i])
    err <- rows$error[i]
    res <- tryCatch(list(ok = call_row(fn, p, a)), error = function(e) list(err = conditionMessage(e)))
    if (err == "-") {
      if (!is.null(res$err)) { bad <- c(bad, paste(fn, rows$case[i], res$err)); next }
      want <- rows$o[i]
      if (fn == "is_square") want <- as.character(as.integer(want))
      if (show(fn, res$ok) != want) bad <- c(bad, paste(fn, rows$case[i], show(fn, res$ok), want))
    } else {
      kind <- if (err == "NoValue") "no_value" else "invalid_input"
      if (is.null(res$err) || !grepl(kind, res$err, fixed = TRUE))
        bad <- c(bad, paste(fn, rows$case[i], "no error", err))
    }
    done <- done + 1L
  }
  expect_gt(done, 1000L)
  expect_equal(bad[seq_len(min(10, length(bad)))], character(0))
})
