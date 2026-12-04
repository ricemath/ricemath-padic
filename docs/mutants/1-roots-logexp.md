Previously uncaught: 39; killed by this row: 8; equivalent: 31.

Locations below use the packet's original line and column numbers, with the function
name identifying the expression if lines move. These counts cover the supplied 39,
not newly generated mutations of later functions. Tests use exact small-modulus
identities, not hand-entered fixtures. Production code is unchanged.

## Non-equivalent survivors and their regression tests

| Location | Mutation | Observable check |
|---|---|---|
| convert split 20:14 | `<` to `>` | Private `split_keeps_the_integer_sign` checks signed units directly because flipping both rational operands hides the changed sign. |
| expansion from_digits 114:27 | `>` to `>=` | `digits_accept_both_valuation_limits` accepts both inclusive valuation limits. |
| logexp log1p 80:30 | `%` to `+` | Private `logarithm_series_returns_a_reduced_residue` checks the returned residue modulo 9. |
| logexp log1p 82:34 | `%` to `+` | Private `logarithm_series_returns_a_reduced_residue` checks the returned residue modulo 16. |
| logexp log 132:15 | `-` to `+` | `binary_logarithm_ignores_sign` checks log(5) modulo 16. |
| roots sqrt 107:19 | `-` to `/` | `odd_square_root_uses_the_small_residue` checks the chosen root of 4 modulo 5. |
| roots tonelli 116:16 | `-` to `/` | Private `tonelli_decomposes_the_even_order` checks both nonzero squares modulo 5. |
| roots hilbert_symbol 283:31 | `%` to `+` | `binary_hilbert_symbol_reduces_large_units_before_multiplying` prevents a large odd product from becoming zero through the checked conversion's fallback. |

## Equivalent mutants

Equivalence here means equal return values and errors for valid callers of these
functions; an extra bounded iteration is not an observable evaluation counter.
The two private log1p residue assertions deliberately distinguish unreduced internal
results even though normalization hides them at the public boundary.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| arith add 114:25 | `&&` to `\|\|` | Extra zero operands contribute zero and extra operands at or above the absolute precision contribute a multiple of the modulus. |
| arith add 114:53 | `<` to `<=` | At equality the shifted contribution is a multiple of the modulus. |
| arith add 117:78 | `%` to `+` | The sum differs by multiples of the modulus, stays below three moduli, and is reduced by `Padic::normalized`. |
| arith mul 229:20 | `\|\|` to `&&` | One zero forces relative precision zero and modulus one, producing the same zero at the summed valuation. |
| arith pow 357:21 | `<` to `<=` | A unit and its inverse both have zeroth power one at the same precision. |
| convert split 20:14 | `<` to `<=` | Both callers bypass this helper for a zero numerator and reject a zero denominator. |
| convert split 20:28 | `%` to `+` | The changed negative residue differs by multiples of the modulus and is reduced by the caller's modular product. |
| expansion to_rational 162:44 | `-` to `/` | Odd moduli give the same bound; for powers of two the only enlarged bound is a power of two, which cannot be an endpoint of a reduced fraction representing an odd unit. |
| expansion to_rational 170:10 | `<` to `<=` | Euclidean denominator coefficients start at one and alternate nonzero signs, so the tested coefficient is never zero. |
| logexp log1p 69:20 | `*` to `+` | The shortened cutoff r+72 still includes every nonzero series term for supported precision. |
| logexp log1p 69:20 | `*` to `/` | The cutoff is at least 70, beyond every nonzero term for supported odd-prime precision or binary principal-unit inputs. |
| logexp log1p 69:24 | `+` to `*` | The longer finite cutoff adds only terms of valuation at least r. |
| logexp log1p 73:21 | `<` to `<=` | A term of valuation exactly r is zero modulo p^r. |
| logexp log 129:24 | `%` to `+` | Selecting the opposite binary sign leaves the logarithm equal because log(-1) is zero and the finite series includes all nonzero terms. |
| logexp log 129:24 | `%` to `/` | Either selected binary sign has the same logarithm to the requested precision. |
| logexp log 129:28 | `==` to `!=` | Swapping the binary sign leaves the logarithm equal to the requested precision. |
| logexp exp 195:24 | `+` to `*` | The omitted index 2B+1 has term valuation at least B on the exponential convergence disc. |
| logexp exp 195:24 | `+` to `-` | Both omitted indices 2B and 2B+1 have term valuation at least B on the exponential convergence disc. |
| logexp exp 201:21 | `<` to `<=` | The additional term is a multiple of p^B and its modulus is supported. |
| roots sqrt 97:27 | `%` to `+` | Tonelli's modular exponentiations reduce the changed argument to the same residue. |
| roots sqrt 102:18 | `<` to `<=` | The extra Newton step starts with a root already correct modulo the final modulus and leaves it unchanged. |
| roots sqrt 104:50 | `%` to `+` | The following modular product reduces the changed sum to the same residue, with intermediate values below three moduli. |
| roots tonelli 118:25 | `-` to `/` | For odd p, floor(p/2) equals (p-1)/2. |
| roots is_square 181:25 | `%` to `+` | Modular exponentiation reduces its base before use. |
| roots is_square 181:49 | `-` to `/` | For odd p, floor(p/2) equals (p-1)/2. |
| roots least_non_residue 230:25 | `-` to `/` | For odd p, floor(p/2) equals (p-1)/2. |
| roots is_non_residue 238:15 | `%` to `+` | Modular exponentiation reduces its base before use. |
| roots is_non_residue 238:23 | `-` to `/` | For odd p, floor(p/2) equals (p-1)/2. |
| roots hilbert_symbol 274:38 | `%` to `+` | Adding two preserves valuation parity and the resulting sum fits u32 because valuations are bounded by 2^30. |
| roots hilbert_symbol 275:38 | `%` to `+` | Adding two preserves valuation parity and the resulting sum fits u32 because valuations are bounded by 2^30. |
| roots hilbert_symbol 288:37 | `-` to `/` | For odd p, floor(p/2) equals (p-1)/2. |

