package padic

import (
	"fmt"
	"io/fs"
	"math/big"
	"os"
	"slices"
	"strconv"
	"strings"
	"testing"
)

func henselCoeffs(a []string) []int64 {
	c := make([]int64, len(a))
	for i, s := range a {
		c[i] = fixtureValue(strconv.ParseInt(s, 10, 64))
	}
	return c
}

func TestRootsModPHenselLiftSimpleRootsReplay(t *testing.T) {
	for _, c := range []struct {
		name         string
		rows, errors int
	}{
		{"roots_mod_p", 91, 20}, {"hensel_lift", 444, 269}, {"simple_roots", 223, 13},
	} {
		r := replay(t, c.name, func(p uint64, a []string) ([]string, error) {
			if c.name == "hensel_lift" {
				x, err := HenselLift(p, henselCoeffs(a[2:]), parseUint(a[0]), henselUint32(a[1]))
				return show(x), err
			}
			if c.name == "roots_mod_p" {
				out := make([]uint64, parseUint(a[0]))
				n, err := RootsModP(p, henselCoeffs(a[1:]), out)
				result := make([]string, n)
				for i, x := range out[:n] {
					result[i] = fmt.Sprint(x)
				}
				return result, err
			}
			out := make([]Padic, parseUint(a[1]))
			n, err := SimpleRoots(p, henselCoeffs(a[2:]), henselUint32(a[0]), out)
			result := make([]string, n)
			for i, x := range out[:n] {
				result[i] = show(x)[0]
			}
			return result, err
		})
		t.Logf("exact.tsv %s: %+v", c.name, r)
		convertCheck(t, r.Rows == c.rows && r.ErrorRows == c.errors && r.WorstError == 0, r)
	}
}

// henselTable reads headerless generated data without discarding its first row.
func henselTable(path string) [][]string {
	data := fixtureValue(fs.ReadFile(os.DirFS("../tests/data"), path))
	rows := make([][]string, 0)
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if !strings.HasPrefix(line, "#") {
			rows = append(rows, strings.Split(line, "\t"))
		}
	}
	return rows
}

func TestNewtonPolygonRootValuationsReplay(t *testing.T) {
	report := replayReport{}
	for _, a := range henselTable("newton.tsv") {
		p, c, size := parseUint(a[2]), henselCoeffs(fields(a[3])), fixtureValue(strconv.Atoi(a[4]))
		var result []string
		var err error
		if a[0] == "newton_polygon" {
			out := make([]Vertex, size)
			var n int
			n, err = NewtonPolygon(p, c, out)
			for _, v := range out[:n] {
				result = append(result, fmt.Sprintf("%d:%d", v.Index, v.Valuation))
			}
		} else {
			out := make([]RootValuation, size)
			var n int
			n, err = RootValuations(p, c, out)
			for _, v := range out[:n] {
				result = append(result, fmt.Sprintf("%d:%d:%d", v.Numerator, v.Denominator, v.Count))
			}
		}
		report.Rows++
		if a[5] != "-" {
			report.ErrorRows++
			convertCheck(t, errorOK(a[5], err), a)
		} else {
			convertCheck(t, err == nil && strings.Join(result, ";") == a[6], a)
		}
	}
	t.Logf("newton.tsv: %+v", report)
	convertCheck(t, report.Rows >= 323, report)
}

func henselRepresentative(x Padic) uint64 {
	if x.IsZero() {
		return 0
	}
	power := fixtureValuePower(x.Prime(), henselUint32(fmt.Sprint(x.Valuation())))
	return x.Unit() * power
}

func fixtureValuePower(p uint64, n uint32) uint64 {
	v, ok := primePower(p, n)
	if !ok {
		panic("bad power")
	}
	return v
}

func henselRootProperty(t *testing.T, p uint64, c []int64, prec uint32, x Padic) {
	t.Helper()
	m := new(big.Int).SetUint64(fixtureValuePower(p, prec))
	value := new(big.Int)
	root := new(big.Int).SetUint64(henselRepresentative(x))
	for i := len(c) - 1; i >= 0; i-- {
		value.Mul(value, root)
		value.Add(value, big.NewInt(c[i]))
		value.Mod(value, m)
	}
	convertCheck(t, value.Sign() == 0 && int64(x.AbsolutePrecision()) == int64(prec), x)
}

