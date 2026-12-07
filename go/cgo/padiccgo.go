//go:build cgo

package padiccgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_padic_capi.a -ldl -lpthread -lm
#include "ricemath_padic.h"
*/
import "C"

import (
	"fmt"
	"math/big"
	"strings"

	padic "github.com/ricemath/ricemath-padic-rust/go"
)

// Padic is the pure Go value type, also accepted by the C wrappers.
type (
	Padic = padic.Padic
	// Vertex is a Newton polygon vertex.
	Vertex = padic.Vertex
	// RootValuation is a rational root valuation with multiplicity.
	RootValuation = padic.RootValuation
)

func status(code C.int32_t, d *C.rm_padic_error_detail, names string) error {
	if code == 0 {
		return nil
	}
	name, reason := C.GoString(&d.field[0]), C.GoString(&d.reason[0])
	if name == "" {
		position := int(code)/256 - 1
		args := strings.Fields(names)
		if position >= 0 && position < len(args) {
			name = args[position]
		}
	}
	switch code % 256 {
	case C.RM_PADIC_INVALID_INPUT:
		return &padic.InvalidInputError{Name: name, Reason: reason}
	case C.RM_PADIC_NO_VALUE:
		return &padic.NoValueError{Reason: reason}
	default:
		return fmt.Errorf("cgo status %s (%d): %s", C.GoString(C.rm_padic_error_kind_name(code)), int32(code), reason)
	}
}

func call[T, G any](convert func(T) G, names string, f func(*T, *C.rm_padic_error_detail) C.int32_t) (G, error) {
	var out T
	var d C.rm_padic_error_detail
	err := status(f(&out, &d), &d, names)
	if err != nil {
		var zero G
		return zero, err
	}
	return convert(out), nil
}

func cValue(x *Padic) *C.rm_padic_value {
	if x == nil {
		return nil
	}
	return &C.rm_padic_value{p: C.uint64_t(x.Prime()), val: C.int32_t(x.Valuation()), unit: C.uint64_t(x.Unit()), prec: C.uint32_t(x.Precision())}
}

func goValue(x C.rm_padic_value) Padic {
	v, err := padic.NewPadic(uint64(x.p), int32(x.val), uint64(x.unit), uint32(x.prec))
	if err != nil {
		panic(err)
	}
	return v
}
func goUint(x C.uint64_t) uint64 { return uint64(x) }
func goU32(x C.uint32_t) uint32  { return uint32(x) }
func goI32(x C.int32_t) int32    { return int32(x) }
func goSign(x C.int32_t) int8    { return int8(x) }
func goBool(x C.int32_t) bool    { return x != 0 }
func goBig(x C.rm_padic_int128) *big.Int {
	n := new(big.Int).Lsh(new(big.Int).SetUint64(uint64(x.hi)), 64)
	n.Or(n, new(big.Int).SetUint64(uint64(x.lo)))
	return n
}

func goSigned(x C.rm_padic_int128) *big.Int {
	n := goBig(x)
	if uint64(x.hi)>>63 != 0 {
		n.Sub(n, new(big.Int).Lsh(big.NewInt(1), 128))
	}
	return n
}

func cBig(n *big.Int) C.rm_padic_int128 {
	bits := new(big.Int).Mod(n, new(big.Int).Lsh(big.NewInt(1), 128))
	return C.rm_padic_int128{lo: C.uint64_t(bits.Uint64()), hi: C.uint64_t(new(big.Int).Rsh(bits, 64).Uint64())}
}

func checkInts(p uint64, names []string, ns ...*big.Int) error {
	_, err := Zero(p, 0)
	if err != nil {
		return err
	}
	for i, n := range ns {
		if n == nil || n.BitLen() > 127 && (n.Sign() >= 0 || n.Cmp(new(big.Int).Neg(new(big.Int).Lsh(big.NewInt(1), 127))) != 0) {
			return &padic.InvalidInputError{Name: names[i], Reason: "must be a signed 128-bit integer"}
		}
	}
	return nil
}

// checkFraction validates Go-only integer bounds in the pure Go argument order.
func checkFraction(p uint64, num, den *big.Int) error {
	err := checkInts(p, []string{"den"}, den)
	if err != nil {
		return err
	}
	if den.Sign() == 0 {
		return &padic.InvalidInputError{Name: "den", Reason: "must not be 0"}
	}
	return checkInts(p, []string{"num"}, num)
}

