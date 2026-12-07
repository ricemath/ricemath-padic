package padic

import (
	"errors"
	"math/big"
	"testing"

	"github.com/ricemath/ricemath-padic-rust/go/internal/fixture"
)

func TestFactorialUnitFactorialPadicBinomialPadicPrincipalUnitUnitPowerPrincipalRootNthRootIsNthPowerReplay(t *testing.T) {
	for file, rows := range map[string]int{"nth_root": 63, "unit_power": 441, "factorial": 617} {
		table := fixtureValue(fixture.Read("../tests/data/" + file + ".tsv"))
		errorRows := 0
		for _, a := range table.Rows {
			p, args := parseUint(a[2]), a[3:5]
			switch {
			case file == "factorial":
				p, args = parseUint(a[1]), []string{a[2], a[4]}
				if a[0] == "binomial_padic" {
					args = []string{a[2], a[3], a[4]}
				}
			case a[0] == "principal_unit":
				args = args[:1]
			case a[0] == "nth_root_count":
				args = args[1:]
			}
			got, err := evaluate(a[0], p, args)
			if a[5] != "-" {
				errorRows++
				convertCheck(t, errorOK(a[5], err), a)
			} else {
				convertCheck(t, err == nil && len(got) == 1 && got[0] == a[6], a)
			}
		}
		t.Logf("%s.tsv: rows=%d errors=%d", file, len(table.Rows), errorRows)
		convertCheck(t, len(table.Rows) == rows, file)
	}
}

func TestLogExpErrorsAndDiscBoundary(t *testing.T) {
	z := fixtureValue(Zero(5, 4))
	_, err := Log(&z)
	var noValue *NoValueError
	convertCheck(t, errors.As(err, &noValue), err)
	for _, u := range []uint64{1, 3, 5, 7} {
		x := fixtureValue(NewPadic(2, 1, u, 8))
		_, e := Exp(&x)
		convertCheck(t, errors.As(e, &noValue), e)
	}
}

// logexpResidue reduces independently with integer arithmetic at a known precision.
func logexpResidue(t *testing.T, x Padic, digits uint32) uint64 {
	t.Helper()
	convertCheck(t, int64(x.AbsolutePrecision()) >= int64(digits) && x.Valuation() >= 0, x)
	m := new(big.Int).Exp(new(big.Int).SetUint64(x.Prime()), new(big.Int).SetUint64(uint64(digits)), nil)
	scale := new(big.Int).Exp(new(big.Int).SetUint64(x.Prime()), big.NewInt(int64(x.Valuation())), m)
	return new(big.Int).Mod(new(big.Int).Mul(scale, new(big.Int).SetUint64(x.Unit())), m).Uint64()
}

func TestLogarithmProduct(t *testing.T) {
	for _, p := range []uint64{2, 3, 5} {
		m, _ := primePower(p, 8)
		for n := uint64(1); n <= 20; n++ {
			a, b := p*n+1, p*(n+3)-1
			x := fixtureValue(FromInteger(p, new(big.Int).SetUint64(a*b), 8))
			y := fixtureValue(FromInteger(p, new(big.Int).SetUint64(a), 8))
			z := fixtureValue(FromInteger(p, new(big.Int).SetUint64(b), 8))
			left, la, lb := fixtureValue(Log(&x)), fixtureValue(Log(&y)), fixtureValue(Log(&z))
			convertCheck(t, logexpResidue(t, left, 8) == (logexpResidue(t, la, 8)+logexpResidue(t, lb, 8))%m, x)
		}
	}
}

func TestExponentialSum(t *testing.T) {
	for _, p := range []uint64{2, 3, 5} {
		scale := p
		if p == 2 {
			scale *= p
		}
		for n := uint64(1); n <= 10; n++ {
			a, b := scale*n, scale*(2*n+1)
			x := fixtureValue(FromInteger(p, new(big.Int).SetUint64(a), 8))
			y := fixtureValue(FromInteger(p, new(big.Int).SetUint64(b), 8))
			z := fixtureValue(FromInteger(p, new(big.Int).SetUint64(a+b), 8))
			ea, eb, sum := fixtureValue(Exp(&x)), fixtureValue(Exp(&y)), fixtureValue(Exp(&z))
			digits := min(ea.Precision(), eb.Precision(), sum.Precision())
			m, _ := primePower(p, digits)
			convertCheck(t, logexpResidue(t, sum, digits) == logexpResidue(t, ea, digits)*logexpResidue(t, eb, digits)%m, z)
		}
	}
}

func TestLogarithmExponentialAndTeichmullerLogarithm(t *testing.T) {
	for _, p := range []uint64{2, 3, 5} {
		if p != 2 {
			for n := uint64(1); n <= 10; n++ {
				x := fixtureValue(FromInteger(p, new(big.Int).SetUint64(p*n), 8))
				e := fixtureValue(Exp(&x))
				convertCheck(t, fixtureValue(Log(&e)) == x, x)
			}
		}
		m, _ := primePower(p, 8)
		for a := uint64(1); a < p; a++ {
			u := a
			for range 8 {
				u = new(big.Int).Exp(new(big.Int).SetUint64(u), new(big.Int).SetUint64(p), new(big.Int).SetUint64(m)).Uint64()
			}
			convertCheck(t, powMod(u, p-1, m) == 1, u)
			x := fixtureValue(NewPadic(p, 0, u, 8))
			convertCheck(t, fixtureValue(Log(&x)) == fixtureValue(Zero(p, 8)), x)
		}
	}
}
