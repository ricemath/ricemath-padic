package padic

const (
	maxModulus   uint64 = 1 << 62
	maxValuation int32  = 1 << 30
)

// Padic represents p^v*u + O(p^(v+r)), with unit 0<u<p^r coprime to p.
// Precision r counts base-p digits; a zero O(p^v) has u=r=0.
// NewPadic and Zero report InvalidInputError for invalid normal forms.
type Padic struct {
	p    uint64
	val  int32
	unit uint64
	prec uint32
}

// NewPadic constructs p^val*unit + O(p^(val+prec)); prec counts base-p digits.
// Zero requires unit=prec=0. InvalidInputError checks p, val, prec, then unit:
// p must be prime, |val|<=2^30, p^prec<=2^62, and unit must be normalized.
func NewPadic(p uint64, val int32, unit uint64, prec uint32) (Padic, error) {
	if err := checkPrime("p", p); err != nil {
		return Padic{}, err
	}
	if val < -maxValuation || val > maxValuation {
		return Padic{}, &InvalidInputError{Name: "val", Reason: "must be at most MAX_VALUATION in absolute value"}
	}
	if unit == 0 {
		if prec != 0 {
			return Padic{}, &InvalidInputError{Name: "prec", Reason: "must be 0 for a zero"}
		}
		return Padic{p: p, val: val, unit: unit, prec: prec}, nil
	}
	m, ok := primePower(p, prec)
	if !ok || prec < 1 {
		return Padic{}, &InvalidInputError{Name: "prec", Reason: "must be at least 1 with p^prec <= 2^62"}
	}
	if unit >= m || unit%p == 0 {
		return Padic{}, &InvalidInputError{Name: "unit", Reason: "must be below p^prec and not divisible by p"}
	}
	return Padic{p: p, val: val, unit: unit, prec: prec}, nil
}

// Zero constructs O(p^absolutePrecision), an error exponent in base-p digits.
// InvalidInputError checks p first, then |absolutePrecision|<=2^30;
// the error argument name is absolute_precision, matching the Rust API.
func Zero(p uint64, absolutePrecision int32) (Padic, error) {
	x, err := NewPadic(p, absolutePrecision, 0, 0)
	if invalid, ok := err.(*InvalidInputError); ok && invalid.Name == "val" {
		return Padic{}, &InvalidInputError{Name: "absolute_precision", Reason: invalid.Reason}
	}
	return x, err
}

// normalized builds p^val*res mod p^(val+prec); p and prec are caller-checked.
func normalized(p uint64, val int64, res uint64, prec uint32) (Padic, error) {
	m, ok := primePower(p, prec)
	if !ok {
		return Padic{}, &NoValueError{Reason: "p^prec is above 2^62"}
	}
	unit := res % m
	if unit == 0 {
		// Check before addition so an extreme int64 cannot wrap.
		if val > int64(maxValuation)-int64(prec) {
			return Padic{}, &NoValueError{Reason: "the valuation is outside +-MAX_VALUATION"}
		}
		val += int64(prec)
		prec = 0
	} else {
		for unit%p == 0 {
			unit /= p
			val++
			prec--
		}
	}
	if val < -int64(maxValuation) || val > int64(maxValuation) {
		return Padic{}, &NoValueError{Reason: "the valuation is outside +-MAX_VALUATION"}
	}
	return Padic{p: p, val: int32(val), unit: unit, prec: prec}, nil
}

// Prime returns the dimensionless prime base p; it cannot fail.
func (x Padic) Prime() uint64 { return x.p }

// Valuation returns v in powers of p (the error exponent for zero); it cannot fail.
func (x Padic) Valuation() int32 { return x.val }

// Unit returns u, the integer residue modulo p^r (0 for zero); it cannot fail.
func (x Padic) Unit() uint64 { return x.unit }

// Precision returns r, the relative count of base-p digits (0 for zero); it cannot fail.
func (x Padic) Precision() uint32 { return x.prec }

// AbsolutePrecision returns v+r, the error exponent in powers of p; it cannot fail.
func (x Padic) AbsolutePrecision() int32 { return x.val + int32(x.prec) }

// IsZero reports u=0, meaning zero to the stored base-p precision; it cannot fail.
func (x Padic) IsZero() bool { return x.unit == 0 }