func cSlice[T, G any](in []G, convert func(G) T) []T {
	out := make([]T, max(1, len(in)))
	for i, x := range in {
		out[i] = convert(x)
	}
	return out
}
func cInt(x int64) C.int64_t          { return C.int64_t(x) }
func cUint(x uint64) C.uint64_t       { return C.uint64_t(x) }
func cPadic(x Padic) C.rm_padic_value { return *cValue(&x) }
func array[T, G any](out []G, convert func(T) G, names string, f func(*T, *C.size_t, *C.rm_padic_error_detail) C.int32_t) (int, error) {
	buffer := make([]T, max(1, len(out)))
	var n C.size_t
	var d C.rm_padic_error_detail
	err := status(f(&buffer[0], &n, &d), &d, names)
	if err != nil {
		return 0, err
	}
	for i := range int(n) {
		out[i] = convert(buffer[i])
	}
	return int(n), nil
}

// Add calls the C library; input and precision rules match padic.Add.
func Add(a, b *Padic) (Padic, error) {
	return call(goValue, "a b", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_add(cValue(a), cValue(b), out, d)
	})
}

// Sub calls the C library; input and precision rules match padic.Sub.
func Sub(a, b *Padic) (Padic, error) {
	return call(goValue, "a b", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_sub(cValue(a), cValue(b), out, d)
	})
}

// Mul calls the C library; input and precision rules match padic.Mul.
func Mul(a, b *Padic) (Padic, error) {
	return call(goValue, "a b", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_mul(cValue(a), cValue(b), out, d)
	})
}

// Div calls the C library; input and precision rules match padic.Div.
func Div(a, b *Padic) (Padic, error) {
	return call(goValue, "a b", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_div(cValue(a), cValue(b), out, d)
	})
}

// UnitPower calls the C library; input and precision rules match padic.UnitPower.
func UnitPower(a, b *Padic) (Padic, error) {
	return call(goValue, "a b", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_unit_power(cValue(a), cValue(b), out, d)
	})
}

// Inverse calls the C library; input and precision rules match padic.Inverse.
func Inverse(x *Padic) (Padic, error) {
	return call(goValue, "x", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_inverse(cValue(x), out, d)
	})
}

// Log calls the C library; input and precision rules match padic.Log.
func Log(x *Padic) (Padic, error) {
	return call(goValue, "x", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_log(cValue(x), out, d)
	})
}

// Exp calls the C library; input and precision rules match padic.Exp.
func Exp(x *Padic) (Padic, error) {
	return call(goValue, "x", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_exp(cValue(x), out, d)
	})
}

// MoritaGamma calls the C library; input and precision rules match padic.MoritaGamma.
func MoritaGamma(x *Padic) (Padic, error) {
	return call(goValue, "x", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_morita_gamma(cValue(x), out, d)
	})
}

// Sqrt calls the C library; input and precision rules match padic.Sqrt.
func Sqrt(x *Padic) (Padic, error) {
	return call(goValue, "x", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_sqrt(cValue(x), out, d)
	})
}

// PrincipalUnit calls the C library; input and precision rules match padic.PrincipalUnit.
func PrincipalUnit(x *Padic) (Padic, error) {
	return call(goValue, "x", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_principal_unit(cValue(x), out, d)
	})
}

// IsSquare calls the C library; input and precision rules match padic.IsSquare.
func IsSquare(x *Padic) (bool, error) {
	return call(goBool, "x", func(out *C.int32_t, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_is_square(cValue(x), out, d)
	})
}

// Pow calls the C library; input and precision rules match padic.Pow.
func Pow(x *Padic, e int64) (Padic, error) {
	return call(goValue, "x e", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_pow(cValue(x), C.int64_t(e), out, d)
	})
}

// PrincipalRoot calls the C library; input and precision rules match padic.PrincipalRoot.
func PrincipalRoot(x *Padic, n uint64) (Padic, error) {
	return call(goValue, "x n", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_principal_root(cValue(x), C.uint64_t(n), out, d)
	})
}

// NthRoot calls the C library; input and precision rules match padic.NthRoot.
func NthRoot(x *Padic, n uint64) (Padic, error) {
	return call(goValue, "x n", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_nth_root(cValue(x), C.uint64_t(n), out, d)
	})
}

// IsNthPower calls the C library; input and precision rules match padic.IsNthPower.
func IsNthPower(x *Padic, n uint64) (bool, error) {
	return call(goBool, "x n", func(out *C.int32_t, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_is_nth_power(cValue(x), C.uint64_t(n), out, d)
	})
}

