package padic

import "math/big"

func fitsSigned128(n *big.Int) bool {
	if n == nil {
		return false
	}
	if n.BitLen() < 128 {
		return true
	}
	return n.Sign() < 0 && n.Cmp(new(big.Int).Neg(new(big.Int).Lsh(big.NewInt(1), 127))) == 0
}

func conversionInteger(name string, n *big.Int) error {
	if !fitsSigned128(n) {
		return &InvalidInputError{Name: name, Reason: "must be a signed 128-bit integer"}
	}
	return nil
}

// FromInteger represents n = p^v*u + O(p^(v+prec)), with prec relative base-p
// digits; zero gives O(p^prec). InvalidInputError checks p, n (a nonnil signed
// 128-bit integer), then prec (at least one, p^prec <= 2^62). It leaves n unchanged.
func FromInteger(p uint64, n *big.Int, prec uint32) (Padic, error) {
	if err := checkPrime("p", p); err != nil {
		return Padic{}, err
	}
	if err := conversionInteger("n", n); err != nil {
		return Padic{}, err
	}
	return FromRational(p, n, big.NewInt(1), prec)
}

// FromRational represents num/den = p^v*u + O(p^(v+prec)), with prec relative
// base-p digits; zero gives O(p^prec). InvalidInputError checks p, the nonnil
// signed 128-bit num and den, nonzero den, then prec >= 1 with p^prec <= 2^62.
// NoValueError reports normalization overflow. Neither input integer is modified.
func FromRational(p uint64, num, den *big.Int, prec uint32) (Padic, error) {
	if err := checkPrime("p", p); err != nil {
		return Padic{}, err
	}
	if err := conversionInteger("num", num); err != nil {
		return Padic{}, err
	}
	if err := conversionInteger("den", den); err != nil {
		return Padic{}, err
	}
	if den.Sign() == 0 {
		return Padic{}, &InvalidInputError{Name: "den", Reason: "must not be 0"}
	}
	m, ok := primePower(p, prec)
	if !ok || prec < 1 {
		return Padic{}, &InvalidInputError{Name: "prec", Reason: "must be at least 1 with p^prec <= 2^62"}
	}
	if num.Sign() == 0 {
		return normalized(p, 0, 0, prec)
	}
	a, un := splitConversion(p, num, m)
	b, ud := splitConversion(p, den, m)
	inverse, _ := invMod(ud, m)
	return normalized(p, int64(a)-int64(b), mulMod(un, inverse, m), prec)
}

func splitConversion(p uint64, n *big.Int, m uint64) (uint32, uint64) {
	v, unit := splitValuation(p, new(big.Int).Abs(n))
	r := residue(unit, m)
	if n.Sign() < 0 {
		r = (m - r) % m
	}
	return v, r
}
