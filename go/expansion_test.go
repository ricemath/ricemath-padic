package padic

import (
	"errors"
	"math/big"
	"slices"
	"strconv"
	"testing"

	"github.com/ricemath/ricemath-padic-rust/go/internal/fixture"
)

func TestDigitsFromDigitsToRationalReplay(t *testing.T) {
	for _, c := range []struct {
		name         string
		rows, errors int
	}{{"digits", 121, 51}, {"from_digits", 107, 27}, {"to_rational", 128, 22}} {
		r := replay(t, c.name, func(p uint64, a []string) ([]string, error) {
			switch c.name {
			case "digits":
				x := parsePadic(p, a[0])
				out := make([]uint64, parseUint(a[1]))
				n, err := Digits(&x, out)
				result := make([]string, n)
				for i, d := range out[:n] {
					result[i] = one(d)[0]
				}
				return result, err
			case "from_digits":
				ds := make([]uint64, len(a)-1)
				for i, d := range a[1:] {
					ds[i] = parseUint(d)
				}
				x, err := FromDigits(p, expansionValuation(a[0]), ds)
				return show(x), err
			default:
				x := parsePadic(p, a[0])
				num, den, err := ToRational(&x)
				return pair(num, den), err
			}
		})
		t.Logf("exact.tsv %s: %+v", c.name, r)
		if r.Rows != c.rows || r.ErrorRows != c.errors || r.XRows != 0 || r.WorstError != 0 {
			t.Fatalf("unexpected report: %+v", r)
		}
	}
}

func TestDigitsFromDigitsRoundtrip(t *testing.T) {
	for _, p := range []uint64{2, 3, 7, 101} {
		for n := int64(1); n <= 30; n++ {
			x := fixtureValue(FromInteger(p, big.NewInt(n), 6))
			out := make([]uint64, 63)
			out[62] = 999
			count, err := Digits(&x, out)
			if err != nil {
				t.Fatal(err)
			}
			y, err := FromDigits(p, x.Valuation(), out[:count])
			if err != nil || y != x || out[62] != 999 {
				t.Fatal(x, y, err)
			}
		}
	}
}

func TestToRationalRoundtrip(t *testing.T) {
	for _, p := range []uint64{3, 7, 101} {
		prec := uint32(10)
		if p == 101 {
			prec = 4
		}
		for a := int64(-50); a <= 50; a++ {
			for b := int64(1); b <= 50; b++ {
				if new(big.Int).GCD(nil, nil, big.NewInt(a), big.NewInt(b)).Cmp(big.NewInt(1)) != 0 || b%new(big.Int).SetUint64(p).Int64() == 0 {
					continue
				}
				x := fixtureValue(FromRational(p, big.NewInt(a), big.NewInt(b), prec))
				num, den, err := ToRational(&x)
				if err != nil {
					t.Fatal(p, a, b, err)
				}
				if num.Cmp(big.NewInt(a)) != 0 || den.Cmp(big.NewInt(b)) != 0 {
					t.Fatal(p, a, b, num, den)
				}
				if !x.IsZero() {
					y := fixtureValue(FromRational(p, num, den, x.Precision()))
					if x != y {
						t.Fatal(x, y)
					}
				}
			}
		}
	}
}

func TestToRationalZeroAndOverflow(t *testing.T) {
	z := fixtureValue(Zero(3, 4))
	n, d, err := ToRational(&z)
	if err != nil || n.Sign() != 0 || d.Cmp(big.NewInt(1)) != 0 {
		t.Fatal(n, d, err)
	}
	for _, v := range []int32{130, -130, maxValuation, -maxValuation} {
		x := fixtureValue(NewPadic(2, v, 1, 10))
		_, _, err := ToRational(&x)
		if !errors.Is(err, ErrNoValue) {
			t.Fatal(v, err)
		}
	}
}

func TestMahlerCoefficientsMahlerValuesReplay(t *testing.T) {
	table := fixtureValue(fixture.Read("../tests/data/mahler.tsv"))
	for _, op := range []struct {
		name string
		f    func([]Padic, []Padic) (int, error)
	}{
		{"mahler_coefficients", MahlerCoefficients}, {"mahler_values", MahlerValues},
	} {
		report := replayReport{}
		for _, row := range table.Rows {
			if row[table.Col("function")] != op.name {
				continue
			}
			report.Rows++
			p := parseUint(row[table.Col("p")])
			inputText := fields(row[table.Col("args")])
			input := make([]Padic, len(inputText))
			for i, s := range inputText {
				input[i] = parsePadic(p, s)
			}
			out := make([]Padic, parseUint(row[table.Col("out_len")]))
			n, err := op.f(input, out)
			wantErr := row[table.Col("error")]
			if wantErr != "-" {
				report.ErrorRows++
				if !errorOK(wantErr, err) {
					t.Fatalf("%s %s: %v", op.name, row[1], err)
				}
				continue
			}
			if err != nil {
				t.Fatal(op.name, row[1], err)
			}
			got := make([]string, n)
			for i, x := range out[:n] {
				got[i] = show(x)[0]
			}
			if !slices.Equal(got, fields(row[table.Col("o")])) {
				t.Fatalf("%s %s: %v", op.name, row[1], got)
			}
		}
		t.Logf("mahler.tsv %s: %+v", op.name, report)
		if report.Rows < 100 {
			t.Fatal(report)
		}
	}
}

func expansionValuation(s string) int32 {
	v, err := strconv.ParseInt(s, 10, 32)
	if err != nil {
		panic(err)
	}
	return int32(v)
}
