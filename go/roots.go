package padic

import (
	"math/big"
	"math/bits"
)

// Sqrt computes p^(v/2)*sqrt(u), choosing residue <= (p-1)/2 for odd p,
// or 1 mod 4 at 2. Precision counts base-p digits; 2 loses one digit and
// zero O(p^a) gives O(p^ceil(a/2)). NoValueError reports a nonsquare or
// fewer than three binary digits for a nonzero even valuation.
func Sqrt(x *Padic) (Padic, error) {
	p := x.Prime()
	if x.IsZero() {
		a := int64(x.Valuation())
		v := a / 2
		if a > 0 && a%2 != 0 {
			v++
		}
		return normalized(p, v, 0, 0)
	}
	square, err := IsSquare(x)
	if err != nil {
		return Padic{}, err
	}
	if !square {
		return Padic{}, &NoValueError{Reason: "the value is not a square"}
	}
	r, u, v := x.Precision(), x.Unit(), int64(x.Valuation()/2)
	if p == 2 {
		y := uint64(1)
		for k := uint32(3); k < r; k++ {
			m := uint64(1) << (k + 1)
			if mulMod(y, y, m) != u%m {
				y += uint64(1) << (k - 1)
			}
		}
		return normalized(p, v, y, r-1)
	}
	y := tonelli(u%p, p)
	m, ok := primePower(p, r)
	if !ok {
		return Padic{}, &NoValueError{Reason: "modulus exceeds the limit"}
	}
	for digits := uint32(1); digits < r; digits *= 2 {
		inverse, ok := invMod(y, m)
		if !ok {
			return Padic{}, &NoValueError{Reason: "root is not a unit"}
		}
		y = mulMod((y+mulMod(u, inverse, m))%m, (m+1)/2, m)
	}
	if y%p > (p-1)/2 {
		y = m - y
	}
	return normalized(p, v, y, r)
}

func tonelli(u, p uint64) uint64 {
	s := bits.TrailingZeros64(p - 1)
	q := (p - 1) >> s
	z := leastNonResidue(p)
	c, y, t := powMod(z, q, p), powMod(u, (q+1)/2, p), powMod(u, q, p)
	for t != 1 {
		i, power := 0, t
		for power != 1 {
			power = mulMod(power, power, p)
			i++
		}
		b := powMod(c, uint64(1)<<(s-i-1), p)
		y = mulMod(y, b, p)
		c = mulMod(b, b, p)
		t = mulMod(t, c, p)
		s = i
	}
	return y
}

// IsSquare tests even valuation and a square unit (Euler's criterion for odd
// p, u=1 mod 8 at 2). Zero gives true; precision in base-p digits is unchanged.
// NoValueError reports fewer than three binary digits for a nonzero even valuation.
func IsSquare(x *Padic) (bool, error) {
	if x.IsZero() {
		return true, nil
	}
	if x.Valuation()%2 != 0 {
		return false, nil
	}
	if x.Prime() == 2 {
		if x.Precision() < 3 {
			return false, &NoValueError{Reason: "binary precision must be at least 3"}
		}
		return x.Unit()%8 == 1, nil
	}
	return !isNonResidue(x.Unit(), x.Prime()), nil
}

// Teichmuller computes omega(a)=a mod p by prec-1 iterations t <- t^p mod p^prec.
// Precision counts relative base-p digits; a=0 gives O(p^prec).
// InvalidInputError checks p prime, a<p, then prec>=1 with p^prec<=2^62.
func Teichmuller(p, a uint64, prec uint32) (Padic, error) {
	if err := checkPrime("p", p); err != nil {
		return Padic{}, err
	}
	if a >= p {
		return Padic{}, &InvalidInputError{Name: "a", Reason: "must be below p"}
	}
	m, ok := primePower(p, prec)
	if !ok || prec < 1 {
		return Padic{}, &InvalidInputError{Name: "prec", Reason: "must be at least 1 with p^prec <= 2^62"}
	}
	t := a
	for i := uint32(1); i < prec; i++ {
		t = powMod(t, p, m)
	}
	return normalized(p, 0, t, prec)
}

func leastNonResidue(p uint64) uint64 {
	n := uint64(2)
	for powMod(n, (p-1)/2, p) != p-1 {
		n++
	}
	return n
}

func isNonResidue(t, p uint64) bool { return powMod(t%p, (p-1)/2, p) != 1 }

func binaryOmega(t uint64) uint64 {
	if t%8 == 3 || t%8 == 5 {
		return 1
	}
	return 0
}

// HilbertSymbol returns the dimensionless sign (a,b)_p. For a=p^al*u,
// b=p^be*v and odd p it is (-1)^(al*be*(p-1)/2)*(u/p)^be*(v/p)^al.
// At 2 its exponent is eps(u)*eps(v)+al*om(v)+be*om(u), modulo 2,
// with eps(t)=(t-1)/2 and om(t)=(t^2-1)/8. InvalidInputError names b
// for different primes; NoValueError reports zero or fewer than three binary digits.
func HilbertSymbol(a, b *Padic) (int8, error) {
	if err := samePrime(a, b); err != nil {
		return 0, err
	}
	if a.IsZero() || b.IsZero() {
		return 0, &NoValueError{Reason: "the Hilbert symbol of a zero is undefined"}
	}
	al, be := uint64(int64(a.Valuation())&1), uint64(int64(b.Valuation())&1)
	p, u, v := a.Prime(), a.Unit(), b.Unit()
	var sum uint64
	if p == 2 {
		if a.Precision() < 3 || b.Precision() < 3 {
			return 0, &NoValueError{Reason: "binary precision must be at least 3"}
		}
		sum = (u%4)/2*((v%4)/2) + al*binaryOmega(v) + be*binaryOmega(u)
	} else {
		sum = al * be * (((p - 1) / 2) % 2)
		if isNonResidue(u, p) {
			sum += be
		}
		if isNonResidue(v, p) {
			sum += al
		}
	}
	if sum%2 == 1 {
		return -1, nil
	}
	return 1, nil
}

