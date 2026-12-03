package padic

func seriesSplit(p, k uint64) (uint32, uint64) {
	v := uint32(0)
	for k != 0 && k%p == 0 {
		k /= p
		v++
	}
	return v, k
}

// Series denominators have all p factors removed; validated root indices are coprime to p.

// series sums log(1+t) or exp(t), removing p factors before inverting denominators.
func series(p, u uint64, v, r uint32, exponential bool) uint64 {
	m, _ := primePower(p, r)
	power, denominator, sum, valuation := uint64(1), uint64(1), uint64(0), uint32(0)
	if exponential {
		sum = 1
	}
	for k := uint32(1); k <= 2*r+70; k++ {
		power = mulMod(power, u, m)
		w, d := seriesSplit(p, uint64(k))
		if exponential {
			denominator = mulMod(denominator, d, m)
			valuation += w
		} else {
			denominator, valuation = d, w
		}
		exponent := int64(k)*int64(v) - int64(valuation)
		if exponent < int64(r) {
			inv, _ := invMod(denominator, m)
			scale, _ := primePower(p, uint32(exponent&63))
			term := mulMod(mulMod(power, inv, m), scale, m)
			if !exponential && k%2 == 0 {
				term = m - term
			}
			sum = (sum + term) % m
		}
	}
	return sum
}

// Log returns log(p^v*u)=log(u/omega(u)), with r absolute base-p digits. NoValueError reports zero.
func Log(x *Padic) (Padic, error) {
	if x.IsZero() {
		return Padic{}, &NoValueError{Reason: "the logarithm of zero is not defined"}
	}
	principal, _ := PrincipalUnit(x)
	v, u := seriesSplit(x.p, principal.unit-1)
	return normalized(x.p, 0, series(x.p, u, v, x.prec, false), x.prec)
}

// Exp returns sum x^k/k!, with min(A,top) base-p digits, p^top<=2^62. NoValueError reports v<1 (odd p) or v<2 (p=2).
func Exp(x *Padic) (Padic, error) {
	lowest := int32(1)
	if x.p == 2 {
		lowest = 2
	}
	if x.val < lowest {
		return Padic{}, &NoValueError{Reason: "the input is outside the exponential convergence disc"}
	}
	b := cappedPrecision(x, maxModulus)
	return normalized(x.p, 0, series(x.p, x.unit, uint32(x.val&0x7fffffff), b, true), b)
}

// PrincipalUnit returns u/omega(u) at odd p, or the sign of u congruent to 1 mod 4 at 2, retaining r relative base-p digits. NoValueError reports zero.
func PrincipalUnit(x *Padic) (Padic, error) {
	if x.IsZero() {
		return Padic{}, &NoValueError{Reason: "zero has no principal unit"}
	}
	p, r, u := x.Prime(), x.Precision(), x.Unit()
	m, _ := primePower(p, r)
	value := u
	if p == 2 {
		if r != 1 && u%4 != 1 {
			value = m - u
		}
	} else {
		w, _ := Teichmuller(p, u%p, r)
		inv, _ := invMod(w.Unit(), m)
		value = mulMod(u, inv, m)
	}
	return normalized(p, 0, value, r)
}

func checkPrincipal(x *Padic) error {
	divisor := x.Prime()
	if divisor == 2 {
		divisor = 4
	}
	if x.IsZero() || x.Valuation() != 0 || x.Unit()%divisor != 1 {
		return &NoValueError{Reason: "x must be a principal unit"}
	}
	return nil
}

// UnitPower returns x^a for a principal unit, with B=min(r_x,A_a+v_p(u-1)) relative base-p digits. NoValueError checks the principal base first, then integral a; InvalidInputError named a reports differing primes before integrality.
func UnitPower(x, a *Padic) (Padic, error) {
	if err := checkPrincipal(x); err != nil {
		return Padic{}, err
	}
	if a.Prime() != x.Prime() {
		return Padic{}, &InvalidInputError{Name: "a", Reason: "must have the same prime as x"}
	}
	if a.Valuation() < 0 {
		return Padic{}, &NoValueError{Reason: "a must be integral"}
	}
	p := x.Prime()
	s := x.Precision()
	if x.Unit() != 1 {
		s, _ = seriesSplit(p, x.Unit()-1)
	}
	b := uint32(min(int64(x.Precision()), int64(a.AbsolutePrecision())+int64(s)) & 63)
	m, _ := primePower(p, b)
	exponent := integralResidue(*a, b)
	return normalized(p, 0, powMod(x.Unit(), exponent, m), b)
}

