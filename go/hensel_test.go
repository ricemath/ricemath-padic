package padic

import (
	"fmt"
	"os"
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
func henselUint32(s string) uint32 { return uint32(fixtureValue(strconv.ParseUint(s, 10, 32))) }
func henselRepresentative(x Padic) uint64 {
	power, _ := primePower(x.Prime(), uint32(x.Valuation()))
	return x.Unit() * power
}

func henselStrings[T any](out []T, n int, err error) ([]string, error) {
	result := make([]string, n)
	for i, v := range out[:n] {
		result[i] = strings.Join(strings.Fields(strings.Trim(fmt.Sprint(v), "{}")), ":")
	}
	return result, err
}

func henselReplay(name string, p uint64, a []string) ([]string, error) {
	switch name {
	case "hensel_lift":
		x, err := HenselLift(p, henselCoeffs(a[2:]), parseUint(a[0]), henselUint32(a[1]))
		return show(x), err
	case "hensel_lift_general":
		x, err := HenselLiftGeneral(p, henselCoeffs(a[3:]), parseUint(a[0]), henselUint32(a[1]), henselUint32(a[2]))
		return one(henselRepresentative(x)), err
	case "roots_mod_p":
		out := make([]uint64, parseUint(a[0]))
		n, err := RootsModP(p, henselCoeffs(a[1:]), out)
		return henselStrings(out, n, err)
	case "newton_polygon":
		out := make([]Vertex, parseUint(a[0]))
		n, err := NewtonPolygon(p, henselCoeffs(a[1:]), out)
		return henselStrings(out, n, err)
	case "root_valuations":
		out := make([]RootValuation, parseUint(a[0]))
		n, err := RootValuations(p, henselCoeffs(a[1:]), out)
		return henselStrings(out, n, err)
	default:
		out := make([]Padic, parseUint(a[1]))
		op := map[string]func(uint64, []int64, uint32, []Padic) (int, error){"simple_roots": SimpleRoots, "roots_in_zp": RootsInZp}[name]
		n, err := op(p, henselCoeffs(a[2:]), henselUint32(a[0]), out)
		result := make([]string, n)
		for i, x := range out[:n] {
			result[i] = show(x)[0]
			if name == "roots_in_zp" {
				result[i] = fmt.Sprint(henselRepresentative(x))
			}
		}
		return result, err
	}
}

func TestRootsModPHenselLiftSimpleRootsReplay(t *testing.T) {
	for name, rows := range map[string]int{"roots_mod_p": 91, "hensel_lift": 444, "simple_roots": 223} {
		r := replay(t, name, func(p uint64, a []string) ([]string, error) { return henselReplay(name, p, a) })
		t.Logf("exact.tsv %s: %+v", name, r)
		convertCheck(t, r.Rows == rows && r.WorstError == 0, r)
	}
}

func TestHenselLiftGeneralNewtonPolygonRootValuationsRootsInZpReplay(t *testing.T) {
	for file, rows := range map[string]int{"newton": 323, "roots_in_zp": 59, "general_hensel": 250} {
		data := fixtureValue(os.ReadFile("../tests/data/" + file + ".tsv"))
		report := replayReport{}
		for _, line := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
			if strings.HasPrefix(line, "#") {
				continue
			}
			a := strings.Split(line, "\t")
			args, errorCol := []string{a[4]}, 5
			switch file {
			case "roots_in_zp":
				args, errorCol = []string{a[4], a[5]}, 6
			case "general_hensel":
				args, errorCol = []string{a[4], a[5], a[6]}, 7
			}
			got, err := henselReplay(a[0], parseUint(a[2]), append(args, fields(a[3])...))
			report.Rows++
			if a[errorCol] != "-" {
				report.ErrorRows++
				convertCheck(t, errorOK(a[errorCol], err), line)
			} else {
				want := a[errorCol+1]
				if want == "-" {
					want = ""
				}
				convertCheck(t, err == nil && strings.Join(got, ";") == want, line)
			}
		}
		t.Logf("%s.tsv: %+v", file, report)
		convertCheck(t, report.Rows >= rows, report)
	}
}
