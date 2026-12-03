package padic

import (
	"errors"
	"math/big"
	"strconv"
	"testing"
)

func TestFromIntegerFromRationalReplay(t *testing.T) {
	for _, c := range []struct {
		name            string
		rows, errors, x int
	}{
		{"from_integer", 286, 38, 0}, {"from_rational", 281, 35, 246},
	} {
		r := replay(t, c.name, func(p uint64, a []string) ([]string, error) {
			var x Padic
			var err error
			if c.name == "from_integer" {
				x, err = FromInteger(p, parseInt(a[0]), convertPrecision(a[1]))
			} else {
				x, err = FromRational(p, parseInt(a[0]), parseInt(a[1]), convertPrecision(a[2]))
			}
			return show(x), err
		})
		t.Logf("exact.tsv %s: %+v", c.name, r)
		if r.Rows != c.rows || r.ErrorRows != c.errors || r.XRows != c.x || r.WorstError != 0 {
			t.Fatalf("unexpected report: %+v", r)
		}
	}
}

func stripConvert(p, n int64) (int32, int64) {
	v := int32(0)
	for n%p == 0 {
		n /= p
		v++
	}
	return v, n
}

// Port of tests/convert.rs defining_relations, using integer congruences.
func TestFromIntegerFromRationalDefiningRelations(t *testing.T) {
	for _, p := range []uint64{2, 3, 5, 7, 101} {
		for num := int64(-40); num < 40; num++ {
			for _, den := range []int64{1, 3, -4, 9, 10} {
				x, err := FromRational(p, big.NewInt(num), big.NewInt(den), 6)
				if err != nil {
					t.Fatal(err)
				}
				if num == 0 {
					if !x.IsZero() || x.AbsolutePrecision() != 6 {
						t.Fatal(x)
					}
					continue
				}
				a, n := stripConvert(new(big.Int).SetUint64(p).Int64(), num)
				b, d := stripConvert(new(big.Int).SetUint64(p).Int64(), den)
				m := new(big.Int).Exp(new(big.Int).SetUint64(p), big.NewInt(6), nil)
				diff := new(big.Int).Sub(big.NewInt(n), new(big.Int).Mul(big.NewInt(d), new(big.Int).SetUint64(x.Unit())))
				if x.Valuation() != a-b || diff.Mod(diff, m).Sign() != 0 {
					t.Fatalf("%d %d/%d: %v", p, num, den, x)
				}
			}
		}
		prec := uint32(1)
		for r := uint32(1); r <= 20; r++ {
			if _, ok := primePower(p, r); ok {
				prec = r
			}
		}
		for n := int64(1); n < 200; n++ {
			x := fixtureValue(FromInteger(p, big.NewInt(n), prec))
			back := new(big.Int).Exp(new(big.Int).SetUint64(p), big.NewInt(int64(x.Valuation())), nil)
			back.Mul(back, new(big.Int).SetUint64(x.Unit()))
			if back.Cmp(big.NewInt(n)) != 0 {
				t.Fatal(n, x)
			}
		}
	}
	x := fixtureValue(FromInteger(7, big.NewInt(-1), 3))
	if x.Unit() != 342 {
		t.Fatal(x)
	}
	for _, c := range []struct {
		p    uint64
		den  int64
		name string
	}{{4, 0, "p"}, {5, 0, "den"}} {
		_, err := FromRational(c.p, big.NewInt(1), big.NewInt(c.den), 0)
		checkConvertError(t, err, c.name)
	}
}

func checkConvertError(t *testing.T, err error, name string) {
	t.Helper()
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != name {
		t.Fatalf("want InvalidInput:%s, got %v", name, err)
	}
}

func TestFromIntegerValidationAndOwnership(t *testing.T) {
	for _, c := range []struct {
		p    uint64
		prec uint32
		name string
	}{{4, 0, "p"}, {5, 0, "prec"}, {2, 63, "prec"}} {
		_, err := FromInteger(c.p, big.NewInt(1), c.prec)
		checkConvertError(t, err, c.name)
	}
	num, den := big.NewInt(-18), big.NewInt(-3)
	_, err := FromRational(3, num, den, 4)
	if err != nil || num.Int64() != -18 || den.Int64() != -3 {
		t.Fatal("mutated inputs", err)
	}
}

func convertPrecision(s string) uint32 {
	v, err := strconv.ParseUint(s, 10, 32)
	if err != nil {
		panic(err)
	}
	return uint32(v)
}

func TestFromIntegerInputBounds(t *testing.T) {
	checkConvertError(t, checkPrime("base", 4), "base")
	limit := new(big.Int).Lsh(big.NewInt(1), 127)
	for _, n := range []*big.Int{nil, limit, new(big.Int).Sub(new(big.Int).Neg(limit), big.NewInt(1))} {
		_, err := FromInteger(3, n, 4)
		checkConvertError(t, err, "n")
		_, err = FromRational(3, n, big.NewInt(1), 4)
		checkConvertError(t, err, "num")
		_, err = FromRational(3, big.NewInt(1), n, 4)
		checkConvertError(t, err, "den")
	}
}
