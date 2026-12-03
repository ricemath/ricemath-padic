package padic

import (
	"math/big"
	"reflect"
	"testing"
)

// evaluate uses the public API registry, sharing argument parsing across all fixture routes.
func evaluate(name string, p uint64, args []string) ([]string, error) {
	f := reflect.ValueOf(ports[name])
	inputs := make([]reflect.Value, 0, f.Type().NumIn())
	if f.Type().In(0).Kind() == reflect.Uint64 {
		inputs = append(inputs, reflect.ValueOf(p))
	}
	for _, a := range args {
		typ := f.Type().In(len(inputs))
		var v any
		switch typ {
		case reflect.TypeFor[*Padic]():
			x := parsePadic(p, a)
			v = &x
		case reflect.TypeFor[*big.Int]():
			v = parseInt(a)
		case reflect.TypeFor[uint32]():
			v = convertPrecision(a)
		default:
			v = parseUint(a)
		}
		inputs = append(inputs, reflect.ValueOf(v))
	}
	out := f.Call(inputs)
	if err, ok := out[len(out)-1].Interface().(error); ok {
		return nil, err
	}
	result := []string{}
	for _, v := range out[:len(out)-1] {
		if x, ok := v.Interface().(Padic); ok {
			result = append(result, show(x)...)
		} else {
			result = append(result, one(v.Interface())...)
		}
	}
	return result, nil
}

func TestValuationRationalValuationFactorialValuationBinomialValuationPadicAbsLogExpMoritaGammaReplay(t *testing.T) {
	total := 0
	for name, rows := range map[string]int{"valuation": 93, "rational_valuation": 44, "factorial_valuation": 62, "binomial_valuation": 55, "padic_abs": 44, "log": 99, "exp": 112, "morita_gamma": 119} {
		r := replay(t, name, func(p uint64, a []string) ([]string, error) { return evaluate(name, p, a) })
		t.Logf("exact.tsv %s: %+v", name, r)
		convertCheck(t, r.Rows == rows && r.WorstError == 0, r)
		total += r.Rows
	}
	convertCheck(t, total == 628, total)
	for _, n := range []*big.Int{nil, new(big.Int).Lsh(big.NewInt(1), 127)} {
		_, err := RationalValuation(5, n, big.NewInt(1))
		convertCheck(t, errorOK("InvalidInput:num", err), err)
	}
}

func TestValuationIdentities(t *testing.T) {
	for _, p := range []uint64{2, 3, 5, 7} {
		for a := int64(1); a < 60; a++ {
			for _, b := range []int64{1, 6, 25, 98, 1024} {
				va, vb := fixtureValue(Valuation(p, big.NewInt(a))), fixtureValue(Valuation(p, big.NewInt(b)))
				convertCheck(t, fixtureValue(Valuation(p, big.NewInt(a*b))) == va+vb, [2]int64{a, b})
				vs := fixtureValue(Valuation(p, big.NewInt(a+b)))
				convertCheck(t, vs >= min(va, vb) && (va == vb || vs == min(va, vb)), [2]int64{a, b})
			}
		}
	}
	for _, fraction := range [][2]int64{{360, 7}, {-2, 1225}, {49, 30}} {
		num, den := big.NewInt(fraction[0]), big.NewInt(fraction[1])
		n, d := big.NewInt(1), big.NewInt(1)
		for _, p := range []uint64{2, 3, 5, 7} {
			a, b, err := PadicAbs(p, num, den)
			convertCheck(t, err == nil, err)
			n.Mul(n, a)
			d.Mul(d, b)
		}
		convertCheck(t, n.Mul(n, new(big.Int).Abs(num)).Cmp(d.Mul(d, den)) == 0, fraction)
	}
}

func TestFactorialValuationAndBinomialValuation(t *testing.T) {
	factorial := big.NewInt(1)
	for n := int64(1); n <= 30; n++ {
		factorial.Mul(factorial, big.NewInt(n))
		for _, p := range []uint64{2, 3, 5, 7, 11, 13} {
			q, prime, remainder, want := new(big.Int).Set(factorial), new(big.Int).SetUint64(p), new(big.Int), uint64(0)
			for remainder.Mod(q, prime).Sign() == 0 {
				q.Quo(q, prime)
				want++
			}
			convertCheck(t, fixtureValue(FactorialValuation(p, uint64(n))) == want, []any{n, p})
			for k := int64(0); k <= n; k++ {
				left := fixtureValue(BinomialValuation(p, uint64(n), uint64(k)))
				right := fixtureValue(BinomialValuation(p, uint64(n), uint64(n)-uint64(k)))
				convertCheck(t, left == right, []any{n, k, p})
			}
		}
	}
	convertCheck(t, fixtureValue(FactorialValuation(2, ^uint64(0))) == ^uint64(0)-64, "u64 boundary")
}