func TestRootsInZpReplayAndProperties(t *testing.T) {
	report := replayReport{}
	for _, a := range henselTable("roots_in_zp.tsv") {
		p, c, prec := parseUint(a[2]), henselCoeffs(fields(a[3])), henselUint32(a[4])
		out := make([]Padic, parseUint(a[5]))
		n, err := RootsInZp(p, c, prec, out)
		report.Rows++
		if a[6] != "-" {
			report.ErrorRows++
			convertCheck(t, errorOK(a[6], err), a)
			continue
		}
		convertCheck(t, err == nil, err)
		result := make([]string, n)
		for i, x := range out[:n] {
			result[i] = fmt.Sprint(henselRepresentative(x))
			henselRootProperty(t, p, c, prec, x)
		}
		convertCheck(t, slices.Equal(result, fields(a[7])), a)
		simple := make([]Padic, len(c))
		count, e := SimpleRoots(p, c, prec, simple)
		convertCheck(t, e == nil, e)
		for _, x := range simple[:count] {
			convertCheck(t, slices.Contains(out[:n], x), a)
		}
		slopes := make([]RootValuation, len(c))
		count, e = RootValuations(p, c, slopes)
		convertCheck(t, e == nil, e)
		finite := 0
		for _, v := range slopes[:count] {
			if v.Numerator >= 0 {
				finite += int(v.Count)
			}
		}
		for _, v := range c {
			if v != 0 {
				break
			}
			finite++
		}
		convertCheck(t, n <= finite, a)
	}
	t.Logf("roots_in_zp.tsv: %+v", report)
	convertCheck(t, report.Rows >= 59, report)
}

func TestSimpleRootsPolynomialRootsAndPrecision(t *testing.T) {
	for _, c := range []struct {
		p uint64
		c []int64
	}{{7, []int64{-2, 0, 1}}, {17, []int64{-2, 0, 1}}, {5, []int64{1, 0, 1}}, {13, []int64{1, 0, 1}}, {5, []int64{-1, -1, 0, 1}}} {
		out := make([]Padic, 3)
		n, err := SimpleRoots(c.p, c.c, 6, out)
		convertCheck(t, err == nil && n > 0, err)
		for _, x := range out[:n] {
			henselRootProperty(t, c.p, c.c, 6, x)
			a := henselRepresentative(x) % c.p
			low := fixtureValue(HenselLift(c.p, c.c, a, 3))
			high := fixtureValue(HenselLift(c.p, c.c, a, 8))
			convertCheck(t, henselRepresentative(low) == henselRepresentative(high)%fixtureValuePower(c.p, 3), x)
		}
	}
}

func TestRootsModPSimpleRootsUnityAndRejections(t *testing.T) {
	out := make([]Padic, 6)
	n, err := SimpleRoots(7, []int64{-1, 0, 0, 0, 0, 0, 1}, 5, out)
	convertCheck(t, err == nil && n == 6, err)
	_, err = HenselLift(7, []int64{1, -2, 1}, 1, 5)
	convertCheck(t, errorOK("NoValue", err), err)
	for _, c := range []struct {
		p    uint64
		c    []int64
		size int
		want string
	}{
		{1048583, []int64{-1, 1}, 1, "InvalidInput:p"},
		{4, nil, 0, "InvalidInput:p"},
		{7, nil, 0, "InvalidInput:coeffs"},
		{7, make([]int64, 34), 0, "InvalidInput:coeffs"},
		{7, []int64{0, 0}, 0, "InvalidInput:out"},
		{7, []int64{0, 0}, 1, "NoValue"},
	} {
		_, err = RootsModP(c.p, c.c, make([]uint64, c.size))
		convertCheck(t, errorOK(c.want, err), err)
	}
}

func newtonValues(p uint64, c []int64) []RootValuation {
	out := make([]RootValuation, len(c))
	n := fixtureValue(RootValuations(p, c, out))
	return out[:n]
}