// FactorialValuation calls the C library; input and precision rules match padic.FactorialValuation.
func FactorialValuation(p, n uint64) (uint64, error) {
	return call(goUint, "p n", func(out *C.uint64_t, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_factorial_valuation(C.uint64_t(p), C.uint64_t(n), out, d)
	})
}

// NthRootCount calls the C library; input and precision rules match padic.NthRootCount.
func NthRootCount(p, n uint64) (uint64, error) {
	return call(goUint, "p n", func(out *C.uint64_t, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_nth_root_count(C.uint64_t(p), C.uint64_t(n), out, d)
	})
}

// BinomialValuation calls the C library; input and precision rules match padic.BinomialValuation.
func BinomialValuation(p, n, k uint64) (uint64, error) {
	return call(goUint, "p n k", func(out *C.uint64_t, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_binomial_valuation(C.uint64_t(p), C.uint64_t(n), C.uint64_t(k), out, d)
	})
}

// NewPadic calls the C library; input and precision rules match padic.NewPadic.
func NewPadic(p uint64, val int32, unit uint64, prec uint32) (Padic, error) {
	return call(goValue, "p val unit prec", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_new(C.uint64_t(p), C.int32_t(val), C.uint64_t(unit), C.uint32_t(prec), out, d)
	})
}

// Zero calls the C library; input and precision rules match padic.Zero.
func Zero(p uint64, absolutePrecision int32) (Padic, error) {
	return call(goValue, "p absolute_precision", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_zero(C.uint64_t(p), C.int32_t(absolutePrecision), out, d)
	})
}

// Teichmuller calls the C library; input and precision rules match padic.Teichmuller.
func Teichmuller(p, a uint64, prec uint32) (Padic, error) {
	return call(goValue, "p a prec", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_teichmuller(C.uint64_t(p), C.uint64_t(a), C.uint32_t(prec), out, d)
	})
}

// FactorialUnit calls the C library; input and precision rules match padic.FactorialUnit.
func FactorialUnit(p, n uint64, prec uint32) (Padic, error) {
	return call(goValue, "p n prec", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_factorial_unit(C.uint64_t(p), C.uint64_t(n), C.uint32_t(prec), out, d)
	})
}

// FactorialPadic calls the C library; input and precision rules match padic.FactorialPadic.
func FactorialPadic(p, n uint64, prec uint32) (Padic, error) {
	return call(goValue, "p n prec", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_factorial_padic(C.uint64_t(p), C.uint64_t(n), C.uint32_t(prec), out, d)
	})
}

// BinomialPadic calls the C library; input and precision rules match padic.BinomialPadic.
func BinomialPadic(p, n, k uint64, prec uint32) (Padic, error) {
	return call(goValue, "p n k prec", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_binomial_padic(C.uint64_t(p), C.uint64_t(n), C.uint64_t(k), C.uint32_t(prec), out, d)
	})
}

// FromInteger calls the C library; input and precision rules match padic.FromInteger.
func FromInteger(p uint64, n *big.Int, prec uint32) (Padic, error) {
	err := checkInts(p, []string{"n"}, n)
	if err != nil {
		return Padic{}, err
	}
	cn := cBig(n)
	return call(goValue, "p n prec", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_from_integer(C.uint64_t(p), &cn, C.uint32_t(prec), out, d)
	})
}

// Valuation calls the C library; input and precision rules match padic.Valuation.
func Valuation(p uint64, n *big.Int) (uint32, error) {
	err := checkInts(p, []string{"n"}, n)
	if err != nil {
		return 0, err
	}
	cn := cBig(n)
	return call(goU32, "p n", func(out *C.uint32_t, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_valuation(C.uint64_t(p), &cn, out, d)
	})
}

// FromRational calls the C library; input and precision rules match padic.FromRational.
func FromRational(p uint64, num, den *big.Int, prec uint32) (Padic, error) {
	err := checkInts(p, []string{"num", "den"}, num, den)
	if err != nil {
		return Padic{}, err
	}
	cn, cd := cBig(num), cBig(den)
	return call(goValue, "p num den prec", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_from_rational(C.uint64_t(p), &cn, &cd, C.uint32_t(prec), out, d)
	})
}

