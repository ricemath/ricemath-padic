package padic

import (
	"errors"
	"fmt"
	"io/fs"
	"math/big"
	"os"
	"strings"
	"testing"
)

func TestSqrtIsSquareTeichmullerReplay(t *testing.T) {
	for _, c := range []struct {
		name         string
		rows, errors int
	}{
		{"sqrt", 205, 66}, {"is_square", 205, 8}, {"teichmuller", 138, 31},
	} {
		t.Run(c.name, func(t *testing.T) {
			r := replay(t, c.name, func(p uint64, a []string) ([]string, error) {
				if c.name == "teichmuller" {
					x, err := Teichmuller(p, parseUint(a[0]), convertPrecision(a[1]))
					return show(x), err
				}
				x := parsePadic(p, a[0])
				if c.name == "is_square" {
					b, err := IsSquare(&x)
					return one(b), err
				}
				y, err := Sqrt(&x)
				return show(y), err
			})
			t.Logf("exact.tsv %s: %+v", c.name, r)
			convertCheck(t, r.Rows == c.rows && r.ErrorRows == c.errors && r.WorstError == 0, r)
		})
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

func rootsDataResult(name string, p uint64, a []string) (string, error) {
	diag := make([]Padic, len(a))
	for i, s := range a {
		diag[i] = parsePadic(p, s)
	}
	switch name {
	case "hilbert_symbol":
		v, err := HilbertSymbol(&diag[0], &diag[1])
		return fmt.Sprint(v), err
	case "square_class":
		v, err := SquareClass(&diag[0])
		return fmt.Sprint(v), err
	case "form_discriminant":
		v, err := FormDiscriminant(diag)
		return fmt.Sprint(v), err
	case "hasse_invariant":
		v, err := HasseInvariant(diag)
		return fmt.Sprint(v), err
	case "is_isotropic":
		v, err := IsIsotropic(diag)
		return fmt.Sprint(v), err
	default:
		panic("unknown roots fixture function")
	}
}

func TestHilbertSymbolSquareClassFormDiscriminantHasseInvariantIsIsotropicReplay(t *testing.T) {
	for _, file := range []string{"hilbert", "quadratic_form"} {
		data := fixtureValue(fs.ReadFile(os.DirFS("../tests/data"), file+".tsv"))
		reports := make(map[string]replayReport)
		for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
			if strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function\t") {
				continue
			}
			a := strings.Split(line, "\t")
			name := a[0]
			pcol, argcol := 1, 2
			if file == "hilbert" {
				pcol, argcol = 2, 3
			}
			args := fields(a[argcol])
			if a[argcol] == "" {
				args = nil
			}
			got, err := rootsDataResult(name, parseUint(a[pcol]), args)
			report := reports[name]
			report.Rows++
			errorCol := argcol + 1
			if a[errorCol] != "-" {
				report.ErrorRows++
				convertCheck(t, errorOK(a[errorCol], err), line+": "+fmt.Sprint(err))
			} else {
				convertCheck(t, err == nil && got == a[errorCol+1], line+": "+got+" "+fmt.Sprint(err))
				for route, want := range a[errorCol+2:] {
					if want != "-" {
						if file == "hilbert" && route == 1 {
							report.XRows++
						}
						convertCheck(t, got == want, line)
					}
				}
			}
			reports[name] = report
		}
		t.Logf("%s.tsv: %+v", file, reports)
		if file == "hilbert" {
			convertCheck(t, len(reports) == 2 && reports["hilbert_symbol"].Rows == 238 && reports["hilbert_symbol"].ErrorRows == 28 && reports["square_class"].Rows == 122 && reports["square_class"].ErrorRows == 10, reports)
		} else {
			convertCheck(t, len(reports) == 3, reports)
			for _, r := range reports {
				convertCheck(t, r.Rows == 23 && r.ErrorRows == 5, r)
			}
		}
	}
}

func TestHilbertSymbolSquareClassFormDiscriminantValidation(t *testing.T) {
	z := fixtureValue(Zero(2, 0))
	low := fixtureValue(NewPadic(2, 1, 1, 1))
	other := fixtureValue(NewPadic(3, 0, 1, 1))
	_, err := HilbertSymbol(&z, &other)
	var invalid *InvalidInputError
	convertCheck(t, errors.As(err, &invalid) && invalid.Name == "b", err)
	for _, diag := range [][]Padic{nil, make([]Padic, 9), {z, other}, {low, other}} {
		for _, op := range []string{"form_discriminant", "hasse_invariant", "is_isotropic"} {
			var err error
			switch op {
			case "form_discriminant":
				_, err = FormDiscriminant(diag)
			case "hasse_invariant":
				_, err = HasseInvariant(diag)
			default:
				_, err = IsIsotropic(diag)
			}
			convertCheck(t, errors.As(err, &invalid) && invalid.Name == "diag", err)
		}
	}
	for _, x := range []Padic{z, low} {
		_, err := SquareClass(&x)
		var noValue *NoValueError
		convertCheck(t, errors.As(err, &noValue), err)
		_, err = HilbertSymbol(&x, &x)
		convertCheck(t, errors.As(err, &noValue), err)
	}
	for _, v := range []int32{-maxValuation, maxValuation} {
		a := fixtureValue(NewPadic(3, v, 1, 1))
		b := fixtureValue(NewPadic(3, -v, 1, 1))
		_, err := FormDiscriminant([]Padic{a, a})
		convertCheck(t, errors.Is(err, ErrNoValue), err)
		ab := fixtureValue(Mul(&a, &b))
		convertCheck(t, fixtureValue(FormDiscriminant([]Padic{a, b})).Cmp(fixtureValue(FormDiscriminant([]Padic{ab}))) == 0, "valuation cancellation")
	}
}

func TestTeichmullerValidationOrder(t *testing.T) {
	for _, c := range []struct {
		p, a uint64
		prec uint32
		name string
	}{
		{4, 4, 0, "p"}, {5, 5, 0, "a"}, {5, 0, 0, "prec"}, {2, 1, 63, "prec"},
	} {
		_, err := Teichmuller(c.p, c.a, c.prec)
		var invalid *InvalidInputError
		convertCheck(t, errors.As(err, &invalid) && invalid.Name == c.name, err)
	}
}
