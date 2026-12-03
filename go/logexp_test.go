package padic

import (
	"errors"
	"math/big"
	"testing"

	"github.com/ricemath/ricemath-padic-rust/go/internal/fixture"
)

func TestLogExpReplay(t *testing.T) {
	for _, c := range []struct {
		name         string
		f            func(*Padic) (Padic, error)
		rows, errors int
	}{{"log", Log, 99, 8}, {"exp", Exp, 112, 23}} {
		r := replayPadic(t, c.name, c.f)
		t.Logf("exact.tsv %s: %+v", c.name, r)
		convertCheck(t, r.Rows == c.rows && r.ErrorRows == c.errors && r.WorstError == 0, r)
	}
}

func rootResult(name string, p uint64, x Padic, arg string) ([]string, error) {
	switch name {
	case "principal_unit":
		y, e := PrincipalUnit(&x)
		return show(y), e
	case "unit_power":
		a := parsePadic(p, arg)
		y, e := UnitPower(&x, &a)
		return show(y), e
	case "principal_root":
		y, e := PrincipalRoot(&x, parseUint(arg))
		return show(y), e
	case "nth_root_count":
		y, e := NthRootCount(p, parseUint(arg))
		return one(y), e
	case "is_nth_power":
		y, e := IsNthPower(&x, parseUint(arg))
		return one(y), e
	default:
		y, e := NthRoot(&x, parseUint(arg))
		return show(y), e
	}
}

func replayData(t *testing.T, file string, wantRows int, eval func([]string) ([]string, error)) {
	table := fixtureValue(fixture.Read("../tests/data/" + file + ".tsv"))
	r := replayReport{}
	for _, a := range table.Rows {
		got, e := eval(a)
		r.Rows++
		if a[5] != "-" {
			r.ErrorRows++
			convertCheck(t, errorOK(a[5], e), a)
		} else {
			convertCheck(t, e == nil && len(got) == 1 && got[0] == a[6], a)
		}
	}
	t.Logf("%s.tsv: %+v", file, r)
	convertCheck(t, r.Rows == wantRows, r)
}

func TestPrincipalUnitUnitPowerPrincipalRootNthRootIsNthPowerReplay(t *testing.T) {
	for file, rows := range map[string]int{"nth_root": 63, "unit_power": 441} {
		replayData(t, file, rows, func(a []string) ([]string, error) {
			p := parseUint(a[2])
			return rootResult(a[0], p, parsePadic(p, a[3]), a[4])
		})
	}
}

func integralResidue(x Padic, digits uint32) uint64 {
	m, _ := primePower(x.Prime(), digits)
	if x.IsZero() {
		return 0
	}
	scale, _ := primePower(x.Prime(), uint32(x.Valuation()&0x7fffffff))
	return mulMod(x.Unit(), scale, m)
}

func TestLogarithmProductExponentialSumLogarithmExponentialTeichmullerLogarithm(t *testing.T) {
	for _, p := range []uint64{2, 3, 5} {
		m, _ := primePower(p, 8)
		for n := int64(1); n <= 20; n++ {
			a, b := int64(p&0x7fffffffffffffff)*n+1, int64(p&0x7fffffffffffffff)*(n+3)-1
			left, la, lb := fixtureValue(logValue(p, a*b)), fixtureValue(logValue(p, a)), fixtureValue(logValue(p, b))
			convertCheck(t, integralResidue(left, 8) == (integralResidue(la, 8)+integralResidue(lb, 8))%m, left)
			scale := int64(p & 0x7fffffffffffffff)
			if p == 2 {
				scale *= 2
			}
			x := fixtureValue(FromInteger(p, big.NewInt(scale*n), 8))
			y := fixtureValue(FromInteger(p, big.NewInt(scale*(2*n+1)), 8))
			sum := fixtureValue(Add(&x, &y))
			ea, eb, es := fixtureValue(Exp(&x)), fixtureValue(Exp(&y)), fixtureValue(Exp(&sum))
			digits := uint32(min(ea.AbsolutePrecision(), eb.AbsolutePrecision(), es.AbsolutePrecision()) & 63)
			modulus, _ := primePower(p, digits)
			convertCheck(t, integralResidue(es, digits) == mulMod(integralResidue(ea, digits), integralResidue(eb, digits), modulus), es)
			convertCheck(t, fixtureValue(Log(&ea)) == x, x)
		}
		for a := uint64(1); a < p; a++ {
			x := fixtureValue(Teichmuller(p, a, 8))
			convertCheck(t, fixtureValue(Log(&x)) == fixtureValue(Zero(p, 8)), x)
		}
	}
}

func logValue(p uint64, n int64) (Padic, error) {
	x := fixtureValue(FromInteger(p, big.NewInt(n), 8))
	return Log(&x)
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
