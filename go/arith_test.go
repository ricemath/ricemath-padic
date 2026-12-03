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

// arithRational supplies the inputs of the Rust field_identities test until conversions are ported.
func arithRational(t *testing.T, p uint64, n, d int64, r uint32) Padic {
	t.Helper()
	if n == 0 {
		x, err := normalized(p, int64(r), 0, 0)
		if err != nil {
			t.Fatal(err)
		}
		return x
	}
	nv, nu := splitValuation(p, big.NewInt(n))
	dv, du := splitValuation(p, big.NewInt(d))
	m, ok := primePower(p, r)
	if !ok {
		t.Fatal("bad test precision")
	}
	inverse, ok := invMod(residue(du, m), m)
	if !ok {
		t.Fatal("bad test denominator")
	}
	x, err := normalized(p, int64(nv)-int64(dv), mulMod(residue(nu, m), inverse, m), r)
	if err != nil {
		t.Fatal(err)
	}
	return x
}

func TestArithFieldIdentities(t *testing.T) {
	for _, p := range []uint64{2, 3, 5} {
		for n := int64(-10); n < 10; n++ {
			a := arithRational(t, p, n, 6, 7)
			negative := Neg(&a)
			z, err := Add(&a, &negative)
			if err != nil || !z.IsZero() || z.AbsolutePrecision() != a.AbsolutePrecision() {
				t.Fatalf("cancellation: %+v %v", z, err)
			}
			for k := int64(1); k < 5; k++ {
				b := arithRational(t, p, k, 10, 5)
				ab, e1 := Add(&a, &b)
				ba, e2 := Add(&b, &a)
				if e1 != nil || e2 != nil || ab != ba {
					t.Fatal("addition is not commutative")
				}
				quotient, e1 := Div(&a, &b)
				got, e2 := Mul(&quotient, &b)
				want := a
				if !a.IsZero() {
					want = arithRational(t, p, n, 6, 5)
				}
				if e1 != nil || e2 != nil || got != want {
					t.Fatalf("quotient recovery p=%d n=%d k=%d: %+v want %+v; %v %v", p, n, k, got, want, e1, e2)
				}
			}
			if a.IsZero() {
				continue
			}
			inv, e1 := Inverse(&a)
			back, e2 := Inverse(&inv)
			if e1 != nil || e2 != nil || back != a {
				t.Fatal("double inverse")
			}
			checkArithPowerLaw(t, &a)
		}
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

func TestReplayHelpers(t *testing.T) {
	if len(fields("-")) != 0 || len(fields("1;2")) != 2 || parseInt("-5").Int64() != -5 || parseUint("7") != 7 {
		t.Fatal("field parsers")
	}
	if strings.Join(show(parsePadic(5, "-1:417:4")), ";") != "-1:417:4" || parsePadic(5, "0:1:2@3").Prime() != 3 {
		t.Fatal("p-adic parser")
	}
	if one(true)[0] != "1" || one(false)[0] != "0" || one(-3)[0] != "-3" || len(pair(1, 9)) != 2 {
		t.Fatal("format helpers")
	}
	if errorOK("NoValue", nil) || errorOK("InvalidInput:a", &InvalidInputError{Name: "b"}) || !errorOK("NoValue", &NoValueError{}) {
		t.Fatal("error matching")
	}
	capture := &replayCapture{}
	finish(capture, nil)
	if len(capture.messages) != 0 {
		t.Fatal("empty failures")
	}
	r := replay(capture, "absent", func(uint64, []string) ([]string, error) { return nil, nil })
	if r.Rows != 0 || len(capture.messages) != 1 || !strings.HasPrefix(capture.messages[0], "failed rows") {
		t.Fatal("missing function accepted")
	}
}

func checkArithPowerLaw(t *testing.T, a *Padic) {
	t.Helper()
	for m := int64(-3); m < 4; m++ {
		for k := int64(-3); k < 4; k++ {
			am, e1 := Pow(a, m)
			ak, e2 := Pow(a, k)
			got, e3 := Mul(&am, &ak)
			want, e4 := Pow(a, m+k)
			if e1 != nil || e2 != nil || e3 != nil || e4 != nil || got != want {
				t.Fatalf("power law x=%+v m=%d k=%d", *a, m, k)
			}
		}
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
