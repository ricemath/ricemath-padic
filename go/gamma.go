package padic

import "slices"

// MoritaGamma returns Gamma_p(n)=(-1)^n product(j<n, p does not divide j), extended to Z_p. The result is a unit with B=min(A,cap) base-p digits, p^cap<=2^20; binary B=2 becomes 1. InvalidInputError checks x prime<=2^20 first; NoValueError reports negative valuation or absolute precision below 1.
func MoritaGamma(x *Padic) (Padic, error) {
	p := x.Prime()
	if p > 1<<20 {
		return Padic{}, &InvalidInputError{Name: "x", Reason: "prime must be at most 2^20"}
	}
	if x.Valuation() < 0 || x.AbsolutePrecision() < 1 {
		return Padic{}, &NoValueError{Reason: "x must be known in Z_p to at least one digit"}
	}
	precision := cappedPrecision(x, 1<<20)
	if p == 2 && precision == 2 {
		precision = 1
	}
	m, _ := primePower(p, precision)
	n := integralResidue(*x, precision)
	product := powMod(m-1, n%2, m)
	for j := uint64(1); j < n; j++ {
		if j%p != 0 {
			product = mulMod(product, j, m)
		}
	}
	return normalized(p, 0, product, precision)
}

// FactorialUnit returns n!/p^v_p(n!), a unit modulo p^prec with prec base-p digits. InvalidInputError checks prime p<=2^20, then positive prec with p^prec<=2^20.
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
	remainders := make([]uint64, 0, 64)
	for ; n > 0; n /= p {
		remainders = append(remainders, n%m)
		unit = mulMod(unit, powMod(block, n/m, m), m)
	}
	slices.Sort(remainders)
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

// FactorialPadic returns n! = p^v*u with prec relative base-p digits. InvalidInputError checks p then prec as FactorialUnit; NoValueError reports v>2^30.
func FactorialPadic(p, n uint64, prec uint32) (Padic, error) {
	unit, err := FactorialUnit(p, n, prec)
	if err != nil {
		return Padic{}, err
	}
	val := legendre(p, n)
	if val > 1<<30 {
		return Padic{}, &NoValueError{Reason: "factorial valuation exceeds 2^30"}
	}
	return normalized(p, int64(val), unit.Unit(), prec)
}

// BinomialPadic returns C(n,k)=p^v*u with prec relative base-p digits. InvalidInputError checks p, prec, then k<=n; NoValueError reports v>2^30 or a factorial unit without an inverse.
func BinomialPadic(p, n, k uint64, prec uint32) (Padic, error) {
	numerator, err := FactorialUnit(p, n, prec)
	if err != nil {
		return Padic{}, err
	}
	m, _ := primePower(p, prec)
	if k > n {
		return Padic{}, &InvalidInputError{Name: "k", Reason: "must be at most n"}
	}
	val := legendre(p, n) - legendre(p, k) - legendre(p, n-k)
	if val > 1<<30 {
		return Padic{}, &NoValueError{Reason: "binomial valuation exceeds 2^30"}
	}
	// The numerator already validated p and prec; every factorial unit is invertible.
	a, err := FactorialUnit(p, k, prec)
	if err != nil {
		return Padic{}, err
	}
	b, err := FactorialUnit(p, n-k, prec)
	if err != nil {
		return Padic{}, err
	}
	inv, _ := invMod(mulMod(a.Unit(), b.Unit(), m), m)
	return normalized(p, int64(val), mulMod(numerator.Unit(), inv, m), prec)
}