// SquareClass returns a dimensionless integer representative modulo squares:
// 1,n,p,np for odd p (n the least non-residue), or +-1,+-5,+-2,+-10 at 2.
// The returned integer is owned by the caller. NoValueError reports zero or
// fewer than three relative binary digits; input precision is unchanged.
func SquareClass(x *Padic) (*big.Int, error) {
	if x.IsZero() {
		return nil, &NoValueError{Reason: "a zero has no square class"}
	}
	p := x.Prime()
	unitClass := big.NewInt(1)
	if p == 2 {
		if x.Precision() < 3 {
			return nil, &NoValueError{Reason: "binary precision must be at least 3"}
		}
		switch x.Unit() % 8 {
		case 1:
		case 3:
			unitClass.SetInt64(-5)
		case 5:
			unitClass.SetInt64(5)
		default:
			unitClass.SetInt64(-1)
		}
	} else if isNonResidue(x.Unit(), p) {
		unitClass.SetUint64(leastNonResidue(p))
	}
	if x.Valuation()%2 != 0 {
		unitClass.Mul(unitClass, new(big.Int).SetUint64(p))
	}
	return unitClass, nil
}

func checkForm(diag []Padic) (*Padic, error) {
	if len(diag) == 0 || len(diag) > 8 {
		return nil, &InvalidInputError{Name: "diag", Reason: "must contain 1 to 8 entries"}
	}
	first := &diag[0]
	for _, a := range diag {
		if a.Prime() != first.Prime() {
			return nil, &InvalidInputError{Name: "diag", Reason: "entries must have one prime"}
		}
	}
	for _, a := range diag {
		if _, err := SquareClass(&a); err != nil {
			return nil, err
		}
	}
	return first, nil
}

// FormDiscriminant returns SquareClass(product(diag)), a dimensionless integer
// owned by the caller. Products use capped relative base-p precision.
// InvalidInputError names diag for length outside 1..8 or differing primes;
// NoValueError reports zero, insufficient binary precision, or valuation overflow.
func FormDiscriminant(diag []Padic) (*big.Int, error) {
	first, err := checkForm(diag)
	if err != nil {
		return nil, err
	}
	determinant := *first
	for i := 1; i < len(diag); i++ {
		determinant, err = Mul(&determinant, &diag[i])
		if err != nil {
			return nil, err
		}
	}
	return SquareClass(&determinant)
}

// HasseInvariant returns the dimensionless product of HilbertSymbol(diag[i],diag[j])
// for i<j, preserving base-p precision. InvalidInputError names diag for length
// outside 1..8 or differing primes; NoValueError reports zero or insufficient binary precision.
func HasseInvariant(diag []Padic) (int8, error) {
	if _, err := checkForm(diag); err != nil {
		return 0, err
	}
	invariant := int8(1)
	for i := range diag {
		for j := i + 1; j < len(diag); j++ {
			s, err := HilbertSymbol(&diag[i], &diag[j])
			if err != nil {
				return 0, err
			}
			invariant *= s
		}
	}
	return invariant, nil
}

// IsIsotropic tests whether sum(diag[i]*x[i]^2)=0 has a nonzero vector over Q_p.
// Dimensions 1 and >=5 give false and true; 2..4 use determinant class and Hasse
// invariant. Precision counts base-p digits and is unchanged. InvalidInputError
// names diag for length outside 1..8 or differing primes; NoValueError reports
// zero, insufficient binary precision, or determinant valuation overflow.
func IsIsotropic(diag []Padic) (bool, error) {
	first, err := checkForm(diag)
	if err != nil {
		return false, err
	}
	if len(diag) == 1 || len(diag) >= 5 {
		return len(diag) >= 5, nil
	}
	p := first.Prime()
	one, err := NewPadic(p, 0, 1, first.Precision())
	if err != nil {
		return false, err
	}
	minusOne := Neg(&one)
	d, err := FormDiscriminant(diag)
	if err != nil {
		return false, err
	}
	eps, err := HasseInvariant(diag)
	if err != nil {
		return false, err
	}
	switch len(diag) {
	case 2:
		class, err := SquareClass(&minusOne)
		if err != nil {
			return false, err
		}
		return d.Cmp(class) == 0, nil
	case 3:
		minusD, err := FromRational(p, new(big.Int).Neg(d), big.NewInt(1), first.Precision())
		if err != nil {
			return false, err
		}
		symbol, err := HilbertSymbol(&minusOne, &minusD)
		return symbol == eps, err
	default:
		if d.Cmp(big.NewInt(1)) != 0 {
			return true, nil
		}
		symbol, err := HilbertSymbol(&minusOne, &minusOne)
		return eps == symbol, err
	}
}
