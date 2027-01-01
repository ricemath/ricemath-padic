package padic

import (
	"math"
	"errors"
	"fmt"
	"math/big"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/padic/internal/fixture"
)

func fields(text string) []string {
	if text == "-" {
		return []string{}
	}
	return strings.Split(text, ";")
}

func parseInt(field string) *big.Int {
	n, ok := new(big.Int).SetString(field, 10)
	limit := new(big.Int).Lsh(big.NewInt(1), 127)
	if !ok || n.Cmp(new(big.Int).Neg(limit)) < 0 || n.Cmp(new(big.Int).Sub(limit, big.NewInt(1))) > 0 {
		panic("bad integer: " + field)
	}
	return n
}

func fixtureValue[T any](value T, err error) T {
	if err != nil {
		panic(err)
	}
	return value
}

func parseUint(field string) uint64 { return fixtureValue(strconv.ParseUint(field, 10, 64)) }

func parsePadic(p uint64, field string) Padic {
	body, q, other := strings.Cut(field, "@")
	if other {
		p = parseUint(q)
	}
	parts := strings.Split(body, ":")
	if len(parts) != 3 {
		panic("bad p-adic value: " + field)
	}
	v, err := strconv.ParseInt(parts[0], 10, 32)
	if err != nil {
		panic(err)
	}
	r, err := strconv.ParseUint(parts[2], 10, 32)
	if err != nil {
		panic(err)
	}
	return fixtureValue(NewPadic(p, int32(v), parseUint(parts[1]), uint32(r)))
}

func show(x Padic) []string {
	return []string{fmt.Sprintf("%d:%d:%d", x.Valuation(), x.Unit(), x.Precision())}
}

func one(v any) []string {
	text := fmt.Sprint(v)
	if b, ok := map[string]string{"true": "1", "false": "0"}[text]; ok {
		text = b
	}
	return []string{text}
}

func pair(a, b any) []string { return []string{fmt.Sprint(a), fmt.Sprint(b)} }

type replayTesting interface {
	Errorf(string, ...any)
}

func finish(t replayTesting, failures []string) {
	if len(failures) != 0 {
		t.Errorf("failed rows: %d\n%s", len(failures), strings.Join(failures, "\n"))
	}
}

// replayReport uses exact equality: WorstError is 0 for success, 1 for failure.
type replayReport struct {
	Rows, ErrorRows, XRows int
	WorstError             uint64
}

func errorOK(want string, got error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var invalid *InvalidInputError
		return errors.As(got, &invalid) && invalid.Name == name
	}
	return want == "NoValue" && errors.Is(got, ErrNoValue)
}

// replay checks exact field-count and text equality against O and available X.
// Error rows check variant and input name; no rows is a failure.
func replay(t replayTesting, function string, f func(uint64, []string) ([]string, error)) replayReport {
	report := replayReport{}
	table := fixtureValue(fixture.Read("testdata/fixtures/exact.tsv"))
	cf, cc, cp, ca := table.Col("function"), table.Col("case"), table.Col("p"), table.Col("args")
	ce, co, cx := table.Col("error"), table.Col("o"), table.Col("x")
	if cf < 0 || cc < 0 || cp < 0 || ca < 0 || ce < 0 || co < 0 || cx < 0 {
		panic("exact.tsv: missing column")
	}
	var failures []string
	for _, r := range table.Rows {
		if r[cf] != function {
			continue
		}
		report.Rows++
		at := fmt.Sprintf("%s case=%s p=%s args=%s", function, r[cc], r[cp], r[ca])
		got, err := f(parseUint(r[cp]), fields(r[ca]))
		if r[ce] != "-" {
			report.ErrorRows++
			if !errorOK(r[ce], err) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v (%v)", at, r[ce], got, err))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: expected a value, got the error %v", at, err))
			continue
		}
		for i, col := range []int{co, cx} {
			if i == 1 {
				if r[col] == "-" {
					continue
				}
				report.XRows++
			}
			if !slices.Equal(got, fields(r[col])) {
				failures = append(failures, fmt.Sprintf("%s: route %s: got %v, want %s", at, []string{"O", "X"}[i], got, r[col]))
			}
		}
	}
	if report.Rows == 0 {
		failures = append(failures, "exact.tsv: no rows of "+function)
	}
	if len(failures) > 0 {
		report.WorstError = 1
	}
	finish(t, failures)
	return report
}