func TestRootValuationsProductsScalingAndZeroRoots(t *testing.T) {
	for _, p := range []uint64{2, 3, 5, 7} {
		for _, ks := range [][]uint32{{0, 1, 2}, {1, 1, 3}, {0, 0, 0}, {2}} {
			c := []int64{1}
			for _, k := range ks {
				next := make([]int64, len(c)+1)
				for i, a := range c {
					next[i] -= a * henselSigned(fixtureValuePower(p, k))
					next[i+1] += a
				}
				c = next
			}
			roots := newtonValues(p, c)
			expanded := make([]uint32, 0, len(ks))
			for _, v := range roots {
				convertCheck(t, v.Denominator == 1, v)
				for range v.Count {
					expanded = append(expanded, henselUint32(fmt.Sprint(v.Numerator)))
				}
			}
			convertCheck(t, slices.Equal(expanded, ks), roots)
			scaled, shifted := make([]int64, len(c)), make([]int64, len(c))
			for i, a := range c {
				scaled[i] = a * henselSigned(p)
				shifted[i] = a * henselSigned(fixtureValuePower(p, henselUint32(fmt.Sprint(i))))
			}
			convertCheck(t, slices.Equal(newtonValues(p, scaled), roots), roots)
			wanted := slices.Clone(roots)
			for i := range wanted {
				wanted[i].Numerator--
			}
			convertCheck(t, slices.Equal(newtonValues(p, shifted), wanted), wanted)
			zeros := append([]int64{0, 0}, c...)
			zeros = append(zeros, 0, 0)
			convertCheck(t, slices.Equal(newtonValues(p, zeros), roots), roots)
		}
	}
}

func TestHenselLiftGeneralReplay(t *testing.T) {
	report := replayReport{}
	for _, a := range henselTable("general_hensel.tsv") {
		p, c, prec := parseUint(a[2]), henselCoeffs(fields(a[3])), henselUint32(a[6])
		x, err := HenselLiftGeneral(p, c, parseUint(a[4]), henselUint32(a[5]), prec)
		report.Rows++
		if a[7] != "-" {
			report.ErrorRows++
			convertCheck(t, errorOK(a[7], err), a)
			continue
		}
		convertCheck(t, err == nil && fmt.Sprint(henselRepresentative(x)) == a[8], a)
		henselRootProperty(t, p, c, prec, x)
	}
	t.Logf("general_hensel.tsv: %+v", report)
	convertCheck(t, report.Rows >= 250, report)
}

func TestHenselLiftGeneralSimpleAgreementAndPrecision(t *testing.T) {
	for _, p := range []uint64{2, 3, 5, 7} {
		for a := uint64(0); a < p; a++ {
			for prec := uint32(1); prec < 8; prec++ {
				c := []int64{-int64(a), 1}
				x := fixtureValue(HenselLiftGeneral(p, c, a, 1, prec))
				y := fixtureValue(HenselLift(p, c, a, prec))
				convertCheck(t, x == y, x)
			}
		}
	}
	for prec := uint32(1); prec < 20; prec++ {
		low := fixtureValue(HenselLiftGeneral(2, []int64{-17, 0, 1}, 1, 1, prec))
		high := fixtureValue(HenselLiftGeneral(2, []int64{-17, 0, 1}, 1, 1, prec+1))
		convertCheck(t, henselRepresentative(low) == henselRepresentative(high)%fixtureValuePower(2, prec), low)
	}
}

func henselUint32(s string) uint32 {
	n, err := strconv.ParseUint(s, 10, 32)
	if err != nil {
		panic(err)
	}
	return uint32(n)
}

func henselSigned(n uint64) int64 {
	if n > 1<<63-1 {
		panic("signed integer overflow")
	}
	return int64(n)
}

func TestHenselLiftGeneralCheckedIntermediateOverflow(t *testing.T) {
	// The final Horner value fits i128, but its preceding product is 2^127.
	_, err := HenselLiftGeneral(2, []int64{-1, 0, 0, 1 << 31}, 1<<32, 33, 1)
	convertCheck(t, errorOK("NoValue", err), err)
}
