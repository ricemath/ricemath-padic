package padic

import (
	"math/big"
	"testing"
)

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

func TestValuationIdentitiesFactorialAndBinomial(t *testing.T) {
	for _, p := range []uint64{2, 3, 5, 7, 11, 13} {
		factorial := big.NewInt(1)
		for a := int64(1); a < 60; a++ {
			for _, b := range []int64{1, 6, 25, 98, 1024} {
				va, vb := fixtureValue(Valuation(p, big.NewInt(a))), fixtureValue(Valuation(p, big.NewInt(b)))
				convertCheck(t, fixtureValue(Valuation(p, big.NewInt(a*b))) == va+vb, a)
				vs := fixtureValue(Valuation(p, big.NewInt(a+b)))
				convertCheck(t, vs >= min(va, vb) && (va == vb || vs == min(va, vb)), a)
			}
			if a > 30 {
				continue
			}
			factorial.Mul(factorial, big.NewInt(a))
			convertCheck(t, fixtureValue(FactorialValuation(p, uint64(a))) == uint64(fixtureValue(Valuation(p, factorial))), a)
			for k := int64(0); k <= a; k++ {
				want := fixtureValue(Valuation(p, new(big.Int).Binomial(a, k)))
				convertCheck(t, fixtureValue(BinomialValuation(p, uint64(a), uint64(k))) == uint64(want), k)
			}
		}
	}
	convertCheck(t, fixtureValue(FactorialValuation(2, ^uint64(0))) == ^uint64(0)-64, "maximum factorial")
	for _, q := range [][2]int64{{360, 7}, {-2, 1225}, {49, 30}} {
		n, d := big.NewInt(1), big.NewInt(1)
		for _, p := range []uint64{2, 3, 5, 7} {
			a, b, e := PadicAbs(p, big.NewInt(q[0]), big.NewInt(q[1]))
			convertCheck(t, e == nil, e)
			n.Mul(n, a)
			d.Mul(d, b)
		}
		convertCheck(t, n.Mul(n, new(big.Int).Abs(big.NewInt(q[0]))).Cmp(d.Mul(d, big.NewInt(q[1]))) == 0, q)
	}
}

func TestRationalValuationInputName(t *testing.T) {
	for _, num := range []*big.Int{nil, new(big.Int).Lsh(big.NewInt(1), 127)} {
		_, err := RationalValuation(5, num, big.NewInt(1))
		convertCheck(t, errorOK("InvalidInput:num", err), err)
	}
}