func replayPadic(t replayTesting, name string, f any) replayReport {
	return replay(t, name, func(p uint64, args []string) ([]string, error) {
		x := parsePadic(p, args[0])
		var y Padic
		var err error
		switch op := f.(type) {
		case func(*Padic) Padic:
			y = op(&x)
		case func(*Padic) (Padic, error):
			y, err = op(&x)
		case func(*Padic, *Padic) (Padic, error):
			b := parsePadic(p, args[1])
			y, err = op(&x, &b)
		case func(*Padic, int64) (Padic, error):
			e := parseInt(args[1])
			if !e.IsInt64() {
				panic("exponent does not fit int64")
			}
			y, err = op(&x, e.Int64())
		default:
			panic("unsupported replay argument shape")
		}
		return show(y), err
	})
}

func parseU32(field string) uint32 {
	n := fixtureValue(strconv.ParseUint(field, 10, 32))
	if n > math.MaxUint32 {
		panic("bad uint32: " + field)
	}
	return uint32(n)
}

func parseI32(field string) int32 {
	n := fixtureValue(strconv.ParseInt(field, 10, 32))
	if n > math.MaxInt32 || n < math.MinInt32 {
		panic("bad int32: " + field)
	}
	return int32(n)
}

func intList(text string) []int64 {
	parts := strings.Split(text, ",")
	out := make([]int64, 0, len(parts))
	for _, s := range parts {
		out = append(out, fixtureValue(strconv.ParseInt(s, 10, 64)))
	}
	return out
}

func padicList(p uint64, text string) []Padic {
	parts := strings.Split(text, ",")
	out := make([]Padic, 0, len(parts))
	for _, s := range parts {
		out = append(out, parsePadic(p, s))
	}
	return out
}

func uintRows(xs []uint64) []string {
	rows := make([]string, 0, len(xs))
	for _, d := range xs {
		rows = append(rows, fmt.Sprint(d))
	}
	return rows
}

func joined(rows []string) []string {
	if len(rows) == 0 {
		return []string{"-"}
	}
	return []string{strings.Join(rows, ";")}
}

func padicRows(xs []Padic) []string {
	rows := make([]string, 0, len(xs))
	for i := range xs {
		rows = append(rows, show(xs[i])...)
	}
	return rows
}

func unary(p uint64, a []string, f func(*Padic) (Padic, error)) (string, error) {
	x := parsePadic(p, a[0])
	y, err := f(&x)
	return strings.Join(show(y), ""), err
}

// freshScalar runs the functions of the fresh draw that take integer arguments.
func freshScalar(name string, p uint64, a []string) (string, error) {
	switch name {
	case "valuation":
		v, err := Valuation(p, parseInt(a[0]))
		return fmt.Sprint(v), err
	case "rational_valuation":
		v, err := RationalValuation(p, parseInt(a[0]), parseInt(a[1]))
		return fmt.Sprint(v), err
	case "factorial_valuation":
		v, err := FactorialValuation(p, parseUint(a[0]))
		return fmt.Sprint(v), err
	case "binomial_valuation":
		v, err := BinomialValuation(p, parseUint(a[0]), parseUint(a[1]))
		return fmt.Sprint(v), err
	case "nth_root_count":
		v, err := NthRootCount(p, parseUint(a[0]))
		return fmt.Sprint(v), err
	case "from_integer":
		y, err := FromInteger(p, parseInt(a[0]), parseU32(a[1]))
		return strings.Join(show(y), ""), err
	case "from_rational":
		y, err := FromRational(p, parseInt(a[0]), parseInt(a[1]), parseU32(a[2]))
		return strings.Join(show(y), ""), err
	case "teichmuller":
		y, err := Teichmuller(p, parseUint(a[0]), parseU32(a[1]))
		return strings.Join(show(y), ""), err
	case "factorial_unit":
		y, err := FactorialUnit(p, parseUint(a[0]), parseU32(a[1]))
		return strings.Join(show(y), ""), err
	case "hensel_lift":
		y, err := HenselLift(p, intList(a[0]), parseUint(a[1]), parseU32(a[2]))
		return strings.Join(show(y), ""), err
	case "hensel_lift_general":
		y, err := HenselLiftGeneral(p, intList(a[0]), parseUint(a[1]), parseU32(a[2]), parseU32(a[3]))
		return strings.Join(show(y), ""), err
	}
	return "", errors.New("unsupported")
}

