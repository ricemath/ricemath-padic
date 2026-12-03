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
