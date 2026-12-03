package padic

import "math/big"

const maxTrialPrime uint64 = 1 << 20

func checkTrial(p uint64) error {
	if err := checkPrime("p", p); err != nil {
		return err
	}
	if p > maxTrialPrime {
		return &InvalidInputError{Name: "p", Reason: "must be at most 2^20"}
	}
	return nil
}

func checkCoeffs(c []int64) error {
	if len(c) == 0 || len(c) > 33 {
		return &InvalidInputError{Name: "coeffs", Reason: "must contain 1 to 33 coefficients"}
	}
	return nil
}

func checkHenselPrecision(p uint64, prec uint32) (uint64, error) {
	m, ok := primePower(p, prec)
	if !ok || prec == 0 {
		return 0, &InvalidInputError{Name: "prec", Reason: "must be at least 1 with p^prec <= 2^62"}
	}
	return m, nil
}

func checkHenselOut(c []int64, size int) error {
	if size < len(c)-1 {
		return &InvalidInputError{Name: "out", Reason: "must have room for the degree"}
	}
	return nil
}

func reducePolynomial(c []int64, m uint64) [33]uint64 {
	var reduced [33]uint64
	for i, a := range c {
		reduced[i] = residue(big.NewInt(a), m)
	}
	return reduced
}

func evaluatePolynomial(c *[33]uint64, x, m uint64) (uint64, uint64) {
	var value, derivative uint64
	for i := len(c) - 1; i >= 0; i-- {
		derivative = (mulMod(derivative, x, m) + value) % m
		value = (mulMod(value, x, m) + c[i]) % m
	}
	return value, derivative
}

func nonzeroPolynomial(c *[33]uint64, p uint64) error {
	for _, a := range c {
		if a%p != 0 {
			return nil
		}
	}
	return &NoValueError{Reason: "every residue is a root"}
}

func liftRoot(p uint64, c *[33]uint64, a0 uint64, prec uint32, m uint64) (Padic, error) {
	value, derivative := evaluatePolynomial(c, a0, p)
	if value != 0 || derivative == 0 {
		return Padic{}, &NoValueError{Reason: "a0 must be a simple root modulo p"}
	}
	root := a0
	for digits := uint32(1); digits < prec; digits *= 2 {
		value, derivative = evaluatePolynomial(c, root, m)
		inverse, ok := invMod(derivative, m)
		if !ok {
			return Padic{}, &NoValueError{Reason: "derivative is not invertible"}
		}
		root = (root + m - mulMod(value, inverse, m)) % m
	}
	return normalized(p, 0, root, prec)
}

// RootsModP returns ascending residues t with sum(coeffs[i]*t^i)=0 mod p.
// Residues have one base-p digit. InvalidInputError checks p (prime <=2^20),
// coeffs (1..33), then out (room for the degree); NoValueError means all coefficients vanish mod p.
func RootsModP(p uint64, coeffs []int64, out []uint64) (int, error) {
	if err := checkTrial(p); err != nil {
		return 0, err
	}
	if err := checkCoeffs(coeffs); err != nil {
		return 0, err
	}
	if err := checkHenselOut(coeffs, len(out)); err != nil {
		return 0, err
	}
	reduced := reducePolynomial(coeffs, p)
	if err := nonzeroPolynomial(&reduced, p); err != nil {
		return 0, err
	}
	count := 0
	for t := uint64(0); t < p; t++ {
		if v, _ := evaluatePolynomial(&reduced, t, p); v == 0 {
			if count == len(out) {
				return 0, &InvalidInputError{Name: "out", Reason: "too short"}
			}
			out[count] = t
			count++
		}
	}
	return count, nil
}

