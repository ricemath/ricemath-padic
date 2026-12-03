package padic

func seriesSplit(p, k uint64) (uint32, uint64) {
	v := uint32(0)
	for k%p == 0 {
		k /= p
		v++
	}
	return v, k
}

func seriesInverse(u, m uint64) (uint64, error) {
	inverse, ok := invMod(u, m)
	if !ok {
		return 0, &NoValueError{Reason: "the series denominator is not a unit"}
	}
	return inverse, nil
}

func log1p(p, t uint64, r uint32) (uint64, error) {
	if t == 0 {
		return 0, nil
	}
	m, _ := primePower(p, r)
	s, unit := seriesSplit(p, t)
	power, sum := uint64(1), uint64(0)
	for k := uint32(1); k <= 2*r+70; k++ {
		power = mulMod(power, unit, m)
		v, denominator := seriesSplit(p, uint64(k))
		exponent := k*s - v
		if exponent < r {
			inv, err := seriesInverse(denominator, m)
			if err != nil {
				return 0, err
			}
			scale, _ := primePower(p, exponent)
			term := mulMod(mulMod(power, inv, m), scale, m)
			if k%2 == 1 {
				sum = (sum + term) % m
			} else {
				sum = (sum + m - term) % m
			}
		}
	}
	return sum, nil
}

// Log returns the Iwasawa logarithm, log(p)=log(-1)=0, using the unit part
// and the series sum (-1)^(k+1)t^k/k. Its absolute precision is the input
// relative count of base-p digits. NoValueError reports zero or a nonunit denominator.
func Log(x *Padic) (Padic, error) {
	if x.IsZero() {
		return Padic{}, &NoValueError{Reason: "the logarithm of zero is not defined"}
	}
	p, r, u := x.Prime(), x.Precision(), x.Unit()
	m, _ := primePower(p, r)
	w := uint64(1)
	if p == 2 {
		if r != 1 {
			w = u
			if u%4 != 1 {
				w = m - u
			}
		}
	} else {
		w = powMod(u, p-1, m)
	}
	value, err := log1p(p, w-1, r)
	if err != nil {
		return Padic{}, err
	}
	if p != 2 {
		inv, e := seriesInverse(p-1, m)
		if e != nil {
			return Padic{}, e
		}
		value = mulMod(value, inv, m)
	}
	return normalized(p, 0, value, r)
}

// Exp returns sum x^k/k!, a unit with min(A,top) relative base-p digits,
// where p^top<=2^62. NoValueError reports valuation below 1 (odd p) or 2
// (p=2), including a zero whose error exponent is below that bound.
func Exp(x *Padic) (Padic, error) {
	p := x.Prime()
	lowest := int32(1)
	if p == 2 {
		lowest = 2
	}
	if x.Valuation() < lowest {
		return Padic{}, &NoValueError{Reason: "the input is outside the exponential convergence disc"}
	}
	top := uint32(0)
	for {
		if _, ok := primePower(p, top+1); !ok {
			break
		}
		top++
	}
	b := min(uint32(x.AbsolutePrecision()&0x7fffffff), top)
	m, _ := primePower(p, b)
	if x.IsZero() {
		return normalized(p, 0, 1, b)
	}
	power, factorialUnit, sum := uint64(1), uint64(1), uint64(1)
	factorialVal := uint32(0)
	for k := uint32(1); k <= 2*b+1; k++ {
		power = mulMod(power, x.Unit(), m)
		v, u := seriesSplit(p, uint64(k))
		factorialUnit = mulMod(factorialUnit, u, m)
		factorialVal += v
		exponent := int64(k)*int64(x.Valuation()) - int64(factorialVal)
		if exponent < int64(b) {
			inv, err := seriesInverse(factorialUnit, m)
			if err != nil {
				return Padic{}, err
			}
			scale, _ := primePower(p, uint32(exponent&63))
			sum = (sum + mulMod(mulMod(power, inv, m), scale, m)) % m
		}
	}
	return normalized(p, 0, sum, b)
}

// PrincipalUnit returns u/omega(u) at odd p, or the sign of u congruent to
// 1 mod 4 at 2, retaining r relative base-p digits. NoValueError reports zero.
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
		w, err := Teichmuller(p, u%p, r)
		if err != nil {
			return Padic{}, err
		}
		inv, err := seriesInverse(w.Unit(), m)
		if err != nil {
			return Padic{}, err
		}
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

// UnitPower returns x^a for a principal unit, with B=min(r_x,A_a+v_p(u-1))
// relative base-p digits. NoValueError checks the principal base first, then
// integral a; InvalidInputError named a reports differing primes before integrality.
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
	exponent := uint64(0)
	if !a.IsZero() && int64(a.Valuation()) < int64(b) {
		scale, _ := primePower(p, uint32(a.Valuation()&0x7fffffff))
		exponent = mulMod(a.Unit(), scale, m)
	}
	return normalized(p, 0, powMod(x.Unit(), exponent, m), b)
}

// PrincipalRoot returns x^(n^-1 mod p^r), a principal unit with r base-p
// digits. NoValueError checks the principal base first; InvalidInputError
// named n requires a positive index coprime to p.
func PrincipalRoot(x *Padic, n uint64) (Padic, error) {
	if err := checkPrincipal(x); err != nil {
		return Padic{}, err
	}
	if n == 0 || n%x.Prime() == 0 {
		return Padic{}, &InvalidInputError{Name: "n", Reason: "must be positive and coprime to p"}
	}
	m, _ := primePower(x.Prime(), x.Precision())
	inv, err := seriesInverse(n, m)
	if err != nil {
		return Padic{}, err
	}
	return normalized(x.Prime(), 0, powMod(x.Unit(), inv, m), x.Precision())
}

// NthRootCount returns gcd(n,p-1), a dimensionless count of roots of unity.
// InvalidInputError checks prime p<=2^20, then positive n coprime to p.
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

// IsNthPower tests n|v and u^((p-1)/gcd(n,p-1))=1 mod p, a dimensionless
// predicate. NoValueError checks zero first; InvalidInputError checks p then n.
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

// NthRoot returns an n-th root p^(v/n)*u retaining r relative base-p digits,
// choosing the smallest odd-prime root residue and retaining binary sign.
// NoValueError reports zero or a non-power; InvalidInputError checks p then n.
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
	principal, err := PrincipalUnit(x)
	if err != nil {
		return Padic{}, err
	}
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
		w, e := Teichmuller(p, b, r)
		if e != nil {
			return Padic{}, e
		}
		torsion = w.Unit()
	}
	root, err := PrincipalRoot(&principal, n)
	if err != nil {
		return Padic{}, err
	}
	v := int64(x.Valuation())
	if n > uint64(maxValuation) {
		v = 0
	} else {
		v /= int64(n)
	}
	return normalized(p, v, mulMod(torsion, root.Unit(), m), r)
}