// RationalValuation calls the C library; input and precision rules match padic.RationalValuation.
func RationalValuation(p uint64, num, den *big.Int) (int32, error) {
	err := checkFraction(p, num, den)
	if err != nil {
		return 0, err
	}
	cn, cd := cBig(num), cBig(den)
	return call(goI32, "p num den", func(out *C.int32_t, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_rational_valuation(C.uint64_t(p), &cn, &cd, out, d)
	})
}

// Neg returns the negation, following the infallible pure Go signature.
func Neg(x *Padic) Padic {
	v, err := call(goValue, "x", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_neg(cValue(x), out, d)
	})
	if err != nil {
		panic(err)
	}
	return v
}

// PadicAbs returns the exact C fraction; rules match padic.PadicAbs.
func PadicAbs(p uint64, num, den *big.Int) (absNum, absDen *big.Int, err error) {
	err = checkFraction(p, num, den)
	if err != nil {
		return nil, nil, err
	}
	cn, cd := cBig(num), cBig(den)
	var n, d C.rm_padic_int128
	var detail C.rm_padic_error_detail
	err = status(C.rm_padic_padic_abs(C.uint64_t(p), &cn, &cd, &n, &d, &detail), &detail, "p num den")
	if err != nil {
		return nil, nil, err
	}
	return goBig(n), goBig(d), nil
}

// ToRational returns the exact C fraction; rules match padic.ToRational.
func ToRational(x *Padic) (num, den *big.Int, err error) {
	var n, d C.rm_padic_int128
	var detail C.rm_padic_error_detail
	err = status(C.rm_padic_to_rational(cValue(x), &n, &d, &detail), &detail, "x")
	if err != nil {
		return nil, nil, err
	}
	return goSigned(n), goSigned(d), nil
}

// HilbertSymbol calls the C library; input and precision rules match padic.HilbertSymbol.
func HilbertSymbol(a, b *Padic) (int8, error) {
	return call(goSign, "a b", func(out *C.int32_t, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_hilbert_symbol(cValue(a), cValue(b), out, d)
	})
}

// SquareClass calls the C library; input and precision rules match padic.SquareClass.
func SquareClass(x *Padic) (*big.Int, error) {
	return call(goSigned, "x", func(out *C.rm_padic_int128, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_square_class(cValue(x), out, d)
	})
}

// FormDiscriminant calls the C library; input and precision rules match padic.FormDiscriminant.
func FormDiscriminant(diag []Padic) (*big.Int, error) {
	values := cSlice(diag, cPadic)
	return call(goSigned, "diag diag_len", func(out *C.rm_padic_int128, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_form_discriminant(&values[0], C.size_t(len(diag)), out, d)
	})
}

// HasseInvariant calls the C library; input and precision rules match padic.HasseInvariant.
func HasseInvariant(diag []Padic) (int8, error) {
	values := cSlice(diag, cPadic)
	return call(goSign, "diag diag_len", func(out *C.int32_t, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_hasse_invariant(&values[0], C.size_t(len(diag)), out, d)
	})
}

// IsIsotropic calls the C library; input and precision rules match padic.IsIsotropic.
func IsIsotropic(diag []Padic) (bool, error) {
	values := cSlice(diag, cPadic)
	return call(goBool, "diag diag_len", func(out *C.int32_t, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_is_isotropic(&values[0], C.size_t(len(diag)), out, d)
	})
}

// FromDigits calls the C library; input and precision rules match padic.FromDigits.
func FromDigits(p uint64, val int32, digits []uint64) (Padic, error) {
	ds := cSlice(digits, cUint)
	return call(goValue, "p val digits digits_len", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_from_digits(C.uint64_t(p), C.int32_t(val), &ds[0], C.size_t(len(digits)), out, d)
	})
}

// HenselLift calls the C library; input and precision rules match padic.HenselLift.
func HenselLift(p uint64, coeffs []int64, a0 uint64, prec uint32) (Padic, error) {
	cs := cSlice(coeffs, cInt)
	return call(goValue, "p coeffs coeffs_len a0 prec", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_hensel_lift(C.uint64_t(p), &cs[0], C.size_t(len(coeffs)), C.uint64_t(a0), C.uint32_t(prec), out, d)
	})
}

// HenselLiftGeneral calls the C library; input and precision rules match padic.HenselLiftGeneral.
func HenselLiftGeneral(p uint64, coeffs []int64, a0 uint64, k, prec uint32) (Padic, error) {
	cs := cSlice(coeffs, cInt)
	return call(goValue, "p coeffs coeffs_len a0 k prec", func(out *C.rm_padic_value, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_hensel_lift_general(C.uint64_t(p), &cs[0], C.size_t(len(coeffs)), C.uint64_t(a0), C.uint32_t(k), C.uint32_t(prec), out, d)
	})
}