// HenselLift uses t <- t-f(t)/f'(t) modulo p^prec to lift a simple root.
// prec is absolute base-p precision. InvalidInputError checks p, coeffs, a0<p,
// then prec; NoValueError means a0 is not a simple root modulo p.
func HenselLift(p uint64, coeffs []int64, a0 uint64, prec uint32) (Padic, error) {
	if err := checkPrime("p", p); err != nil {
		return Padic{}, err
	}
	if err := checkCoeffs(coeffs); err != nil {
		return Padic{}, err
	}
	if a0 >= p {
		return Padic{}, &InvalidInputError{Name: "a0", Reason: "must be below p"}
	}
	m, err := checkHenselPrecision(p, prec)
	if err != nil {
		return Padic{}, err
	}
	reduced := reducePolynomial(coeffs, m)
	return liftRoot(p, &reduced, a0, prec, m)
}

func largestHenselModulus(p uint64) uint64 {
	m := uint64(1)
	for p <= maxModulus/m {
		m *= p
	}
	return m
}

func generalDerivative(p uint64, c []int64, a0 uint64) (uint32, error) {
	m := largestHenselModulus(p)
	reduced := reducePolynomial(c, m)
	_, d := evaluatePolynomial(&reduced, a0%m, m)
	if d != 0 {
		v, _ := splitValuation(p, new(big.Int).SetUint64(d))
		return v, nil
	}
	value, derivative, x := new(big.Int), new(big.Int), new(big.Int).SetUint64(a0)
	limit := new(big.Int).Lsh(big.NewInt(1), 127)
	lower := new(big.Int).Neg(limit)
	for i := len(c) - 1; i >= 0; i-- {
		derivative.Mul(derivative, x)
		if derivative.Cmp(lower) < 0 || derivative.Cmp(limit) >= 0 {
			return 0, &NoValueError{Reason: "derivative valuation exceeds arithmetic capacity"}
		}
		derivative.Add(derivative, value)
		value.Mul(value, x)
		if value.Cmp(lower) < 0 || value.Cmp(limit) >= 0 {
			return 0, &NoValueError{Reason: "derivative valuation exceeds arithmetic capacity"}
		}
		value.Add(value, big.NewInt(c[i]))
		if derivative.Cmp(lower) < 0 || derivative.Cmp(limit) >= 0 || value.Cmp(lower) < 0 || value.Cmp(limit) >= 0 {
			return 0, &NoValueError{Reason: "derivative valuation exceeds arithmetic capacity"}
		}
	}
	if derivative.Sign() == 0 {
		return 0, &NoValueError{Reason: "derivative is zero at a0"}
	}
	v, _ := splitValuation(p, derivative.Abs(derivative))
	return v, nil
}

// HenselLiftGeneral lifts when e=v_p(f(a0))>2d, d=v_p(f'(a0)).
// prec counts absolute base-p digits. InvalidInputError checks p, coeffs, k,
// a0<p^k, then prec and p^(prec+2d)<=2^62. NoValueError means a zero derivative,
// a failed Hensel condition, or exceeded signed 128-bit arithmetic capacity.
func HenselLiftGeneral(p uint64, coeffs []int64, a0 uint64, k, prec uint32) (Padic, error) {
	if err := checkPrime("p", p); err != nil {
		return Padic{}, err
	}
	if err := checkCoeffs(coeffs); err != nil {
		return Padic{}, err
	}
	bound, ok := primePower(p, k)
	if !ok {
		return Padic{}, &InvalidInputError{Name: "k", Reason: "p^k must be at most 2^62"}
	}
	if a0 >= bound {
		return Padic{}, &InvalidInputError{Name: "a0", Reason: "must be below p^k"}
	}
	output, err := checkHenselPrecision(p, prec)
	if err != nil {
		return Padic{}, err
	}
	d, err := generalDerivative(p, coeffs, a0)
	if err != nil {
		return Padic{}, err
	}
	m, err := checkHenselPrecision(p, prec+2*d)
	if err != nil {
		return Padic{}, err
	}
	divisor, ok := primePower(p, d)
	if !ok {
		return Padic{}, &NoValueError{Reason: "valuation overflow"}
	}
	reduced := reducePolynomial(coeffs, m)
	value, _ := evaluatePolynomial(&reduced, a0%m, m)
	if value%(divisor*divisor*p) != 0 {
		return Padic{}, &NoValueError{Reason: "general Hensel condition e > 2d is not satisfied"}
	}
	quotient := m / divisor
	root := a0 % quotient
	for digits := d + 1; digits < prec+d; digits = 2*digits - d {
		value, derivative := evaluatePolynomial(&reduced, root, m)
		inverse, ok := invMod(derivative/divisor, quotient)
		if !ok {
			return Padic{}, &NoValueError{Reason: "divided derivative is not invertible"}
		}
		root = (root + quotient - mulMod(value/divisor, inverse, quotient)) % quotient
	}
	return normalized(p, 0, root%output, prec)
}