## Timeout audit (all 18 supplied mutations)

A mathematical termination argument for the real algorithm is distinct from an
explicit iteration limit that also stops malformed mutant state. None of the
following while loops has an independent iteration counter or fuel limit.

| Location | Mutation | Does an iteration limit stop it? |
|---|---|---|
| expansion to_rational 167:36 | `*` to `/` | No; Euclidean remainders may stop decreasing and the reconstruction loop has no fuel limit. |
| logexp exp 183:13 | `+=` to `*=` | No; top starts at zero and multiplication keeps it zero forever. |
| roots sqrt 105:16 | `*=` to `/=` | No; digits becomes zero and stays below the requested precision. |
| roots tonelli 118:30 | `/` to `%` | No; the non-residue search has no iteration limit. |
| roots tonelli 118:30 | `/` to `*` | No; the non-residue search has no iteration limit. |
| roots tonelli 118:43 | `-` to `+` | No; the comparison target p+1 cannot be a reduced residue. |
| roots tonelli 118:43 | `-` to `/` | No; the comparison target p cannot be a reduced residue. |
| roots tonelli 119:11 | `+=` to `*=` | No; the search has no fuel limit and multiplication need not visit a non-residue. |
| roots tonelli 131:40 | `-` to `+` | No; neither Tonelli's outer loop nor its inner squaring loop has an iteration limit. |
| roots tonelli 131:40 | `-` to `/` | No; neither Tonelli loop has an iteration limit. |
| roots tonelli 131:44 | `-` to `+` | No; neither Tonelli loop has an iteration limit. |
| roots tonelli 131:44 | `-` to `/` | No; neither Tonelli loop has an iteration limit. |
| roots least_non_residue 230:25 | `-` to `+` | No; the search has no iteration limit. |
| roots least_non_residue 230:30 | `/` to `%` | No; the search has no iteration limit. |
| roots least_non_residue 230:30 | `/` to `*` | No; the search has no iteration limit. |
| roots least_non_residue 230:43 | `-` to `+` | No; the comparison target p+1 cannot be a reduced residue. |
| roots least_non_residue 230:43 | `-` to `/` | No; the comparison target p cannot be a reduced residue. |
| roots least_non_residue 231:11 | `+=` to `*=` | No; multiplication need not visit a non-residue and the search has no fuel limit. |
