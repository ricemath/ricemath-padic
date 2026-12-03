package padic

import (
	"errors"
	"fmt"
	"math"
	"math/big"
	"strings"
	"testing"
)

func TestArithReplay(t *testing.T) {
	total := 0
	for _, c := range []struct {
		name         string
		rows, errors int
		run          func(replayTesting, string) replayReport
	}{
		{"add", 140, 1, func(t replayTesting, n string) replayReport { return replayBinary(t, n, Add) }},
		{"sub", 140, 1, func(t replayTesting, n string) replayReport { return replayBinary(t, n, Sub) }},
		{"neg", 112, 0, func(t replayTesting, n string) replayReport {
			return replayUnary(t, n, func(x *Padic) (Padic, error) { return Neg(x), nil })
		}},
		{"mul", 140, 3, func(t replayTesting, n string) replayReport { return replayBinary(t, n, Mul) }},
		{"div", 140, 16, func(t replayTesting, n string) replayReport { return replayBinary(t, n, Div) }},
		{"inverse", 112, 16, func(t replayTesting, n string) replayReport { return replayUnary(t, n, Inverse) }},
		{"pow", 672, 264, func(t replayTesting, n string) replayReport { return replayPower(t, n, Pow) }},
	} {
		t.Run(c.name, func(t *testing.T) {
			r := c.run(t, c.name)
			t.Logf("exact.tsv %s: %+v", c.name, r)
			if r.Rows != c.rows || r.ErrorRows != c.errors || r.XRows != 0 || r.WorstError != 0 {
				t.Fatalf("unexpected report: %+v", r)
			}
			total += r.Rows
		})
	}
	if total != 1456 {
		t.Fatalf("total rows = %d", total)
	}
}

func TestArithBoundsAndPrimeChecks(t *testing.T) {
	a := parsePadic(3, fmt.Sprintf("%d:1:2", maxValuation-1))
	if _, err := Mul(&a, &a); !errors.Is(err, ErrNoValue) {
		t.Fatalf("overflow: %v", err)
	}
	b := parsePadic(5, "0:0:0")
	for _, op := range []func(*Padic, *Padic) (Padic, error){Add, Sub, Mul, Div} {
		_, err := op(&a, &b)
		if !errorOK("InvalidInput:b", err) {
			t.Fatalf("prime check before zero or overflow: %v", err)
		}
	}
}

func TestPowExtremePowersAndPrecision(t *testing.T) {
	one := parsePadic(2, "0:1:62")
	for _, e := range []int64{math.MinInt64, 1_000_000_000_000} {
		got, err := Pow(&one, e)
		if err != nil || got != one {
			t.Fatalf("extreme power %d: %+v %v", e, got, err)
		}
	}
	x := parsePadic(3, "-2:2:4")
	zero := parsePadic(3, "-1:0:0")
	got, err := Add(&x, &zero)
	if err != nil || got != parsePadic(3, "-2:2:1") {
		t.Fatal("addition absolute precision")
	}
	negative := Neg(&x)
	got, err = Add(&x, &negative)
	if err != nil || got != parsePadic(3, "2:0:0") {
		t.Fatal("cancellation precision")
	}
	for _, c := range []struct {
		x Padic
		e int64
	}{{zero, 0}, {x, math.MinInt64}, {parsePadic(2, "1:1:62"), math.MaxInt64}} {
		if _, err := Pow(&c.x, c.e); !errors.Is(err, ErrNoValue) {
			t.Fatalf("expected bounded power: %v", err)
		}
	}
}

type replayCapture struct{ messages []string }

func (*replayCapture) Helper() {}
func (c *replayCapture) Errorf(format string, args ...any) {
	c.messages = append(c.messages, fmt.Sprintf(format, args...))
}

func TestReplayRejectsChangedAdd(t *testing.T) {
	capture := &replayCapture{}
	r := replayBinary(capture, "add", func(a, b *Padic) (Padic, error) {
		x, err := Add(a, b)
		if err == nil {
			x = Neg(&x)
		}
		return x, err
	})
	if r.WorstError != 1 || len(capture.messages) != 1 || !strings.HasPrefix(capture.messages[0], "failed rows") {
		t.Fatalf("mutation was accepted: %+v %v", r, capture.messages)
	}
}

// Even a relative perturbation of 1e-6 fails the exact field comparison.
func TestReplayRejectsSmallPerturbation(t *testing.T) {
	capture := &replayCapture{}
	r := replay(capture, "add", func(p uint64, args []string) ([]string, error) {
		a, b := parsePadic(p, args[0]), parsePadic(p, args[1])
		x, err := Add(&a, &b)
		if err != nil {
			return nil, err
		}
		unit := new(big.Rat).SetInt(new(big.Int).SetUint64(x.Unit()))
		unit.Mul(unit, big.NewRat(1_000_001, 1_000_000))
		return []string{fmt.Sprintf("%d:%s:%d", x.Valuation(), unit.RatString(), x.Precision())}, nil
	})
	if r.WorstError != 1 || len(capture.messages) != 1 || !strings.HasPrefix(capture.messages[0], "failed rows") {
		t.Fatal("small perturbation was accepted")
	}
}
