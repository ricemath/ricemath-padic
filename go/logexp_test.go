package padic

import (
	"errors"
	"testing"

	"github.com/ricemath/ricemath-padic-rust/go/internal/fixture"
)

func TestFactorialUnitFactorialPadicBinomialPadicPrincipalUnitUnitPowerPrincipalRootNthRootIsNthPowerReplay(t *testing.T) {
	for file, rows := range map[string]int{"nth_root": 63, "unit_power": 441, "factorial": 617} {
		table := fixtureValue(fixture.Read("../tests/data/" + file + ".tsv"))
		errors := 0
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
				errors++
				convertCheck(t, errorOK(a[5], err), a)
			} else {
				convertCheck(t, err == nil && len(got) == 1 && got[0] == a[6], a)
			}
		}
		t.Logf("%s.tsv: rows=%d errors=%d", file, len(table.Rows), errors)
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