// freshValues runs the functions of the fresh draw that fill a list of p-adic values.
func freshValues(name string, p uint64, a []string) (got string, found bool, err error) {
	switch name {
	case "simple_roots", "roots_in_zp":
		out := make([]Padic, parseUint(a[2]))
		var n int
		var e error
		if name == "simple_roots" {
			n, e = SimpleRoots(p, intList(a[0]), parseU32(a[1]), out)
		} else {
			n, e = RootsInZp(p, intList(a[0]), parseU32(a[1]), out)
		}
		if name == "simple_roots" {
			return strings.Join(joined(padicRows(out[:max(n, 0)])), ""), true, e
		}
		rows := make([]string, 0, max(n, 0))
		for i := range out[:max(n, 0)] {
			// The file writes each root as its integer representative.
			v := new(big.Int).Exp(new(big.Int).SetUint64(p), big.NewInt(int64(out[i].Valuation())), nil)
			rows = append(rows, v.Mul(v, new(big.Int).SetUint64(out[i].Unit())).String())
		}
		return strings.Join(joined(rows), ""), true, e
	case "mahler_coefficients", "mahler_values":
		out := make([]Padic, parseUint(a[1]))
		var n int
		var e error
		if name == "mahler_values" {
			n, e = MahlerValues(padicList(p, a[0]), out)
		} else {
			n, e = MahlerCoefficients(padicList(p, a[0]), out)
		}
		return strings.Join(padicRows(out[:max(n, 0)]), ";"), true, e
	}
	return "", false, nil
}

// freshList runs the functions of the fresh draw that fill an output list.
func freshList(name string, p uint64, a []string) (got string, found bool, err error) {
	switch name {
	case "digits":
		x := parsePadic(p, a[0])
		out := make([]uint64, parseUint(a[1]))
		n, e := Digits(&x, out)
		return strings.Join(joined(uintRows(out[:max(n, 0)])), ""), true, e
	case "from_digits":
		ds := []uint64{}
		for _, s := range a[1:] {
			ds = append(ds, parseUint(s))
		}
		r, e := FromDigits(p, parseI32(a[0]), ds)
		return strings.Join(show(r), ""), true, e
	case "roots_mod_p":
		out := make([]uint64, parseUint(a[1]))
		n, e := RootsModP(p, intList(a[0]), out)
		return strings.Join(uintRows(out[:max(n, 0)]), ";"), true, e
	case "newton_polygon":
		out := make([]Vertex, parseUint(a[1]))
		n, e := NewtonPolygon(p, intList(a[0]), out)
		rows := []string{}
		for _, v := range out[:max(n, 0)] {
			rows = append(rows, fmt.Sprintf("%d:%d", v.Index, v.Valuation))
		}
		return strings.Join(rows, ";"), true, e
	}
	return "", false, nil
}

