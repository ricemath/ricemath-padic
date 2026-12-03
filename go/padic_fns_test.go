package padic

import (
	"errors"
	"fmt"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-padic-rust/go/internal/fixture"
)

// Rust-to-Go coverage: Padic::new -> NewPadic, Padic::zero -> Zero;
// prime/valuation/unit/precision -> Prime/Valuation/Unit/Precision;
// absolute_precision/is_zero/normalized -> AbsolutePrecision/IsZero/normalized.
// new_checks_in_order/accessors_and_normal_form -> tests below.
func TestPadicNewChecksInOrder(t *testing.T) {
	for _, c := range []struct {
		p    uint64
		v    int32
		u    uint64
		r    uint32
		name string
	}{{4, 0, 1, 1, "p"}, {4, maxValuation + 1, 0, 9, "p"}, {5, maxValuation + 1, 1, 1, "val"}, {5, -maxValuation, 1, 1, ""}, {5, 0, 0, 1, "prec"}, {5, 0, 1, 0, "prec"}, {2, 0, 1, 63, "prec"}, {2, 0, 1, 62, ""}, {5, 0, 25, 2, "unit"}, {5, 0, 10, 3, "unit"}, {5, -1 << 31, 1, 1, "val"}, {5, 0, 25, 0, "prec"}} {
		_, err := NewPadic(c.p, c.v, c.u, c.r)
		checkPadicError(t, err, c.name)
	}
	_, err := Zero(5, maxValuation+1)
	checkPadicError(t, err, "absolute_precision")
	_, err = Zero(6, 1)
	checkPadicError(t, err, "p")
}

func checkPadicError(t *testing.T, err error, name string) {
	t.Helper()
	if name == "" && err == nil {
		return
	}
	var invalid *InvalidInputError
	if name == "" || !errors.Is(err, ErrInvalidInput) || !errors.As(err, &invalid) || invalid.Name != name {
		t.Fatalf("error = %v, want InvalidInput:%s", err, name)
	}
}

func TestPadicAccessorsAndNormalForm(t *testing.T) {
	x, err := NewPadic(7, -2, 48, 2)
	if err != nil || x.Prime() != 7 || x.Valuation() != -2 || x.Unit() != 48 || x.Precision() != 2 || x.AbsolutePrecision() != 0 || x.IsZero() {
		t.Fatalf("accessors: %+v, %v", x, err)
	}
	z, err := Zero(7, -3)
	if err != nil || !z.IsZero() || z.AbsolutePrecision() != -3 || z.Precision() != 0 {
		t.Fatalf("zero: %+v, %v", z, err)
	}
	for _, c := range []struct {
		residue uint64
		v       int32
		u       uint64
		r       uint32
	}{{75, 3, 3, 2}, {625, 5, 0, 0}, {626, 1, 1, 4}} {
		got, err := normalized(5, 1, c.residue, 4)
		want, e := NewPadic(5, c.v, c.u, c.r)
		if err != nil || e != nil || got != want {
			t.Fatalf("normal form: %+v, %v; want %+v", got, err, want)
		}
	}
	for _, c := range []struct {
		p uint64
		v int64
		u uint64
		r uint32
	}{{5, int64(maxValuation), 5, 4}, {2, 0, 1, 63}, {5, -int64(maxValuation) - 1, 1, 1}} {
		if _, err := normalized(c.p, c.v, c.u, c.r); !errors.Is(err, ErrNoValue) {
			t.Fatalf("want NoValue: %v", err)
		}
	}
}

// Replay the p-adic results validated by tests/fixtures.rs; constructors have no dedicated rows.
func TestPadicFixtureReplay(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/exact.tsv")
	if err != nil {
		t.Fatal(err)
	}
	results := " add div exp from_digits from_integer from_rational hensel_lift inverse log morita_gamma mul neg pow simple_roots sqrt sub teichmuller "
	count := 0
	for _, row := range table.Rows {
		if row[table.Col("error")] != "-" || !strings.Contains(results, " "+row[table.Col("function")]+" ") {
			continue
		}
		var p uint64
		if _, err := fmt.Sscan(row[table.Col("p")], &p); err != nil {
			t.Fatal(err)
		}
		for _, field := range strings.Split(row[table.Col("o")], ";") {
			if field == "-" {
				continue
			}
			var v int32
			var u uint64
			var r uint32
			if n, err := fmt.Sscanf(field, "%d:%d:%d", &v, &u, &r); err != nil || n != 3 {
				t.Fatalf("parse %q: %v", field, err)
			}
			x, err := NewPadic(p, v, u, r)
			if err != nil || fmt.Sprintf("%d:%d:%d", x.Valuation(), x.Unit(), x.Precision()) != field || x.Prime() != p || x.AbsolutePrecision() != v+int32(r) || x.IsZero() != (u == 0) {
				t.Fatalf("replay %v: %v", row, err)
			}
			count++
		}
	}
	if count == 0 {
		t.Fatal("empty replay")
	}
	t.Logf("exact.tsv: %d p-adic results replayed through NewPadic and accessors", count)
}
