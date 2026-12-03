package padic

import "math/big"

// Valuation returns v_p(n), an exponent in powers of p. InvalidInputError checks prime p then signed-i128 n; NoValueError reports the infinite valuation of zero.
func Valuation(p uint64, n *big.Int) (uint32, error) {
	if err := checkPrime("p", p); err != nil {
		return 0, err
	}
	if err := conversionInteger("n", n); err != nil {
		return 0, err
	}
	if n.Sign() == 0 {
		return 0, &NoValueError{Reason: "the valuation of 0 is infinite"}
	}
	v, _ := splitValuation(p, new(big.Int).Abs(n))
	return v, nil
}

// RationalValuation returns v_p(num)-v_p(den), in powers of p. InvalidInputError checks p then signed-i128 inputs and nonzero den; NoValueError reports zero num.
func RationalValuation(p uint64, num, den *big.Int) (int32, error) {
	if err := checkPrime("p", p); err != nil {
		return 0, err
	}
	if err := conversionInteger("den", den); err != nil {
		return 0, err
	}
	if den.Sign() == 0 {
		return 0, &InvalidInputError{Name: "den", Reason: "must not be 0"}
	}
	if err := conversionInteger("num", num); err != nil {
		return 0, err
	}
	v, err := Valuation(p, num)
	if err != nil {
		return 0, err
	}
	w, err := Valuation(p, den)
	if err != nil {
		return 0, err
	}
	return int32(v&127) - int32(w&127), nil
}

func legendre(p, n uint64) uint64 {
	total := uint64(0)
	for n > 0 {
		n /= p
		total += n
	}
	return total
}

// FactorialValuation returns sum floor(n/p^i), the exponent of p in n!. InvalidInputError named p reports a nonprime base.
func FactorialValuation(p, n uint64) (uint64, error) {
	if err := checkPrime("p", p); err != nil {
		return 0, err
	}
	return legendre(p, n), nil
}

// BinomialValuation returns v_p(n!)-v_p(k!)-v_p((n-k)!), in powers of p. InvalidInputError checks prime p first; NoValueError reports k>n.
func BinomialValuation(p, n, k uint64) (uint64, error) {
	if err := checkPrime("p", p); err != nil {
		return 0, err
	}
	if k > n {
		return 0, &NoValueError{Reason: "C(n, k) = 0 for k > n"}
	}
	return legendre(p, n) - legendre(p, k) - legendre(p, n-k), nil
}

// PadicAbs returns |num/den|_p=p^(-v) as an exact dimensionless fraction. InvalidInputError checks p and signed-i128 inputs, then nonzero den; NoValueError reports a norm outside u128. Zero has norm 0/1.
var PadicAbs = padicAbs

func padicAbs(p uint64, num, den *big.Int) (*big.Int, *big.Int, error) {
	if err := checkPrime("p", p); err != nil {
		return nil, nil, err
	}
	if err := conversionInteger("den", den); err != nil {
		return nil, nil, err
	}
	if den.Sign() == 0 {
		return nil, nil, &InvalidInputError{Name: "den", Reason: "must not be 0"}
	}
	if err := conversionInteger("num", num); err != nil {
		return nil, nil, err
	}
	if num.Sign() == 0 {
		return big.NewInt(0), big.NewInt(1), nil
	}
	v, err := RationalValuation(p, num, den)
	if err != nil {
		return nil, nil, err
	}
	e := int64(v)
	if e < 0 {
		e = -e
	}
	pk := new(big.Int).Exp(new(big.Int).SetUint64(p), big.NewInt(e), nil)
	if pk.BitLen() > 128 {
		return nil, nil, &NoValueError{Reason: "p^|v| does not fit u128"}
	}
	if v >= 0 {
		return big.NewInt(1), pk, nil
	}
	return pk, big.NewInt(1), nil
}
