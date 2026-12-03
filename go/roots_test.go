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
	return map[string]func() (any, error){
		"sqrt":              func() (any, error) { return Sqrt(&diag[0]) },
		"is_square":         func() (any, error) { return IsSquare(&diag[0]) },
		"hilbert_symbol":    func() (any, error) { return HilbertSymbol(&diag[0], &diag[1]) },
		"square_class":      func() (any, error) { return SquareClass(&diag[0]) },
		"form_discriminant": func() (any, error) { return FormDiscriminant(diag) },
		"hasse_invariant":   func() (any, error) { return HasseInvariant(diag) },
		"is_isotropic":      func() (any, error) { return IsIsotropic(diag) },
	}[name]()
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
		r := replayReport{}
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
			r.Rows++
			if a[col+2] != "-" {
				r.ErrorRows++
			}
			convertCheck(t, a[col+2] == "-" && err == nil || errorOK(a[col+2], err), line+fmt.Sprint(err))
			for _, want := range a[col+3:] {
				convertCheck(t, want == "-" || err == nil && fmt.Sprint(value) == want, line+fmt.Sprint(value))
			}
		}
		t.Logf("%s.tsv: %+v", file, r)
		want := map[string][2]int{"hilbert": {360, 38}, "quadratic_form": {69, 15}}[file]
		convertCheck(t, r.Rows == want[0] && r.ErrorRows == want[1], r)
	}
}

func TestSqrtSquareIdentities(t *testing.T) {
	for _, c := range []struct {
		p    uint64
		loss uint32
	}{{2, 1}, {3, 0}, {5, 0}, {101, 0}} {
		p := c.p
		for n := int64(1); n <= 40; n++ {
			y := fixtureValue(FromRational(p, big.NewInt(n), big.NewInt(3), 8))
			m, _ := primePower(p, y.Precision())
			x := fixtureValue(NewPadic(p, 2*y.Valuation(), mulMod(y.Unit(), y.Unit(), m), y.Precision()))
			root := fixtureValue(Sqrt(&x))
			modulus, _ := primePower(p, root.Precision())
			convertCheck(t, 2*root.Valuation() == x.Valuation() && mulMod(root.Unit(), root.Unit(), modulus) == x.Unit()%modulus, root)
			convertCheck(t, fixtureValue(IsSquare(&x)) && root.Precision() == x.Precision()-c.loss, root)
			convertCheck(t, p == 2 && root.Unit()%4 == 1 || p != 2 && root.Unit()%p <= (p-1)/2, root)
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
			power := new(big.Int).Exp(new(big.Int).SetUint64(x.Unit()), new(big.Int).SetUint64(p-1), new(big.Int).SetUint64(m))
			convertCheck(t, a == 0 && x.IsZero() || a != 0 && power.Cmp(big.NewInt(1)) == 0, x)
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
		ceil := a/2 + max(a%2, 0)
		convertCheck(t, fixtureValue(Sqrt(&z)) == fixtureValue(Zero(3, ceil)), z)
		convertCheck(t, fixtureValue(IsSquare(&z)), z)
	}
}