// freshForms runs the predicates, symbols and forms of the fresh draw.
func freshForms(name string, p uint64, a []string) (got string, found bool, err error) {
	switch name {
	case "is_square":
		x := parsePadic(p, a[0])
		b, e := IsSquare(&x)
		return one(b)[0], true, e
	case "is_nth_power":
		x := parsePadic(p, a[0])
		b, e := IsNthPower(&x, parseUint(a[1]))
		return one(b)[0], true, e
	case "hilbert_symbol":
		x, y := parsePadic(p, a[0]), parsePadic(p, a[1])
		v, e := HilbertSymbol(&x, &y)
		return fmt.Sprint(v), true, e
	case "hasse_invariant":
		v, e := HasseInvariant(padicList(p, a[0]))
		return fmt.Sprint(v), true, e
	case "is_isotropic":
		b, e := IsIsotropic(padicList(p, a[0]))
		return one(b)[0], true, e
	case "form_discriminant":
		v, e := FormDiscriminant(padicList(p, a[0]))
		return fmt.Sprint(v), true, e
	case "to_rational":
		x := parsePadic(p, a[0])
		n, d, e := ToRational(&x)
		return fmt.Sprintf("%v;%v", n, d), true, e
	}
	return "", false, nil
}

// freshCall runs one fresh row through the pure Go package; ok is false when it has no function.
func freshCall(name string, p uint64, a []string) (got string, ok bool, err error) {
	ok = true
	var found bool
	switch name {
	case "add", "sub", "mul", "div", "unit_power":
		fs := map[string]func(*Padic, *Padic) (Padic, error){"add": Add, "sub": Sub, "mul": Mul, "div": Div, "unit_power": UnitPower}
		x, y := parsePadic(p, a[0]), parsePadic(p, a[1])
		r, e := fs[name](&x, &y)
		return strings.Join(show(r), ""), true, e
	case "neg":
		x := parsePadic(p, a[0])
		return strings.Join(show(Neg(&x)), ""), ok, nil
	case "inverse", "sqrt", "log", "exp", "morita_gamma":
		fs := map[string]func(*Padic) (Padic, error){"inverse": Inverse, "sqrt": Sqrt, "log": Log, "exp": Exp, "morita_gamma": MoritaGamma}
		got, err = unary(p, a, fs[name])
		return got, ok, err
	case "pow":
		x := parsePadic(p, a[0])
		r, e := Pow(&x, parseInt(a[1]).Int64())
		return strings.Join(show(r), ""), true, e
	case "nth_root":
		x := parsePadic(p, a[0])
		r, e := NthRoot(&x, parseUint(a[1]))
		return strings.Join(show(r), ""), true, e
	case "padic_abs":
		return "", false, nil
	}
	if got, found, err = freshList(name, p, a); found {
		return got, ok, err
	}
	if got, found, err = freshValues(name, p, a); found {
		return got, ok, err
	}
	if got, found, err = freshForms(name, p, a); found {
		return got, ok, err
	}
	got, err = freshScalar(name, p, a)
	return got, err == nil || err.Error() != "unsupported", err
}

// TestReplayFreshPoints replays tests/sverif/generated/fresh_points.tsv with exact equality.
func TestReplayFreshPoints(t *testing.T) {
	text, err := os.ReadFile(filepath.Join("..", "tests", "sverif", "generated", "fresh_points.tsv"))
	if err != nil {
		t.Log("fresh_points.tsv absent: replay skipped")
		return
	}
	skipped, failures, rows := map[string]bool{}, []string{}, 0
	for _, line := range strings.Split(string(text), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function\t") {
			continue
		}
		c := strings.Split(line, "\t")
		got, ok, gotErr := freshCall(c[0], parseUint(c[2]), strings.Split(c[3], ";"))
		if !ok {
			skipped[c[0]] = true
			continue
		}
		rows++
		if c[4] != "-" {
			if !errorOK(c[4], gotErr) {
				failures = append(failures, fmt.Sprintf("%s %s %s: want %s, got %q (%v)", c[0], c[1], c[3], c[4], got, gotErr))
			}
			continue
		}
		if gotErr != nil || got != c[5] {
			failures = append(failures, fmt.Sprintf("%s %s %s: want %s, got %q (%v)", c[0], c[1], c[3], c[5], got, gotErr))
		}
	}
	t.Logf("%d fresh rows replayed; skipped functions: %v", rows, skipped)
	if rows == 0 {
		t.Error("no fresh row replayed")
	}
	finish(t, failures)
}
