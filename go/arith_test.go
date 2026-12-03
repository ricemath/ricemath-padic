package padic

import (
	"fmt"
	"math/big"
	"strings"
	"testing"
)

func TestArithReplay(t *testing.T) {
	total := 0
	for _, c := range []struct {
		name         string
		rows, errors int
		f            any
	}{
		{"add", 140, 1, Add},
		{"sub", 140, 1, Sub},
		{"neg", 112, 0, Neg},
		{"mul", 140, 3, Mul},
		{"div", 140, 16, Div},
		{"inverse", 112, 16, Inverse},
		{"pow", 672, 264, Pow},
	} {
		r := replayPadic(t, c.name, c.f)
		t.Logf("exact.tsv %s: %+v", c.name, r)
		if r.Rows != c.rows || r.ErrorRows != c.errors || r.XRows != 0 || r.WorstError != 0 {
			t.Fatalf("unexpected report: %+v", r)
		}
		total += r.Rows
	}
	if total != 1456 || len(pair(1, 9)) != 2 || one(true)[0] != "1" || one(false)[0] != "0" || one(-3)[0] != "-3" {
		t.Fatalf("total rows = %d", total)
	}
}

type replayCapture struct{ messages []string }

func (c *replayCapture) Errorf(format string, args ...any) {
	c.messages = append(c.messages, fmt.Sprintf(format, args...))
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
