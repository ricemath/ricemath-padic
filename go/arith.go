package padic

import "math"

func samePrime(a, b *Padic) error {
	if a.Prime() != b.Prime() {
		return &InvalidInputError{Name: "b", Reason: "must have the same prime as a"}
	}
	return nil
}

func arithModulus(p uint64, r uint32) (uint64, error) {
	m, ok := primePower(p, r)
	if !ok {
		return 0, &NoValueError{Reason: "precision exceeds the modulus bound"}
	}
	return m, nil
}

func arithValuation(v int64) (int64, error) {
	if v < -int64(maxValuation) || v > int64(maxValuation) {
		return 0, &NoValueError{Reason: "the valuation is outside +-MAX_VALUATION"}
	}
	return v, nil
}

// Add computes a+b at min(v_a+r_a,v_b+r_b) base-p digits of absolute
// precision. Units are aligned at min(v_a,v_b) and added modulo p^r.
// InvalidInputError names b for different primes; NoValueError bounds valuation.
func Add(a, b *Padic) (Padic, error) {
	if err := samePrime(a, b); err != nil {
		return Padic{}, err
	}
	absolute := min(a.AbsolutePrecision(), b.AbsolutePrecision())
	w := min(a.Valuation(), b.Valuation())
	if w >= absolute {
		return normalized(a.Prime(), int64(absolute), 0, 0)
	}
	// A-w is at most the larger relative precision, hence at most 62.
	r := uint32((int64(absolute) - int64(w)) & 63)
	m, err := arithModulus(a.Prime(), r)
	if err != nil {
		return Padic{}, err
	}
	sum := uint64(0)
	for _, x := range []*Padic{a, b} {
		if !x.IsZero() && x.Valuation() < absolute {
			// Included operands have 0 <= v-w < A-w <= 62.
			shift := uint64((int64(x.Valuation()) - int64(w)) & 63)
			sum = (sum + mulMod(x.Unit(), powMod(a.Prime(), shift, m), m)) % m
		}
	}
	return normalized(a.Prime(), int64(w), sum, r)
}

// Sub computes a-b as Add(a,Neg(b)), keeping the smaller absolute precision
// in base-p digits; units are residues modulo p^r.
// InvalidInputError names b for different primes; NoValueError bounds valuation.
func Sub(a, b *Padic) (Padic, error) {
	if err := samePrime(a, b); err != nil {
		return Padic{}, err
	}
	negative := Neg(b)
	return Add(a, &negative)
}

// Neg computes -x by replacing unit u with p^r-u at the same valuation and
// relative precision in base-p digits. Zero stays unchanged; it cannot fail.
func Neg(x *Padic) Padic {
	if x.IsZero() {
		return *x
	}
	m, ok := primePower(x.Prime(), x.Precision())
	if !ok {
		m = 1
	}
	y, err := normalized(x.Prime(), int64(x.Valuation()), m-x.Unit(), x.Precision())
	if err != nil {
		return *x
	}
	return y
}

// Mul computes a*b with valuation v_a+v_b and unit u_a*u_b modulo p^r,
// where r is the smaller relative precision in base-p digits. A zero gives
// O(p^(v_a+v_b)). InvalidInputError names b for different primes;
// NoValueError reports a valuation outside the bound.
func Mul(a, b *Padic) (Padic, error) {
	if err := samePrime(a, b); err != nil {
		return Padic{}, err
	}
	v, err := arithValuation(int64(a.Valuation()) + int64(b.Valuation()))
	if err != nil {
		return Padic{}, err
	}
	if a.IsZero() || b.IsZero() {
		return normalized(a.Prime(), v, 0, 0)
	}
	r := min(a.Precision(), b.Precision())
	m, err := arithModulus(a.Prime(), r)
	if err != nil {
		return Padic{}, err
	}
	return normalized(a.Prime(), v, mulMod(a.Unit(), b.Unit(), m), r)
}

// Div computes a/b with valuation v_a-v_b and unit u_a/u_b modulo p^r,
// keeping the smaller relative precision in base-p digits. A zero numerator
// gives O(p^(v_a-v_b)). InvalidInputError names b for different primes;
// NoValueError reports a zero divisor, missing unit inverse, or valuation bound.
func Div(a, b *Padic) (Padic, error) {
	if err := samePrime(a, b); err != nil {
		return Padic{}, err
	}
	if b.IsZero() {
		return Padic{}, &NoValueError{Reason: "division by zero"}
	}
	v, err := arithValuation(int64(a.Valuation()) - int64(b.Valuation()))
	if err != nil {
		return Padic{}, err
	}
	if a.IsZero() {
		return normalized(a.Prime(), v, 0, 0)
	}
	r := min(a.Precision(), b.Precision())
	m, err := arithModulus(a.Prime(), r)
	if err != nil {
		return Padic{}, err
	}
	unit, ok := invMod(b.Unit(), m)
	if !ok {
		return Padic{}, &NoValueError{Reason: "unit has no inverse"}
	}
	return normalized(a.Prime(), v, mulMod(a.Unit(), unit, m), r)
}

// Inverse computes 1/x with valuation -v and unit u^(-1) modulo p^r,
// preserving relative precision in base-p digits. NoValueError reports zero
// or a missing unit inverse.
func Inverse(x *Padic) (Padic, error) {
	if x.IsZero() {
		return Padic{}, &NoValueError{Reason: "inverse of zero"}
	}
	m, err := arithModulus(x.Prime(), x.Precision())
	if err != nil {
		return Padic{}, err
	}
	unit, ok := invMod(x.Unit(), m)
	if !ok {
		return Padic{}, &NoValueError{Reason: "unit has no inverse"}
	}
	return normalized(x.Prime(), -int64(x.Valuation()), unit, x.Precision())
}

// powerValuation bounds e*v before multiplying, including e=MinInt64.
func powerValuation(v int32, e int64) (int64, error) {
	if v == 0 {
		return 0, nil
	}
	magnitude := int64(v)
	if magnitude < 0 {
		magnitude = -magnitude
	}
	limit := int64(maxValuation) / magnitude
	if e < -limit || e > limit {
		return 0, &NoValueError{Reason: "the valuation is outside +-MAX_VALUATION"}
	}
	return arithValuation(e * int64(v))
}

// Pow computes x^e with valuation e*v and unit u^e modulo p^r, preserving
// relative precision in base-p digits. Negative exponents invert the unit;
// zero with e>0 gives O(p^(e*v)). NoValueError reports zero with e<=0,
// an out-of-bounds valuation, or a missing unit inverse.
func Pow(x *Padic, e int64) (Padic, error) {
	if x.IsZero() && e <= 0 {
		return Padic{}, &NoValueError{Reason: "zero requires a positive exponent"}
	}
	v, err := powerValuation(x.Valuation(), e)
	if err != nil {
		return Padic{}, err
	}
	if x.IsZero() {
		return normalized(x.Prime(), v, 0, 0)
	}
	m, err := arithModulus(x.Prime(), x.Precision())
	if err != nil {
		return Padic{}, err
	}
	unit := x.Unit()
	exponent := uint64(e & math.MaxInt64)
	if e < 0 {
		var ok bool
		unit, ok = invMod(unit, m)
		if !ok {
			return Padic{}, &NoValueError{Reason: "unit has no inverse"}
		}
		exponent = uint64((^e)&math.MaxInt64) + 1
	}
	return normalized(x.Prime(), v, powMod(unit, exponent, m), x.Precision())
}