// SimpleRoots lifts each simple root of sum(coeffs[i]*x^i), ordered modulo p.
// prec counts absolute base-p digits. InvalidInputError checks p (prime <=2^20),
// coeffs, prec, then out; NoValueError means every coefficient vanishes mod p.
func SimpleRoots(p uint64, coeffs []int64, prec uint32, out []Padic) (int, error) {
	if err := checkTrial(p); err != nil {
		return 0, err
	}
	if err := checkCoeffs(coeffs); err != nil {
		return 0, err
	}
	m, err := checkHenselPrecision(p, prec)
	if err != nil {
		return 0, err
	}
	if err = checkHenselOut(coeffs, len(out)); err != nil {
		return 0, err
	}
	reduced := reducePolynomial(coeffs, m)
	if err = nonzeroPolynomial(&reduced, p); err != nil {
		return 0, err
	}
	count := 0
	for t := uint64(0); t < p; t++ {
		if v, d := evaluatePolynomial(&reduced, t, p); v == 0 && d != 0 {
			if count == len(out) {
				return 0, &InvalidInputError{Name: "out", Reason: "too short"}
			}
			out[count], err = liftRoot(p, &reduced, t, prec, m)
			if err != nil {
				return 0, err
			}
			count++
		}
	}
	return count, nil
}

// Vertex is a Newton polygon point (coefficient index, valuation in powers of p).
type Vertex struct{ Index, Valuation uint32 }

// RootValuation is a reduced valuation Numerator/Denominator in powers of p,
// with Count roots over the algebraic closure; zero roots are omitted.
type RootValuation struct {
	Numerator   int64
	Denominator uint64
	Count       uint32
}

func polygonTurn(a, b, c Vertex) int64 {
	return (int64(b.Index)-int64(a.Index))*(int64(c.Valuation)-int64(a.Valuation)) -
		(int64(b.Valuation)-int64(a.Valuation))*(int64(c.Index)-int64(a.Index))
}

// NewtonPolygon returns the lower hull of (i,v_p(coeffs[i])) in index order,
// omitting zeros and collinear interior points. Valuations count powers of p.
// InvalidInputError checks prime p, 1..33 coefficients not all zero, then
// out capacity of at least len(coeffs).
func NewtonPolygon(p uint64, coeffs []int64, out []Vertex) (int, error) {
	if err := checkPrime("p", p); err != nil {
		return 0, err
	}
	if err := checkCoeffs(coeffs); err != nil {
		return 0, err
	}
	nonzero := false
	for _, c := range coeffs {
		if c != 0 {
			nonzero = true
			break
		}
	}
	if !nonzero {
		return 0, &InvalidInputError{Name: "coeffs", Reason: "must not be identically zero"}
	}
	if len(out) < len(coeffs) {
		return 0, &InvalidInputError{Name: "out", Reason: "must have room for every coefficient"}
	}
	count := 0
	for i, c := range coeffs {
		if c == 0 {
			continue
		}
		v, _ := splitValuation(p, new(big.Int).Abs(big.NewInt(c)))
		point := Vertex{uint32(i), v}
		for count >= 2 && polygonTurn(out[count-2], out[count-1], point) <= 0 {
			count--
		}
		out[count] = point
		count++
	}
	return count, nil
}

