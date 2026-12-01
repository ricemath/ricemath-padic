# Find a p-adic calculation guide

Find Rust examples for p-adic valuations, digits, arithmetic, Hensel lifting,
square roots, Teichmuller representatives, Iwasawa logarithms, exponentials and Morita gamma.
All quantities are dimensionless; precision counts base-p digits.

## Choose a task

These groups follow [What you can compute](../../README.md#what-you-can-compute).

- [Compute p-adic valuations](compute-p-adic-valuation-of-integer-factorial-binomial.md): Find the exponent of a prime in integers, rationals, factorials and binomial coefficients, or an exact p-adic absolute value.
- [Convert rationals to p-adic digits and back](convert-rational-to-p-adic-digits-and-back.md): Build a p-adic value, read its unit digits and reconstruct a bounded fraction.
- [Track arithmetic precision](p-adic-arithmetic-with-precision-tracking.md): Add, subtract, multiply, divide, invert and raise p-adic values to integer powers.
- [Lift polynomial roots with Hensel's lemma](hensel-lifting-polynomial-roots.md): Find roots modulo a prime and lift simple roots to higher precision.
- [Compute square roots and Teichmuller representatives](p-adic-square-roots-and-teichmuller.md): Test squares in Q_p, construct a chosen root and lift residues to roots of unity.
- [Compute logarithms, exponentials and Morita gamma](p-adic-logarithm-exponential-and-morita-gamma.md): Evaluate the Iwasawa logarithm, exponential and Morita gamma within their domains.

## Which function do I need?

| Question or synonym | Public function | Guide |
|---|---|---|
| How many times does a prime divide an integer or fraction? p-adic order, v_p | `valuation`, `rational_valuation` | [Valuations](compute-p-adic-valuation-of-integer-factorial-binomial.md) |
| What is the valuation of n! or a binomial coefficient? Legendre's formula | `factorial_valuation`, `binomial_valuation` | [Valuations](compute-p-adic-valuation-of-integer-factorial-binomial.md) |
| What is the p-adic norm or absolute value? | `padic_abs` | [Valuations](compute-p-adic-valuation-of-integer-factorial-binomial.md) |
| How do I expand an integer or fraction in base p? | `from_integer`, `from_rational`, `digits` | [Conversions and digits](convert-rational-to-p-adic-digits-and-back.md) |
| How do I rebuild digits or recover a rational? Rational reconstruction | `from_digits`, `to_rational` | [Conversions and digits](convert-rational-to-p-adic-digits-and-back.md) |
| How do I add, subtract, negate, multiply, divide, invert or take an integer power? | `add`, `sub`, `neg`, `mul`, `div`, `inverse`, `pow` | [Arithmetic and precision](p-adic-arithmetic-with-precision-tracking.md) |
| How do I solve a polynomial congruence or lift a simple root? Newton, Hensel | `roots_mod_p`, `hensel_lift`, `simple_roots` | [Polynomial roots](hensel-lifting-polynomial-roots.md) |
| Is this a quadratic residue or a square in Q_p? How do I take a square root? Tonelli-Shanks | `is_square`, `sqrt` | [Square roots](p-adic-square-roots-and-teichmuller.md) |
| How do I lift a residue to a root of unity? Teichmuller lift, omega | `teichmuller` | [Teichmuller representatives](p-adic-square-roots-and-teichmuller.md) |
| How do I take a p-adic logarithm or exponential? Iwasawa branch | `log`, `exp` | [Logarithm and exponential](p-adic-logarithm-exponential-and-morita-gamma.md) |
| How do I evaluate Gamma_p on Z_p? Morita's p-adic gamma | `morita_gamma` | [Morita gamma](p-adic-logarithm-exponential-and-morita-gamma.md) |

## Check domains and validation

Each task page lists inputs, errors and precision rules. See also the
[function index](../../README.md#function-index), [precision model](../../PLAN.md#design-points)
and [validation report](../validation-report.json). Every README task group has a page.
