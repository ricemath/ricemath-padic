package padic

import "math/big"

// Digits writes u = sum out[i]*p^i, lowest first, and returns the relative
// precision in base-p digits. Zero writes nothing; unused entries are unchanged.
// InvalidInputError names out when it cannot hold all known digits.
func Digits(x *Padic, out []uint64) (int, error) {
	count := int(x.Precision())
	if len(out) < count {
		return 0, &InvalidInputError{Name: "out", Reason: "must hold all known digits"}
	}
	unit := x.Unit()
	for i := range count {
		out[i] = unit % x.Prime()
		unit /= x.Prime()
	}
	return count, nil
}

// FromDigits constructs p^val*sum digits[i]*p^i modulo p^(val+len(digits)).
// Precision counts base-p digits. InvalidInputError checks p, |val| <= 2^30,
// then nonempty digits below p with p^len <= 2^62. NoValueError reports a
// normalized valuation outside the bound.
func FromDigits(p uint64, val int32, digits []uint64) (Padic, error) {
	if err := checkPrime("p", p); err != nil {
		return Padic{}, err
	}
	if val < -maxValuation || val > maxValuation {
		return Padic{}, &InvalidInputError{Name: "val", Reason: "must be within +-MAX_VALUATION"}
	}
	if len(digits) > 62 {
		return Padic{}, &InvalidInputError{Name: "digits", Reason: "must be nonempty, below p, with p^len <= 2^62"}
	}
	prec := uint32(len(digits) & 63)
	_, ok := primePower(p, prec)
	if len(digits) == 0 || !ok {
		return Padic{}, &InvalidInputError{Name: "digits", Reason: "must be nonempty, below p, with p^len <= 2^62"}
	}
	for _, d := range digits {
		if d >= p {
			return Padic{}, &InvalidInputError{Name: "digits", Reason: "must be nonempty, below p, with p^len <= 2^62"}
		}
	}
	res := uint64(0)
	for i := len(digits) - 1; i >= 0; i-- {
		res = uint64(res*p) + digits[i]
	}
	return normalized(p, int64(val), res, prec)
}

func expansionSqrt(n uint64) uint64 {
	if n == 0 {
		return 0
	}
	root := n
	for {
		next := (root + n/root) / 2
		if next >= root {
			return root
		}
		root = next
	}
}

// ToRational reconstructs a/b congruent to the unit modulo p^r, with |a| and
// 0<b <= floor(sqrt((p^r-1)/2)), then scales by p^v. Precision r counts base-p
// digits. Zero returns 0/1. NoValueError reports no reduced fraction within
// the bound, or a prime power, numerator or denominator outside signed i128.
// The returned integers are independently owned.
func ToRational(x *Padic) (*big.Int, *big.Int, error) {
	if x.IsZero() {
		return big.NewInt(0), big.NewInt(1), nil
	}
	m, ok := primePower(x.Prime(), x.Precision())
	if !ok {
		return nil, nil, &NoValueError{Reason: "modulus exceeds the supported range"}
	}
	bound := new(big.Int).SetUint64(expansionSqrt((m - 1) / 2))
	oldR, r := new(big.Int).SetUint64(m), new(big.Int).SetUint64(x.Unit())
	oldT, t := big.NewInt(0), big.NewInt(1)
	for r.Cmp(bound) > 0 {
		q := new(big.Int).Quo(oldR, r)
		oldR, r = r, new(big.Int).Sub(oldR, new(big.Int).Mul(q, r))
		oldT, t = t, new(big.Int).Sub(oldT, new(big.Int).Mul(q, t))
	}
	if t.Sign() < 0 {
		r.Neg(r)
		t.Neg(t)
	}
	gcd := new(big.Int).GCD(nil, nil, r, t)
	if t.Sign() == 0 || t.Cmp(bound) > 0 || gcd.Cmp(big.NewInt(1)) != 0 {
		return nil, nil, &NoValueError{Reason: "no reduced fraction within the reconstruction bound"}
	}
	factor, err := reconstructionFactor(x.Prime(), x.Valuation())
	if err != nil {
		return nil, nil, err
	}
	target, reason := r, "numerator does not fit i128"
	if x.Valuation() < 0 {
		target, reason = t, "denominator does not fit i128"
	}
	target.Mul(target, factor)
	if !fitsSigned128(target) {
		return nil, nil, &NoValueError{Reason: reason}
	}
	return r, t, nil
}

func reconstructionFactor(p uint64, val int32) (*big.Int, error) {
	exponent := int64(val)
	if exponent < 0 {
		exponent = -exponent
	}
	factor, base := big.NewInt(1), new(big.Int).SetUint64(p)
	for range exponent {
		factor.Mul(factor, base)
		if !fitsSigned128(factor) {
			return nil, &NoValueError{Reason: "prime power does not fit i128"}
		}
	}
	return factor, nil
}

func loadExpansion(input, out []Padic, what string) (int, error) {
	n := len(input)
	if n == 0 {
		return 0, &InvalidInputError{Name: what, Reason: "needs 1 to 64 values"}
	}
	if n > 64 {
		return 0, &InvalidInputError{Name: what, Reason: "needs 1 to 64 values of one prime"}
	}
	for _, x := range input {
		if x.Prime() != input[0].Prime() {
			return 0, &InvalidInputError{Name: what, Reason: "needs 1 to 64 values of one prime"}
		}
	}
	if len(out) < n {
		return 0, &InvalidInputError{Name: "out", Reason: "must hold one entry per input value"}
	}
	copy(out, input)
	return n, nil
}

// MahlerCoefficients writes a_k = Delta^k f(0) for 1 to 64 values of one prime.
// Each difference keeps the smaller absolute precision in base-p digits.
// InvalidInputError checks values then out; NoValueError reports arithmetic overflow.
func MahlerCoefficients(values, out []Padic) (int, error) {
	n, err := loadExpansion(values, out, "values")
	if err != nil {
		return 0, err
	}
	for k := 1; k < n; k++ {
		for j := n - 1; j >= k; j-- {
			x, err := Sub(&out[j], &out[j-1])
			if err != nil {
				return 0, err
			}
			out[j] = x
		}
	}
	return n, nil
}

// MahlerValues writes f(j) = sum_k C(j,k)*coeffs[k] for 1 to 64 coefficients
// of one prime. Each sum keeps the smaller absolute precision in base-p digits.
// InvalidInputError checks coeffs then out; NoValueError reports arithmetic overflow.
func MahlerValues(coeffs, out []Padic) (int, error) {
	n, err := loadExpansion(coeffs, out, "coeffs")
	if err != nil {
		return 0, err
	}
	for k := n - 1; k >= 1; k-- {
		for j := k; j < n; j++ {
			x, err := Add(&out[j], &out[j-1])
			if err != nil {
				return 0, err
			}
			out[j] = x
		}
	}
	return n, nil
}
