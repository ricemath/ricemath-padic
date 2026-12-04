//go:build cgo

package padiccgo

import (
	"errors"
	"fmt"
	"math/big"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"sync"
	"testing"

	padic "github.com/ricemath/ricemath-padic-rust/go"
	"github.com/ricemath/ricemath-padic-rust/go/internal/fixture"
)

func must[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}

func integer(s string) *big.Int {
	n, ok := new(big.Int).SetString(s, 10)
	if !ok {
		panic(s)
	}
	return n
}
func unsigned(s string) uint64 { return must(strconv.ParseUint(s, 10, 64)) }
func fields(s string) []string {
	if s == "-" {
		return nil
	}
	return strings.Split(s, ";")
}

func value(p uint64, s string) Padic {
	body, q, other := strings.Cut(s, "@")
	if other {
		p = unsigned(q)
	}
	a := strings.Split(body, ":")
	v := must(strconv.ParseInt(a[0], 10, 32))
	if v < -1<<31 || v > 1<<31-1 {
		panic("valuation outside int32")
	}
	return must(padic.NewPadic(p, int32(v), unsigned(a[1]), uint32(unsigned(a[2])&0xffffffff)))
}

func text(v any) string {
	if x, ok := v.(Padic); ok {
		return fmt.Sprintf("%d:%d:%d", x.Valuation(), x.Unit(), x.Precision())
	}
	if x, ok := v.(bool); ok {
		if x {
			return "1"
		}
		return "0"
	}
	return fmt.Sprint(v)
}

func scalar(t reflect.Type, s string) any {
	n := integer(s)
	r := reflect.New(t).Elem()
	if t.Kind() == reflect.Int32 || t.Kind() == reflect.Int64 {
		r.SetInt(n.Int64())
	} else {
		r.SetUint(n.Uint64())
	}
	return r.Interface()
}

// inputs follows the exact.tsv argument order, which differs for polynomial arrays.
func inputs(f any, p uint64, a []string) []reflect.Value {
	typ := reflect.TypeOf(f)
	in := make([]reflect.Value, 0, typ.NumIn())
	if typ.In(0).Kind() == reflect.Uint64 {
		in = append(in, reflect.ValueOf(p))
	}
	for len(in) < typ.NumIn() {
		t := typ.In(len(in))
		var v any
		switch t {
		case reflect.TypeFor[*Padic]():
			x := value(p, a[0])
			v = &x
			a = a[1:]
		case reflect.TypeFor[*big.Int]():
			v = integer(a[0])
			a = a[1:]
		case reflect.TypeFor[[]int64]():
			skip := typ.NumIn() - len(in) - 1
			c := make([]int64, len(a)-skip)
			for i, s := range a[skip:] {
				c[i] = must(strconv.ParseInt(s, 10, 64))
			}
			v = c
			a = a[:skip]
		case reflect.TypeFor[[]uint64]():
			if len(in) == typ.NumIn()-1 && typ.NumOut() == 2 && typ.Out(0) == reflect.TypeFor[Padic]() {
				ds := make([]uint64, len(a))
				for i, s := range a {
					ds[i] = unsigned(s)
				}
				v = ds
				a = nil
			} else {
				v = make([]uint64, unsigned(a[0]))
				a = a[1:]
			}
		case reflect.TypeFor[[]Padic]():
			v = make([]Padic, unsigned(a[0]))
			a = a[1:]
		default:
			v = scalar(t, a[0])
			a = a[1:]
		}
		in = append(in, reflect.ValueOf(v))
	}
	return in
}

func evaluate(f any, in []reflect.Value) ([]string, error) {
	out := reflect.ValueOf(f).Call(in)
	last := out[len(out)-1]
	if last.Type().Implements(reflect.TypeFor[error]()) {
		out = out[:len(out)-1]
		if !last.IsNil() {
			return nil, last.Interface().(error)
		}
	}
	result := make([]string, 0, len(out))
	if len(out) == 1 && out[0].Kind() == reflect.Int {
		n := int(out[0].Int())
		for _, x := range in {
			if x.Kind() == reflect.Slice {
				result = result[:0]
				for i := 0; i < n; i++ {
					result = append(result, text(x.Index(i).Interface()))
				}
			}
		}
		return result, nil
	}
	for _, x := range out {
		result = append(result, text(x.Interface()))
	}
	return result, nil
}

func errorText(err error) string {
	if err == nil {
		return "-"
	}
	var invalid *padic.InvalidInputError
	if errors.As(err, &invalid) {
		return "InvalidInput:" + invalid.Name
	}
	var noValue *padic.NoValueError
	if errors.As(err, &noValue) {
		return "NoValue"
	}
	return err.Error()
}

