package padic

import (
	"errors"
	"fmt"
	"math/big"
	"os"
	"strings"
	"testing"
)

func rootsResult(name string, p uint64, args []string) (any, error) {
	if name == "teichmuller" {
		return Teichmuller(p, parseUint(args[0]), convertPrecision(args[1]))
	}
	diag := make([]Padic, len(args))
	for i, a := range args {
		diag[i] = parsePadic(p, a)
	}
	switch name {
	case "sqrt":
		return Sqrt(&diag[0])
	case "is_square":
		return IsSquare(&diag[0])
	case "hilbert_symbol":
		return HilbertSymbol(&diag[0], &diag[1])
	case "square_class":
		return SquareClass(&diag[0])
	case "form_discriminant":
		return FormDiscriminant(diag)
	case "hasse_invariant":
		return HasseInvariant(diag)
	default:
		return IsIsotropic(diag)
	}
}

func TestSqrtIsSquareTeichmullerReplay(t *testing.T) {
	for _, c := range []struct {
		name         string
		rows, errors int
	}{{"sqrt", 205, 66}, {"is_square", 205, 8}, {"teichmuller", 138, 31}} {
		r := replay(t, c.name, func(p uint64, a []string) ([]string, error) {
			value, err := rootsResult(c.name, p, a)
			if x, ok := value.(Padic); ok {
				return show(x), err
			}
			return one(value), err
		})
		t.Logf("exact.tsv %s: %+v", c.name, r)
		convertCheck(t, r.Rows == c.rows && r.ErrorRows == c.errors && r.WorstError == 0, r)
	}
}

func TestHilbertSymbolSquareClassFormDiscriminantHasseInvariantIsIsotropicReplay(t *testing.T) {
	for _, file := range []string{"hilbert", "quadratic_form"} {
		data := fixtureValue(os.ReadFile("../tests/data/" + file + ".tsv"))
		reports := make(map[string]replayReport)
		for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
			if strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function\t") {
				continue
			}
			a := strings.Split(line, "\t")
			col := 1
			if file == "hilbert" {
				col = 2
			}
			args := fields(a[col+1])
			if a[col+1] == "" {
				args = nil
			}
			value, err := rootsResult(a[0], parseUint(a[col]), args)
			r := reports[a[0]]
			r.Rows++
			if a[col+2] != "-" {
				r.ErrorRows++
				convertCheck(t, errorOK(a[col+2], err), line+fmt.Sprint(err))
			} else {
				convertCheck(t, err == nil, line+fmt.Sprint(err))
				for _, want := range a[col+3:] {
					if want != "-" {
						convertCheck(t, fmt.Sprint(value) == want, line+fmt.Sprint(value))
					}
				}
			}
			reports[a[0]] = r
		}
		t.Logf("%s.tsv: %+v", file, reports)
		for name, r := range reports {
			want := map[string][2]int{"hilbert_symbol": {238, 28}, "square_class": {122, 10}, "form_discriminant": {23, 5}, "hasse_invariant": {23, 5}, "is_isotropic": {23, 5}}[name]
			convertCheck(t, r.Rows == want[0] && r.ErrorRows == want[1], r)
		}
		convertCheck(t, len(reports) == map[string]int{"hilbert": 2, "quadratic_form": 3}[file], reports)
	}
}

func TestSqrtSquareIdentities(t *testing.T) {
	for _, p := range []uint64{2, 3, 5, 101} {
		for n := int64(1); n <= 40; n++ {
			y := fixtureValue(FromRational(p, big.NewInt(n), big.NewInt(3), 8))
			m, _ := primePower(p, y.Precision())
			x := fixtureValue(NewPadic(p, 2*y.Valuation(), mulMod(y.Unit(), y.Unit(), m), y.Precision()))
			root := fixtureValue(Sqrt(&x))
			modulus, _ := primePower(p, root.Precision())
			loss := uint32(0)
			if p == 2 {
				loss = 1
			}
			convertCheck(t, 2*root.Valuation() == x.Valuation() && mulMod(root.Unit(), root.Unit(), modulus) == x.Unit()%modulus, root)
			convertCheck(t, fixtureValue(IsSquare(&x)) && root.Precision() == x.Precision()-loss, root)
			if p == 2 {
				convertCheck(t, root.Unit()%4 == 1, root)
			} else {
				convertCheck(t, root.Unit()%p <= (p-1)/2, root)
			}
			odd := fixtureValue(NewPadic(p, 2*y.Valuation()+1, x.Unit(), x.Precision()))
			convertCheck(t, !fixtureValue(IsSquare(&odd)), odd)
			_, err := Sqrt(&odd)
			var noValue *NoValueError
			convertCheck(t, errors.As(err, &noValue), err)
		}
	}
}

func TestTeichmullerIdentities(t *testing.T) {
	for _, p := range []uint64{5, 7, 13} {
		m, _ := primePower(p, 6)
		for a := uint64(0); a < p; a++ {
			x := fixtureValue(Teichmuller(p, a, 6))
			convertCheck(t, x.Unit()%p == a, x)
			if a == 0 {
				convertCheck(t, x.IsZero(), x)
				continue
			}
			power := uint64(1)
			for i := uint64(0); i < p-1; i++ {
				power = mulMod(power, x.Unit(), m)
			}
			convertCheck(t, power == 1, x)
		}
	}
	a := fixtureValue(Teichmuller(7, 3, 6))
	b := fixtureValue(Teichmuller(7, 5, 6))
	m, _ := primePower(7, 6)
	convertCheck(t, mulMod(a.Unit(), b.Unit(), m) == fixtureValue(Teichmuller(7, 1, 6)).Unit(), "multiplicativity")
}

func TestSqrtIsSquareLowBinaryPrecisionAndZero(t *testing.T) {
	x := fixtureValue(NewPadic(2, 0, 1, 2))
	_, err := Sqrt(&x)
	var noValue *NoValueError
	convertCheck(t, errors.As(err, &noValue), err)
	_, err = IsSquare(&x)
	convertCheck(t, errors.As(err, &noValue), err)
	for a := int32(-5); a <= 5; a++ {
		z := fixtureValue(Zero(3, a))
		ceil := a / 2
		if a > 0 && a%2 != 0 {
			ceil++
		}
		convertCheck(t, fixtureValue(Sqrt(&z)) == fixtureValue(Zero(3, ceil)), z)
		convertCheck(t, fixtureValue(IsSquare(&z)), z)
	}
}
