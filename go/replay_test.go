package padic

import (
	"errors"
	"fmt"
	"math/big"
	"reflect"
	"strconv"
	"strings"

	"github.com/ricemath/ricemath-padic-rust/go/internal/fixture"
)

// fields splits a semicolon list; '-' is the empty list.
func fields(text string) []string {
	if text == "-" {
		return []string{}
	}
	return strings.Split(text, ";")
}

// parseInt reads a signed 128-bit argument without narrowing it to a Go int.
func parseInt(field string) *big.Int {
	n, ok := new(big.Int).SetString(field, 10)
	limit := new(big.Int).Lsh(big.NewInt(1), 127)
	if !ok || n.Cmp(new(big.Int).Neg(limit)) < 0 || n.Cmp(new(big.Int).Sub(limit, big.NewInt(1))) > 0 {
		panic("bad integer: " + field)
	}
	return n
}

// parseUint reads an unsigned 64-bit argument.
func parseUint(field string) uint64 {
	n, err := strconv.ParseUint(field, 10, 64)
	if err != nil {
		panic(fmt.Sprintf("bad unsigned integer %q: %v", field, err))
	}
	return n
}

// parsePadic reads v:u:r at p, or v:u:r@q at the explicitly supplied prime q.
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
	x, err := NewPadic(p, int32(v), parseUint(parts[1]), uint32(r))
	if err != nil {
		panic(fmt.Sprintf("%s: %v", field, err))
	}
	return x
}

// show prints a p-adic result as v:u:r; the prime is the row prime.
func show(x Padic) []string {
	return []string{fmt.Sprintf("%d:%d:%d", x.Valuation(), x.Unit(), x.Precision())}
}

// one prints one number, or 1/0 for a boolean.
func one(v any) []string {
	text := fmt.Sprint(v)
	switch text {
	case "true":
		text = "1"
	case "false":
		text = "0"
	}
	return []string{text}
}

// pair prints the numerator and denominator as separate fields.
func pair(a, b any) []string { return []string{fmt.Sprint(a), fmt.Sprint(b)} }

type replayTesting interface {
	Helper()
	Errorf(string, ...any)
}

// finish reports all failures in one diagnostic starting with 'failed rows'.
func finish(t replayTesting, failures []string) {
	t.Helper()
	if len(failures) != 0 {
		t.Errorf("failed rows: %d\n%s", len(failures), strings.Join(failures, "\n"))
	}
}

// replayReport counts rows and expected errors, as in tests/common/mod.rs.
// All values are exact: WorstError is 0 for equality and 1 for any failed check.
// There is no floating-point tolerance or relative-error formula.
type replayReport struct {
	Rows, ErrorRows, XRows int
	WorstError             uint64
}

// errorOK compares both the error variant and the InvalidInput argument name.
func errorOK(want string, got error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var invalid *InvalidInputError
		return errors.As(got, &invalid) && invalid.Name == name
	}
	return want == "NoValue" && errors.Is(got, ErrNoValue)
}

// replay checks every function row against O and every available X value by
// exact field-count and text equality. Error rows check variant and input name.
// Callers can adapt any argument shape with f; typed adapters follow below.
func replay(t replayTesting, function string, f func(uint64, []string) ([]string, error)) replayReport {
	t.Helper()
	report := replayReport{}
	table, err := fixture.Read("../tests/fixtures/exact.tsv")
	if err != nil {
		finish(t, []string{err.Error()})
		report.WorstError = 1
		return report
	}
	cf, cc, cp, ca := table.Col("function"), table.Col("case"), table.Col("p"), table.Col("args")
	ce, co, cx := table.Col("error"), table.Col("o"), table.Col("x")
	if cf < 0 || cc < 0 || cp < 0 || ca < 0 || ce < 0 || co < 0 || cx < 0 {
		finish(t, []string{"exact.tsv: missing column"})
		report.WorstError = 1
		return report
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
		if !reflect.DeepEqual(got, fields(r[co])) {
			failures = append(failures, fmt.Sprintf("%s: route O: got %s, oracle %s", at, strings.Join(got, ";"), r[co]))
		}
		if r[cx] != "-" {
			report.XRows++
			if !reflect.DeepEqual(got, fields(r[cx])) {
				failures = append(failures, fmt.Sprintf("%s: route X: got %s, x %s", at, strings.Join(got, ";"), r[cx]))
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

func replayUnary(t replayTesting, name string, f func(*Padic) (Padic, error)) replayReport {
	t.Helper()
	return replay(t, name, func(p uint64, args []string) ([]string, error) {
		x := parsePadic(p, args[0])
		y, err := f(&x)
		return show(y), err
	})
}

func replayBinary(t replayTesting, name string, f func(*Padic, *Padic) (Padic, error)) replayReport {
	t.Helper()
	return replay(t, name, func(p uint64, args []string) ([]string, error) {
		a, b := parsePadic(p, args[0]), parsePadic(p, args[1])
		y, err := f(&a, &b)
		return show(y), err
	})
}

func replayPower(t replayTesting, name string, f func(*Padic, int64) (Padic, error)) replayReport {
	t.Helper()
	return replay(t, name, func(p uint64, args []string) ([]string, error) {
		x := parsePadic(p, args[0])
		e := parseInt(args[1])
		if !e.IsInt64() {
			panic("exponent does not fit int64")
		}
		y, err := f(&x, e.Int64())
		return show(y), err
	})
}