// RootValuations returns minus each Newton polygon slope as a reduced fraction,
// in ascending order, with horizontal length as multiplicity. Units are powers
// of p. InvalidInputError checks p, coeffs, then out as NewtonPolygon does.
func RootValuations(p uint64, coeffs []int64, out []RootValuation) (int, error) {
	var vertices [33]Vertex
	capacity := min(len(out), len(vertices))
	size, err := NewtonPolygon(p, coeffs, vertices[:capacity])
	if err != nil {
		return 0, err
	}
	count := 0
	for i := size - 1; i > 0; i-- {
		a, b := vertices[i-1], vertices[i]
		numerator := int64(a.Valuation) - int64(b.Valuation)
		width := b.Index - a.Index
		divisor := numerator
		if divisor < 0 {
			divisor = -divisor
		}
		for remainder := int64(width); remainder != 0; {
			divisor, remainder = remainder, divisor%remainder
		}
		out[count] = RootValuation{numerator / divisor, uint64(width) / uint64(divisor), width}
		count++
	}
	return count, nil
}

type henselFrame struct{ parent, step, digit uint64 }

func classDerivative(p uint64, c []int64, a, value, derivative uint64) (uint32, error) {
	if derivative == 0 && value != 0 {
		return 64, nil
	}
	return generalDerivative(p, c, a)
}

// RootsInZp finds all roots of sum(coeffs[i]*x^i) in Z_p, including nonunit
// derivatives, ordered by successive base-p digits. prec is absolute precision;
// distinct roots may coincide at this precision. InvalidInputError checks p
// (prime <=2^20), coeffs, prec, then out. NoValueError means a repeated root,
// all coefficients divisible by p, or an unresolved class; excess lift precision
// returns InvalidInputError named prec.
func RootsInZp(p uint64, coeffs []int64, prec uint32, out []Padic) (int, error) {
	if err := checkTrial(p); err != nil {
		return 0, err
	}
	if err := checkCoeffs(coeffs); err != nil {
		return 0, err
	}
	if _, err := checkHenselPrecision(p, prec); err != nil {
		return 0, err
	}
	if err := checkHenselOut(coeffs, len(out)); err != nil {
		return 0, err
	}
	reduced := reducePolynomial(coeffs, p)
	if err := nonzeroPolynomial(&reduced, p); err != nil {
		return 0, err
	}
	modulus := largestHenselModulus(p)
	reduced = reducePolynomial(coeffs, modulus)
	var stack [189]henselFrame
	stack[0].step = 1
	depth, count := uint32(0), 0
	for {
		frame := &stack[depth]
		if frame.digit == p {
			if depth == 0 {
				return count, nil
			}
			depth--
			continue
		}
		parent, step, digit := frame.parent, frame.step, frame.digit
		frame.digit++
		if step > modulus/p {
			return 0, &NoValueError{Reason: "unresolved class exceeds arithmetic capacity"}
		}
		next := step * p
		a := parent + digit*step
		value, derivative := evaluatePolynomial(&reduced, a, modulus)
		if value%next != 0 {
			continue
		}
		j := depth + 1
		d, err := classDerivative(p, coeffs, a, value, derivative)
		if err != nil {
			return 0, err
		}
		if j > d {
			divisor, ok := primePower(p, d)
			if !ok {
				return 0, &NoValueError{Reason: "valuation overflow"}
			}
			product := new(big.Int).Mul(new(big.Int).SetUint64(next), new(big.Int).SetUint64(divisor))
			if new(big.Int).Mod(new(big.Int).SetUint64(value), product).Sign() != 0 {
				continue
			}
			if count == len(out) {
				return 0, &InvalidInputError{Name: "out", Reason: "too short"}
			}
			var err error
			out[count], err = HenselLiftGeneral(p, coeffs, a, j, prec)
			if err != nil {
				return 0, err
			}
			count++
		} else {
			if j >= 2*prec+64 {
				return 0, &NoValueError{Reason: "class unresolved at depth limit"}
			}
			depth++
			if depth == 189 {
				return 0, &NoValueError{Reason: "depth limit"}
			}
			stack[depth] = henselFrame{parent: a, step: next}
		}
	}
}
