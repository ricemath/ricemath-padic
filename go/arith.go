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

// Add computes a+b with units aligned modulo p^r at the smaller absolute precision
// (base-p digits). InvalidInputError names b; NoValueError bounds valuation.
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

// Sub computes Add(a,Neg(b)) in base-p digits at the smaller absolute precision.
// InvalidInputError names b for prime mismatch; NoValueError bounds valuation.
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
	// Negation preserves the checked normal form.
	m, _ := primePower(x.Prime(), x.Precision())
	return Padic{p: x.p, val: x.val, unit: m - x.unit, prec: x.prec}
}

// Mul computes p^(v_a+v_b)*(u_a*u_b mod p^r), with r the smaller relative
// precision in base-p digits. InvalidInputError names b; NoValueError bounds v.
func Mul(a, b *Padic) (Padic, error) { return product(a, b, false) }

// Div computes a/b with valuation v_a-v_b and unit u_a/u_b modulo p^r,
// keeping the smaller relative precision in base-p digits. InvalidInputError
// names b for different primes; NoValueError reports zero or valuation overflow.
func Div(a, b *Padic) (Padic, error) { return product(a, b, true) }

func product(a, b *Padic, quotient bool) (Padic, error) {
	if err := samePrime(a, b); err != nil {
		return Padic{}, err
	}
	bv := int64(b.Valuation())
	if quotient {
		if b.IsZero() {
			return Padic{}, &NoValueError{Reason: "division by zero"}
		}
		bv = -bv
	}
	v, err := arithValuation(int64(a.Valuation()) + bv)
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
	unit := b.Unit()
	if quotient {
		unit, err = reciprocal(unit, m)
		if err != nil {
			return Padic{}, err
		}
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
	return unitPower(x, -int64(x.Valuation()), -1)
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

// Pow computes p^(e*v)*(u^e mod p^r), preserving r base-p digits.
// NoValueError reports zero with e<=0, valuation overflow, or no unit inverse.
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
	return unitPower(x, v, e)
}

func unitPower(x *Padic, v, e int64) (Padic, error) {
	m, err := arithModulus(x.Prime(), x.Precision())
	if err != nil {
		return Padic{}, err
	}
	unit := x.Unit()
	exponent := uint64(e & math.MaxInt64)
	if e < 0 {
		unit, err = reciprocal(unit, m)
		if err != nil {
			return Padic{}, err
		}
		exponent = uint64((^e)&math.MaxInt64) + 1
	}
	return normalized(x.Prime(), v, powMod(unit, exponent, m), x.Precision())
}

func reciprocal(u, m uint64) (uint64, error) {
	unit, ok := invMod(u, m)
	if !ok {
		return 0, &NoValueError{Reason: "unit has no inverse"}
	}
	return unit, nil
}
