package padic

import (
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
		convertCheck(t, r == (replayReport{c.rows, c.errors, 0, 0}), r)
	}
}

func TestDigitsFromDigitsRoundtrip(t *testing.T) {
	for _, p := range []uint64{2, 3, 7, 101} {
		for n := int64(1); n <= 30; n++ {
			x := fixtureValue(FromInteger(p, big.NewInt(n), 6))
			out := make([]uint64, 63)
			out[62] = 999
			count, err := Digits(&x, out)
			convertCheck(t, err == nil, err)
			y, err := FromDigits(p, x.Valuation(), out[:count])
			convertCheck(t, err == nil && y == x && out[62] == 999, x)
		}
	}
}

func TestToRationalZeroAndOverflow(t *testing.T) {
	z := fixtureValue(Zero(3, 4))
	n, d, err := ToRational(&z)
	convertCheck(t, err == nil && n.Sign() == 0 && d.Cmp(big.NewInt(1)) == 0, err)
	for _, v := range []int32{130, -130, maxValuation, -maxValuation} {
		x := fixtureValue(NewPadic(2, v, 1, 10))
		_, _, err := ToRational(&x)
		convertCheck(t, errorOK("NoValue", err), err)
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
				convertCheck(t, errorOK(wantErr, err), row)
				continue
			}
			convertCheck(t, err == nil, err)
			got := make([]string, n)
			for i, x := range out[:n] {
				got[i] = show(x)[0]
			}
			convertCheck(t, slices.Equal(got, fields(row[table.Col("o")])), row)
		}
		t.Logf("mahler.tsv %s: %+v", op.name, report)
		convertCheck(t, report.Rows >= 100, report)
	}
}

func expansionValuation(s string) int32 {
	v, err := strconv.ParseInt(s, 10, 32)
	if err != nil {
		panic(err)
	}
	return int32(v)
}
