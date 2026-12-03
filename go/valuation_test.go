package padic

import "testing"

func TestValuationRationalValuationFactorialValuationBinomialValuationPadicAbsReplay(t *testing.T) {
	for _, c := range []struct {
		name         string
		rows, errors int
	}{
		{"valuation", 93, 12}, {"rational_valuation", 44, 11}, {"factorial_valuation", 62, 1}, {"binomial_valuation", 55, 8}, {"padic_abs", 44, 6},
	} {
		r := replay(t, c.name, func(p uint64, a []string) ([]string, error) {
			switch c.name {
			case "valuation":
				v, e := Valuation(p, parseInt(a[0]))
				return one(v), e
			case "rational_valuation":
				v, e := RationalValuation(p, parseInt(a[0]), parseInt(a[1]))
				return one(v), e
			case "factorial_valuation":
				v, e := FactorialValuation(p, parseUint(a[0]))
				return one(v), e
			case "binomial_valuation":
				v, e := BinomialValuation(p, parseUint(a[0]), parseUint(a[1]))
				return one(v), e
			default:
				n, d, e := PadicAbs(p, parseInt(a[0]), parseInt(a[1]))
				return pair(n, d), e
			}
		})
		t.Logf("exact.tsv %s: %+v", c.name, r)
		convertCheck(t, r.Rows == c.rows && r.ErrorRows == c.errors && r.WorstError == 0, r)
	}
}
