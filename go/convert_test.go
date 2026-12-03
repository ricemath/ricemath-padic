package padic

import (
	"math/big"
	"strconv"
	"testing"
)

func convertCheck(t *testing.T, ok bool, detail any) {
	t.Helper()
	if !ok {
		t.Fatal(detail)
	}
}

func convertPrecision(s string) uint32 {
	return uint32(fixtureValue(strconv.ParseUint(s, 10, 32)) & 0xffffffff)
}

func TestFromIntegerFromRationalReplay(t *testing.T) {
	for _, c := range []struct {
		name            string
		rows, errors, x int
	}{{"from_integer", 286, 38, 0}, {"from_rational", 281, 35, 246}} {
		r := replay(t, c.name, func(p uint64, a []string) ([]string, error) {
			if c.name == "from_integer" {
				x, err := FromInteger(p, parseInt(a[0]), convertPrecision(a[1]))
				return show(x), err
			}
			x, err := FromRational(p, parseInt(a[0]), parseInt(a[1]), convertPrecision(a[2]))
			return show(x), err
		})
		t.Logf("exact.tsv %s: %+v", c.name, r)
		convertCheck(t, r == (replayReport{c.rows, c.errors, c.x, 0}), r)
	}
}

func TestFromIntegerValidationAndOwnership(t *testing.T) {
	convertCheck(t, errorOK("InvalidInput:base", checkPrime("base", 4)), "prime input name")
	for _, c := range []struct {
		p    uint64
		prec uint32
		name string
	}{{4, 0, "p"}, {5, 0, "prec"}, {2, 63, "prec"}} {
		_, err := FromInteger(c.p, big.NewInt(1), c.prec)
		convertCheck(t, errorOK("InvalidInput:"+c.name, err), err)
	}
	num, den := big.NewInt(-18), big.NewInt(-3)
	_, err := FromRational(3, num, den, 4)
	convertCheck(t, err == nil && num.Int64() == -18 && den.Int64() == -3, err)
}
