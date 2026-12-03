package padic

import "slices"

// MoritaGamma returns Gamma_p(n)=(-1)^n product(j<n, p does not divide j),
// extended to Z_p. The result is a unit with B=min(A,cap) base-p digits,
// p^cap<=2^20; binary B=2 becomes 1. InvalidInputError checks x prime<=2^20
// first; NoValueError reports negative valuation or absolute precision below 1.
func MoritaGamma(x *Padic) (Padic, error) {
	p := x.Prime()
	if p > 1<<20 {
		return Padic{}, &InvalidInputError{Name: "x", Reason: "prime must be at most 2^20"}
	}
	if x.Valuation() < 0 || x.AbsolutePrecision() < 1 {
		return Padic{}, &NoValueError{Reason: "x must be known in Z_p to at least one digit"}
	}
	limit, power := uint32(0), uint64(1)
	for power <= (1<<20)/p {
		power *= p
		limit++
	}
	precision := min(uint32(x.AbsolutePrecision()&0x7fffffff), limit)
	if p == 2 && precision == 2 {
		precision = 1
	}
	m, _ := primePower(p, precision)
	n := uint64(0)
	if !x.IsZero() && int64(x.Valuation()) < int64(precision) {
		scale, _ := primePower(p, uint32(x.Valuation()&0x7fffffff))
		n = mulMod(scale, x.Unit(), m)
	}
	product := uint64(1)
	if n%2 != 0 {
		product = m - 1
	}
	for j := uint64(1); j < n; j++ {
		if j%p != 0 {
			product = mulMod(product, j, m)
		}
	}
	return normalized(p, 0, product, precision)
}

// FactorialUnit returns n!/p^v_p(n!), a unit modulo p^prec with prec base-p
// digits. InvalidInputError checks prime p<=2^20, then positive prec with p^prec<=2^20.
func FactorialUnit(p, n uint64, prec uint32) (Padic, error) {
	if err := checkPrime("p", p); err != nil {
		return Padic{}, err
	}
	if p > 1<<20 {
		return Padic{}, &InvalidInputError{Name: "p", Reason: "must be at most 2^20"}
	}
	m, ok := primePower(p, prec)
	if !ok || prec < 1 || m > 1<<20 {
		return Padic{}, &InvalidInputError{Name: "prec", Reason: "must be positive with p^prec <= 2^20"}
	}
	block := uint64(1)
	if p != 2 || prec == 2 {
		block = m - 1
	}
	unit := uint64(1)
	var remainders [64]uint64
	for i := range remainders {
		if n == 0 {
			break
		}
		remainders[i] = n % m
		unit = mulMod(unit, powMod(block, n/m, m), m)
		n /= p
	}
	slices.Sort(remainders[:])
	j, prefix := uint64(0), uint64(1)
	for _, remainder := range remainders {
		for j < remainder {
			j++
			if j%p != 0 {
				prefix = mulMod(prefix, j, m)
			}
		}
		unit = mulMod(unit, prefix, m)
	}
	return normalized(p, 0, unit, prec)
}

// FactorialPadic returns n! = p^v*u with prec relative base-p digits.
// InvalidInputError checks p then prec as FactorialUnit; NoValueError reports v>2^30.
func FactorialPadic(p, n uint64, prec uint32) (Padic, error) {
	unit, err := FactorialUnit(p, n, prec)
	if err != nil {
		return Padic{}, err
	}
	val, err := FactorialValuation(p, n)
	if err != nil {
		return Padic{}, err
	}
	if val > 1<<30 {
		return Padic{}, &NoValueError{Reason: "factorial valuation exceeds 2^30"}
	}
	return normalized(p, int64(val), unit.Unit(), prec)
}

// BinomialPadic returns C(n,k)=p^v*u with prec relative base-p digits.
// InvalidInputError checks p, prec, then k<=n; NoValueError reports v>2^30
// or a factorial unit without an inverse.
func BinomialPadic(p, n, k uint64, prec uint32) (Padic, error) {
	numerator, err := FactorialUnit(p, n, prec)
	if err != nil {
		return Padic{}, err
	}
	m, _ := primePower(p, prec)
	if k > n {
		return Padic{}, &InvalidInputError{Name: "k", Reason: "must be at most n"}
	}
	val, err := BinomialValuation(p, n, k)
	if err != nil {
		return Padic{}, err
	}
	if val > 1<<30 {
		return Padic{}, &NoValueError{Reason: "binomial valuation exceeds 2^30"}
	}
	a, err := FactorialUnit(p, k, prec)
	if err != nil {
		return Padic{}, err
	}
	b, err := FactorialUnit(p, n-k, prec)
	if err != nil {
		return Padic{}, err
	}
	inv, ok := invMod(mulMod(a.Unit(), b.Unit(), m), m)
	if !ok {
		return Padic{}, &NoValueError{Reason: "factorial unit has no inverse"}
	}
	return normalized(p, int64(val), mulMod(numerator.Unit(), inv, m), prec)
}