// Digits fills caller-owned output; rules match padic.Digits.
func Digits(x *Padic, out []uint64) (int, error) {
	return array(out, goUint, "x out out_len count", func(buffer *C.uint64_t, n *C.size_t, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_digits(cValue(x), buffer, C.size_t(len(out)), n, d)
	})
}

// RootsModP fills caller-owned output; rules match padic.RootsModP.
func RootsModP(p uint64, coeffs []int64, out []uint64) (int, error) {
	cs := cSlice(coeffs, cInt)
	return array(out, goUint, "p coeffs coeffs_len out out_len count", func(buffer *C.uint64_t, n *C.size_t, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_roots_mod_p(C.uint64_t(p), &cs[0], C.size_t(len(coeffs)), buffer, C.size_t(len(out)), n, d)
	})
}

// SimpleRoots fills caller-owned output; rules match padic.SimpleRoots.
func SimpleRoots(p uint64, coeffs []int64, prec uint32, out []Padic) (int, error) {
	cs := cSlice(coeffs, cInt)
	return array(out, goValue, "p coeffs coeffs_len prec out out_len count", func(buffer *C.rm_padic_value, n *C.size_t, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_simple_roots(C.uint64_t(p), &cs[0], C.size_t(len(coeffs)), C.uint32_t(prec), buffer, C.size_t(len(out)), n, d)
	})
}

// RootsInZp fills caller-owned output; rules match padic.RootsInZp.
func RootsInZp(p uint64, coeffs []int64, prec uint32, out []Padic) (int, error) {
	cs := cSlice(coeffs, cInt)
	return array(out, goValue, "p coeffs coeffs_len prec out out_len count", func(buffer *C.rm_padic_value, n *C.size_t, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_roots_in_zp(C.uint64_t(p), &cs[0], C.size_t(len(coeffs)), C.uint32_t(prec), buffer, C.size_t(len(out)), n, d)
	})
}

// MahlerCoefficients fills caller-owned output; rules match padic.MahlerCoefficients.
func MahlerCoefficients(values, out []Padic) (int, error) {
	vs := cSlice(values, cPadic)
	return array(out, goValue, "values len out out_len count", func(buffer *C.rm_padic_value, n *C.size_t, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_mahler_coefficients(&vs[0], C.size_t(len(values)), buffer, C.size_t(len(out)), n, d)
	})
}

// MahlerValues fills caller-owned output; rules match padic.MahlerValues.
func MahlerValues(values, out []Padic) (int, error) {
	vs := cSlice(values, cPadic)
	return array(out, goValue, "values len out out_len count", func(buffer *C.rm_padic_value, n *C.size_t, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_mahler_values(&vs[0], C.size_t(len(values)), buffer, C.size_t(len(out)), n, d)
	})
}

// NewtonPolygon fills caller-owned output; rules match padic.NewtonPolygon.
func NewtonPolygon(p uint64, coeffs []int64, out []Vertex) (int, error) {
	cs := cSlice(coeffs, cInt)
	return array(out, goVertex, "p coeffs coeffs_len out out_len count", func(buffer *C.rm_padic_vertex, n *C.size_t, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_newton_polygon(C.uint64_t(p), &cs[0], C.size_t(len(coeffs)), buffer, C.size_t(len(out)), n, d)
	})
}

// RootValuations fills caller-owned output; rules match padic.RootValuations.
func RootValuations(p uint64, coeffs []int64, out []RootValuation) (int, error) {
	cs := cSlice(coeffs, cInt)
	return array(out, goRootValuation, "p coeffs coeffs_len out out_len count", func(buffer *C.rm_padic_root_valuation, n *C.size_t, d *C.rm_padic_error_detail) C.int32_t {
		return C.rm_padic_root_valuations(C.uint64_t(p), &cs[0], C.size_t(len(coeffs)), buffer, C.size_t(len(out)), n, d)
	})
}

func goVertex(v C.rm_padic_vertex) Vertex {
	return Vertex{Index: uint32(v.degree), Valuation: uint32(v.valuation)}
}

func goRootValuation(v C.rm_padic_root_valuation) RootValuation {
	return RootValuation{Numerator: int64(v.numerator), Denominator: uint64(v.denominator), Count: uint32(v.multiplicity)}
}
