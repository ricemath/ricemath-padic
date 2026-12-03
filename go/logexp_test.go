package padic

import (
	"github.com/ricemath/ricemath-padic-rust/go/internal/fixture"
	"testing"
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

func TestPrincipalUnitUnitPowerPrincipalRootNthRootIsNthPowerReplay(t *testing.T) {
	for _, c := range []struct {
		file string
		rows int
	}{{"nth_root", 63}, {"unit_power", 441}} {
		table := fixtureValue(fixture.Read("../tests/data/" + c.file + ".tsv"))
		r := replayReport{}
		for _, a := range table.Rows {
			p := parseUint(a[2])
			x := parsePadic(p, a[3])
			got, e := rootResult(a[0], p, x, a[4])
			r.Rows++
			if a[5] != "-" {
				r.ErrorRows++
				convertCheck(t, errorOK(a[5], e), a)
			} else {
				convertCheck(t, e == nil && len(got) == 1 && got[0] == a[6], a)
			}
		}
		t.Logf("%s.tsv: %+v", c.file, r)
		convertCheck(t, r.Rows == c.rows, r)
	}
}