func TestAgreement(t *testing.T) {
	table := must(fixture.Read("../../tests/fixtures/exact.tsv"))
	counts := make(map[string]int)
	equal := 0
	for _, r := range table.Rows {
		name := r[table.Col("function")]
		op, ok := operations[name]
		if !ok {
			t.Fatalf("unwrapped fixture function %s", name)
		}
		p, a := unsigned(r[table.Col("p")]), fields(r[table.Col("args")])
		cg, ce := evaluate(op[0], inputs(op[0], p, a))
		pure, pe := evaluate(op[1], inputs(op[1], p, a))
		want := r[table.Col("error")]
		if errorText(ce) != want || errorText(pe) != want {
			t.Fatalf("%s %s: cgo %v; Go %v; want %s", name, r[table.Col("case")], ce, pe, want)
		}
		counts[name]++
		if want != "-" {
			continue
		}
		for _, col := range []string{"o", "x"} {
			expected := r[table.Col(col)]
			if expected != "-" && (!slices.Equal(cg, fields(expected)) || !slices.Equal(pure, fields(expected))) {
				t.Fatalf("%s %s: cgo %v Go %v want %s", name, r[table.Col("case")], cg, pure, expected)
			}
		}
		equal++
	}
	if len(counts) != 26 {
		t.Fatalf("covered %d fixture functions", len(counts))
	}
	t.Logf("equal-bit value rows: %d; total rows: %d", equal, len(table.Rows))
}

func TestConcurrentDetails(t *testing.T) {
	var group sync.WaitGroup
	for i := range 8 {
		group.Add(1)
		go func() {
			defer group.Done()
			for j := range 50 {
				n := big.NewInt(int64(i + j + 1))
				got, err := FromInteger(5, n, 6)
				want, we := padic.FromInteger(5, n, 6)
				if got != want || errorText(err) != errorText(we) {
					t.Errorf("worker %d: %v", i, err)
				}
				c := []struct {
					p    uint64
					val  int32
					unit uint64
					prec uint32
				}{{4, 0, 1, 1}, {5, 1<<31 - 1, 1, 1}, {5, 0, 1, 0}, {5, 0, 5, 1}}[i%4]
				_, err = NewPadic(c.p, c.val, c.unit, c.prec)
				_, we = padic.NewPadic(c.p, c.val, c.unit, c.prec)
				if errorText(err) != errorText(we) {
					t.Errorf("worker %d: %v", i, err)
				}
				_, err = Valuation(5, big.NewInt(0))
				var detail *padic.NoValueError
				if !errors.As(err, &detail) {
					t.Errorf("worker %d: %v", i, err)
				}
			}
		}()
	}
	group.Wait()
}

func benchmark(b *testing.B, name string, which int) {
	table := must(fixture.Read("../../tests/fixtures/exact.tsv"))
	f := operations[name][which]
	for _, r := range table.Rows {
		if r[table.Col("function")] == name && r[table.Col("error")] == "-" {
			in := inputs(f, unsigned(r[table.Col("p")]), fields(r[table.Col("args")]))
			x := in[0].Interface().(*Padic)
			switch op := f.(type) {
			case func(*Padic) (Padic, error):
				b.ResetTimer()
				for range b.N {
					if _, err := op(x); err != nil {
						b.Fatal(err)
					}
				}
			case func(*Padic, *Padic) (Padic, error):
				y := in[1].Interface().(*Padic)
				b.ResetTimer()
				for range b.N {
					if _, err := op(x, y); err != nil {
						b.Fatal(err)
					}
				}
			default:
				b.Fatal("unsupported benchmark")
			}
			return
		}
	}
	b.Fatal("missing benchmark row")
}
func BenchmarkLogGo(b *testing.B)  { benchmark(b, "log", 1) }
func BenchmarkLogCgo(b *testing.B) { benchmark(b, "log", 0) }
func BenchmarkAddGo(b *testing.B)  { benchmark(b, "add", 1) }
func BenchmarkAddCgo(b *testing.B) { benchmark(b, "add", 0) }

var operations = map[string][2]any{
	"valuation":           {Valuation, padic.Valuation},
	"rational_valuation":  {RationalValuation, padic.RationalValuation},
	"factorial_valuation": {FactorialValuation, padic.FactorialValuation},
	"binomial_valuation":  {BinomialValuation, padic.BinomialValuation},
	"padic_abs":           {PadicAbs, padic.PadicAbs},
	"from_integer":        {FromInteger, padic.FromInteger},
	"from_rational":       {FromRational, padic.FromRational},
	"add":                 {Add, padic.Add},
	"sub":                 {Sub, padic.Sub},
	"neg":                 {Neg, padic.Neg},
	"mul":                 {Mul, padic.Mul},
	"div":                 {Div, padic.Div},
	"inverse":             {Inverse, padic.Inverse},
	"pow":                 {Pow, padic.Pow},
	"digits":              {Digits, padic.Digits},
	"from_digits":         {FromDigits, padic.FromDigits},
	"to_rational":         {ToRational, padic.ToRational},
	"roots_mod_p":         {RootsModP, padic.RootsModP},
	"hensel_lift":         {HenselLift, padic.HenselLift},
	"simple_roots":        {SimpleRoots, padic.SimpleRoots},
	"sqrt":                {Sqrt, padic.Sqrt},
	"is_square":           {IsSquare, padic.IsSquare},
	"teichmuller":         {Teichmuller, padic.Teichmuller},
	"log":                 {Log, padic.Log},
	"exp":                 {Exp, padic.Exp},
	"morita_gamma":        {MoritaGamma, padic.MoritaGamma},
}