// PrincipalRoot returns x^(n^-1 mod p^r), a principal unit with r base-p digits. NoValueError checks the principal base first; InvalidInputError named n requires a positive index coprime to p.
func PrincipalRoot(x *Padic, n uint64) (Padic, error) {
	if err := checkPrincipal(x); err != nil {
		return Padic{}, err
	}
	if n == 0 || n%x.Prime() == 0 {
		return Padic{}, &InvalidInputError{Name: "n", Reason: "must be positive and coprime to p"}
	}
	m, _ := primePower(x.Prime(), x.Precision())
	inv, _ := invMod(n, m)
	return normalized(x.Prime(), 0, powMod(x.Unit(), inv, m), x.Precision())
}

// NthRootCount returns gcd(n,p-1), a dimensionless count of roots of unity. InvalidInputError checks prime p<=2^20, then positive n coprime to p.
func NthRootCount(p, n uint64) (uint64, error) {
	if err := checkPrime("p", p); err != nil {
		return 0, err
	}
	if p > 1<<20 {
		return 0, &InvalidInputError{Name: "p", Reason: "must be at most 2^20"}
	}
	if n == 0 || n%p == 0 {
		return 0, &InvalidInputError{Name: "n", Reason: "must be positive and coprime to p"}
	}
	a, b := n, p-1
	for b != 0 {
		a, b = b, a%b
	}
	return a, nil
}

// IsNthPower tests n|v and u^((p-1)/gcd(n,p-1))=1 mod p, a dimensionless predicate. NoValueError checks zero first; InvalidInputError checks p then n.
func IsNthPower(x *Padic, n uint64) (bool, error) {
	if x.IsZero() {
		return false, &NoValueError{Reason: "zero has no nonzero root"}
	}
	g, err := NthRootCount(x.Prime(), n)
	if err != nil {
		return false, err
	}
	v := int64(x.Valuation())
	if v < 0 {
		v = -v
	}
	return uint64(v&0x7fffffff)%n == 0 && powMod(x.Unit()%x.Prime(), (x.Prime()-1)/g, x.Prime()) == 1, nil
}

// NthRoot returns an n-th root p^(v/n)*u retaining r relative base-p digits, choosing the smallest odd-prime root residue and retaining binary sign. NoValueError reports zero or a non-power; InvalidInputError checks p then n.
func NthRoot(x *Padic, n uint64) (Padic, error) {
	ok, err := IsNthPower(x, n)
	if err != nil {
		return Padic{}, err
	}
	if !ok {
		return Padic{}, &NoValueError{Reason: "x is not an n-th power"}
	}
	p, r := x.Prime(), x.Precision()
	m, _ := primePower(p, r)
	principal, _ := PrincipalUnit(x)
	torsion := uint64(1)
	if p == 2 {
		if r != 1 && x.Unit()%4 != 1 {
			torsion = m - 1
		}
	} else {
		b := uint64(1)
		for b < p && powMod(b, n, p) != x.Unit()%p {
			b++
		}
		if b == p {
			return Padic{}, &NoValueError{Reason: "no root residue exists"}
		}
		w, _ := Teichmuller(p, b, r)
		torsion = w.Unit()
	}
	root, _ := PrincipalRoot(&principal, n)
	v := int64(x.Valuation())
	if n > uint64(maxValuation) {
		v = 0
	} else {
		v /= int64(n)
	}
	return normalized(p, v, mulMod(torsion, root.Unit(), m), r)
}

// cappedPrecision requires positive absolute precision.
func cappedPrecision(x *Padic, limit uint64) uint32 {
	top, power := uint32(0), uint64(1)
	for power <= limit/x.Prime() {
		power *= x.Prime()
		top++
	}
	return min(uint32(x.AbsolutePrecision()&0x7fffffff), top)
}

// integralResidue requires an integral input, and avoids forming p^v when v >= digits.
func integralResidue(x Padic, digits uint32) uint64 {
	if x.IsZero() || int64(x.Valuation()) >= int64(digits) {
		return 0
	}
	m, _ := primePower(x.Prime(), digits)
	scale, _ := primePower(x.Prime(), uint32(x.Valuation()&0x7fffffff))
	return mulMod(x.Unit(), scale, m)
}
