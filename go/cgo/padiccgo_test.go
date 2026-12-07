//go:build cgo

package padiccgo

import (
	"errors"
	"fmt"
	"io/fs"
	"math/big"
	"os"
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
	if x, ok := v.(Vertex); ok {
		return fmt.Sprintf("%d:%d", x.Index, x.Valuation)
	}
	if x, ok := v.(RootValuation); ok {
		return fmt.Sprintf("%d:%d:%d", x.Numerator, x.Denominator, x.Count)
	}
	if b, ok := map[string]string{"true": "1", "false": "0"}[fmt.Sprint(v)]; ok {
		return b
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
			err, ok := last.Interface().(error)
			if !ok {
				panic("last result does not hold an error")
			}
			return nil, err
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
	equal := 0
	for _, r := range table.Rows {
		name := r[table.Col("function")]
		op := operations[name]
		p, a := unsigned(r[table.Col("p")]), fields(r[table.Col("args")])
		cg, ce := evaluate(op[0], inputs(op[0], p, a))
		pure, pe := evaluate(op[1], inputs(op[1], p, a))
		want := r[table.Col("error")]
		if errorText(ce) != want || errorText(pe) != want {
			t.Fatalf("%s %s: cgo %v; Go %v; want %s", name, r[table.Col("case")], ce, pe, want)
		}
		if want != "-" {
			continue
		}
		for _, col := range []string{"o", "x"} {
			expected := r[table.Col(col)]
			if (col == "o" || expected != "-") && (!slices.Equal(cg, fields(expected)) || !slices.Equal(pure, fields(expected))) {
				t.Fatalf("%s %s: cgo %v Go %v want %s", name, r[table.Col("case")], cg, pure, expected)
			}
		}
		equal++
	}

	t.Logf("equal-bit value rows: %d; total rows: %d", equal, len(table.Rows))
}

// TestInvalidInputs checks typed errors and validation order at the C boundary.
func TestInvalidInputs(t *testing.T) {
	tooBig := new(big.Int).Lsh(big.NewInt(1), 127)
	for _, tc := range []struct {
		name      string
		cgo, pure func() error
	}{
		{"integer nil", func() error { _, e := FromInteger(5, nil, 1); return e }, func() error { _, e := padic.FromInteger(5, nil, 1); return e }},
		{"integer overflow", func() error { _, e := Valuation(5, tooBig); return e }, func() error { _, e := padic.Valuation(5, tooBig); return e }},
		{"prime first", func() error { _, e := FromInteger(4, nil, 0); return e }, func() error { _, e := padic.FromInteger(4, nil, 0); return e }},
		{"rational numerator first", func() error { _, e := FromRational(5, nil, nil, 1); return e }, func() error { _, e := padic.FromRational(5, nil, nil, 1); return e }},
		{"valuation denominator first", func() error { _, e := RationalValuation(5, nil, nil); return e }, func() error { _, e := padic.RationalValuation(5, nil, nil); return e }},
		{"absolute denominator first", func() error { _, _, e := PadicAbs(5, nil, big.NewInt(0)); return e }, func() error { _, _, e := padic.PadicAbs(5, nil, big.NewInt(0)); return e }},
	} {
		t.Run(tc.name, func(t *testing.T) {
			got, want := tc.cgo(), tc.pure()
			var cg, pure *padic.InvalidInputError
			if !errors.As(got, &cg) || !errors.As(want, &pure) || *cg != *pure {
				t.Fatalf("cgo %v; Go %v", got, want)
			}
		})
	}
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
				c := [][4]uint64{{4, 0, 1, 1}, {5, 1<<30 + 1, 1, 1}, {5, 0, 1, 0}, {5, 0, 5, 1}}[i%4]
				_, err = NewPadic(c[0], int32(c[1]&0x7fffffff), c[2], uint32(c[3]&0xffffffff))
				_, we = padic.NewPadic(c[0], int32(c[1]&0x7fffffff), c[2], uint32(c[3]&0xffffffff))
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

var (
	benchmarkValue Padic
	benchmarkError error
)

func benchmark(b *testing.B, name string, which int) {
	table := must(fixture.Read("../../tests/fixtures/exact.tsv"))
	f := operations[name][which]
	for _, r := range table.Rows {
		if r[table.Col("function")] != name || r[table.Col("error")] != "-" {
			continue
		}
		in := inputs(f, unsigned(r[table.Col("p")]), fields(r[table.Col("args")]))
		x, ok := in[0].Interface().(*Padic)
		if !ok {
			b.Fatal("first argument is not a *Padic")
		}
		switch op := f.(type) {
		case func(*Padic) (Padic, error):
			b.ResetTimer()
			for range b.N {
				benchmarkValue, benchmarkError = op(x)
			}
		case func(*Padic, *Padic) (Padic, error):
			y, okY := in[1].Interface().(*Padic)
			if !okY {
				b.Fatal("second argument is not a *Padic")
			}
			b.ResetTimer()
			for range b.N {
				benchmarkValue, benchmarkError = op(x, y)
			}
		default:
			b.Fatal("unsupported benchmark")
		}
		if benchmarkError != nil {
			b.Fatal(benchmarkError)
		}
		return
	}
	b.Fatal("missing benchmark row")
}
func BenchmarkLogGo(b *testing.B)  { benchmark(b, "log", 1) }
func BenchmarkLogCgo(b *testing.B) { benchmark(b, "log", 0) }
func BenchmarkAddGo(b *testing.B)  { benchmark(b, "add", 1) }
func BenchmarkAddCgo(b *testing.B) { benchmark(b, "add", 0) }

var operations = map[string][2]any{
	"valuation": {Valuation, padic.Valuation}, "rational_valuation": {RationalValuation, padic.RationalValuation}, "factorial_valuation": {FactorialValuation, padic.FactorialValuation}, "binomial_valuation": {BinomialValuation, padic.BinomialValuation},
	"padic_abs": {PadicAbs, padic.PadicAbs}, "from_integer": {FromInteger, padic.FromInteger}, "from_rational": {FromRational, padic.FromRational}, "add": {Add, padic.Add},
	"sub": {Sub, padic.Sub}, "neg": {Neg, padic.Neg}, "mul": {Mul, padic.Mul}, "div": {Div, padic.Div},
	"inverse": {Inverse, padic.Inverse}, "pow": {Pow, padic.Pow}, "digits": {Digits, padic.Digits}, "from_digits": {FromDigits, padic.FromDigits},
	"to_rational": {ToRational, padic.ToRational}, "roots_mod_p": {RootsModP, padic.RootsModP}, "hensel_lift": {HenselLift, padic.HenselLift}, "simple_roots": {SimpleRoots, padic.SimpleRoots},
	"sqrt": {Sqrt, padic.Sqrt}, "is_square": {IsSquare, padic.IsSquare}, "teichmuller": {Teichmuller, padic.Teichmuller}, "log": {Log, padic.Log},
	"exp": {Exp, padic.Exp}, "morita_gamma": {MoritaGamma, padic.MoritaGamma},
	// The families below are replayed from tests/data and the fresh draw only.
	"hensel_lift_general": {HenselLiftGeneral, padic.HenselLiftGeneral}, "roots_in_zp": {RootsInZp, padic.RootsInZp},
	"newton_polygon": {NewtonPolygon, padic.NewtonPolygon}, "root_valuations": {RootValuations, padic.RootValuations},
	"mahler_coefficients": {MahlerCoefficients, padic.MahlerCoefficients}, "mahler_values": {MahlerValues, padic.MahlerValues},
	"hilbert_symbol": {HilbertSymbol, padic.HilbertSymbol}, "square_class": {SquareClass, padic.SquareClass},
	"form_discriminant": {FormDiscriminant, padic.FormDiscriminant}, "hasse_invariant": {HasseInvariant, padic.HasseInvariant},
	"is_isotropic": {IsIsotropic, padic.IsIsotropic}, "unit_power": {UnitPower, padic.UnitPower},
	"principal_unit": {PrincipalUnit, padic.PrincipalUnit}, "principal_root": {PrincipalRoot, padic.PrincipalRoot},
	"nth_root": {NthRoot, padic.NthRoot}, "is_nth_power": {IsNthPower, padic.IsNthPower}, "nth_root_count": {NthRootCount, padic.NthRootCount},
	"factorial_unit": {FactorialUnit, padic.FactorialUnit}, "factorial_padic": {FactorialPadic, padic.FactorialPadic},
	"binomial_padic": {BinomialPadic, padic.BinomialPadic},
}

// list splits a ';' or ',' list; "-" and "" are the empty list.
func list(s string) []string {
	if s == "-" || s == "" {
		return nil
	}
	return strings.FieldsFunc(s, func(r rune) bool { return r == ';' || r == ',' })
}

func coefficients(s string) []int64 {
	items := list(s)
	c := make([]int64, 0, len(items))
	for _, x := range items {
		c = append(c, must(strconv.ParseInt(x, 10, 64)))
	}
	return c
}

func padics(p uint64, s string) []Padic {
	items := list(s)
	xs := make([]Padic, 0, len(items))
	for _, x := range items {
		xs = append(xs, value(p, x))
	}
	return xs
}

// representatives turns each "v:u:k" result into the integer u*p^v.
func representatives(p uint64, out []string) []string {
	for i, s := range out {
		a := strings.Split(s, ":")
		pow := new(big.Int).Exp(new(big.Int).SetUint64(p), big.NewInt(must(strconv.ParseInt(a[0], 10, 64))), nil)
		out[i] = pow.Mul(pow, integer(a[1])).String()
	}
	return out
}

// dispatch calls the cgo (which 0) or pure Go (which 1) function with the argument order of
// tests/sverif/generated/fresh_points.tsv: lists are one argument split by ','.
func dispatch(which int, name string, p uint64, a []string) ([]string, error) {
	op, ok := operations[name]
	if !ok {
		panic("unknown function " + name)
	}
	f := op[which]
	call := func(args ...any) ([]string, error) {
		in := make([]reflect.Value, len(args))
		for i, x := range args {
			in[i] = reflect.ValueOf(x)
		}
		return evaluate(f, in)
	}
	small := func(s string) uint32 { return uint32(unsigned(s) & 0xffffffff) }
	switch name {
	case "roots_mod_p":
		return call(p, coefficients(a[0]), make([]uint64, unsigned(a[1])))
	case "hensel_lift":
		return call(p, coefficients(a[0]), unsigned(a[1]), small(a[2]))
	case "hensel_lift_general":
		return call(p, coefficients(a[0]), unsigned(a[1]), small(a[2]), small(a[3]))
	case "simple_roots":
		return call(p, coefficients(a[0]), small(a[1]), make([]Padic, unsigned(a[2])))
	case "roots_in_zp":
		out, err := call(p, coefficients(a[0]), small(a[1]), make([]Padic, unsigned(a[2])))
		return representatives(p, out), err
	case "newton_polygon":
		return call(p, coefficients(a[0]), make([]Vertex, unsigned(a[1])))
	case "root_valuations":
		return call(p, coefficients(a[0]), make([]RootValuation, unsigned(a[1])))
	case "mahler_coefficients", "mahler_values":
		return call(padics(p, a[0]), make([]Padic, unsigned(a[1])))
	case "form_discriminant", "hasse_invariant", "is_isotropic":
		return call(padics(p, a[0]))
	}
	return evaluate(f, inputs(f, p, a))
}

// dataRow is one replay case: arguments in the dispatch order, the error, and the expected
// columns (the first is always compared, a later "-" is not compared).
type dataRow struct {
	name   string
	p      uint64
	args   []string
	err    string
	wants  []string
	reprOK bool
}

var forms = map[string]bool{"form_discriminant": true, "hasse_invariant": true, "is_isotropic": true}

// dataRows converts one line of a tests/data file to a dataRow; the layout is per file.
var dataRows = map[string]func(a []string) dataRow{
	"factorial.tsv": func(a []string) dataRow {
		args := []string{a[2], a[4]}
		if a[0] == "binomial_padic" {
			args = []string{a[2], a[3], a[4]}
		}
		return dataRow{a[0], unsigned(a[1]), args, a[5], a[6:], false}
	},
	"general_hensel.tsv": henselRow, "newton.tsv": henselRow, "roots_in_zp.tsv": henselRow,
	"hilbert.tsv":        func(a []string) dataRow { return quadraticRow(a[0], a[2], a[3], a[4], a[5:]) },
	"quadratic_form.tsv": func(a []string) dataRow { return quadraticRow(a[0], a[1], a[2], a[3], a[4:]) },
	"mahler.tsv": func(a []string) dataRow {
		return dataRow{a[0], unsigned(a[2]), []string{a[4], a[3]}, a[5], a[6:], false}
	},
	"nth_root.tsv": powerRow, "unit_power.tsv": powerRow,
}

// henselRow: function case p coefficients <arguments> error o.
func henselRow(a []string) dataRow {
	e := len(a) - 2
	return dataRow{a[0], unsigned(a[2]), append([]string{a[3]}, a[4:e]...), a[e], a[e+1:], a[0] == "hensel_lift_general"}
}

// quadraticRow: function [case] p values error o [s x].
func quadraticRow(name, p, values, err string, wants []string) dataRow {
	args := list(values)
	if forms[name] {
		args = []string{strings.Join(args, ",")}
		if len(list(values)) == 0 {
			args = []string{"-"}
		}
	}
	return dataRow{name, unsigned(p), args, err, wants, false}
}

// powerRow: function case p x n error o.
func powerRow(a []string) dataRow {
	args := []string{a[3], a[4]}
	switch a[0] {
	case "principal_unit":
		args = args[:1]
	case "nth_root_count":
		args = args[1:]
	}
	return dataRow{a[0], unsigned(a[2]), args, a[5], a[6:], false}
}

func errorMatches(want string, err error) bool {
	got := errorText(err)
	return got == want || want != "-" && strings.HasPrefix(got, want+":")
}

// replayRow runs both surfaces and compares them with each other and with the expected text.
func replayRow(t *testing.T, where string, r *dataRow) {
	t.Helper()
	cg, ce := dispatch(0, r.name, r.p, r.args)
	pure, pe := dispatch(1, r.name, r.p, r.args)
	if !errorMatches(r.err, ce) || !errorMatches(r.err, pe) {
		t.Fatalf("%s: cgo %v; Go %v; want %s", where, ce, pe, r.err)
	}
	if r.err != "-" {
		return
	}
	if r.reprOK {
		cg, pure = representatives(r.p, cg), representatives(r.p, pure)
	}
	if !slices.Equal(cg, pure) {
		t.Fatalf("%s: cgo %v differs from Go %v", where, cg, pure)
	}
	for i, w := range r.wants {
		if i > 0 && w == "-" {
			continue
		}
		want := list(w)
		for j, s := range want {
			if b, ok := map[string]string{"true": "1", "false": "0"}[s]; ok {
				want[j] = b
			}
		}
		if !slices.Equal(cg, want) {
			t.Fatalf("%s: cgo %v; want %s", where, cg, w)
		}
	}
}

func dataLines(t *testing.T, dir, name string) [][]string {
	t.Helper()
	body := must(fs.ReadFile(os.DirFS(dir), name))
	var rows [][]string
	for _, line := range strings.Split(strings.TrimSuffix(string(body), "\n"), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function\t") {
			continue
		}
		rows = append(rows, strings.Split(line, "\t"))
	}
	return rows
}

// TestDataReplay replays every file of tests/data through cgo and pure Go with exact equality.
func TestDataReplay(t *testing.T) {
	entries := must(os.ReadDir("../../tests/data"))
	files := 0
	for _, e := range entries {
		if e.IsDir() || !strings.HasSuffix(e.Name(), ".tsv") {
			continue
		}
		row, ok := dataRows[e.Name()]
		if !ok {
			t.Fatalf("tests/data/%s has no replay layout", e.Name())
		}
		lines := dataLines(t, "../../tests/data", e.Name())
		if len(lines) == 0 {
			t.Fatalf("tests/data/%s has no rows", e.Name())
		}
		for _, a := range lines {
			rr := row(a)
			replayRow(t, e.Name()+" "+strings.Join(a, " "), &rr)
		}
		t.Logf("tests/data/%s: %d rows equal", e.Name(), len(lines))
		files++
	}
	if files != len(dataRows) {
		t.Fatalf("replayed %d tests/data files; layouts %d", files, len(dataRows))
	}
}

// TestFreshPointsReplay replays tests/sverif/generated/fresh_points.tsv with exact equality.
func TestFreshPointsReplay(t *testing.T) {
	lines := dataLines(t, "../../tests/sverif/generated", "fresh_points.tsv")
	if len(lines) == 0 {
		t.Fatal("fresh_points.tsv has no rows")
	}
	for _, a := range lines {
		if len(a) != 7 {
			t.Fatalf("bad fresh row %v", a)
		}
		args := strings.Split(a[3], ";")
		if a[3] == "-" {
			args = nil
		}
		replayRow(t, "fresh_points.tsv "+strings.Join(a, " "), &dataRow{a[0], unsigned(a[2]), args, a[4], a[5:], false})
	}
	t.Logf("fresh_points.tsv: %d rows equal", len(lines))
}
