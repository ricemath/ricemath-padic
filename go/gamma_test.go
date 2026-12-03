package padic

import (
	"io/fs"
	"math/big"
	"os"
	"regexp"
	"strings"
	"testing"
)

func TestMoritaGammaReplay(t *testing.T) {
	r := replayPadic(t, "morita_gamma", MoritaGamma)
	t.Logf("exact.tsv morita_gamma: %+v", r)
	convertCheck(t, r.Rows == 119 && r.ErrorRows == 17 && r.WorstError == 0, r)
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"add": Add, "sub": Sub, "neg": Neg, "mul": Mul, "div": Div, "inverse": Inverse, "pow": Pow,
		"from_integer": FromInteger, "from_rational": FromRational, "digits": Digits, "from_digits": FromDigits, "to_rational": ToRational, "mahler_coefficients": MahlerCoefficients, "mahler_values": MahlerValues,
		"roots_mod_p": RootsModP, "hensel_lift": HenselLift, "hensel_lift_general": HenselLiftGeneral, "simple_roots": SimpleRoots, "newton_polygon": NewtonPolygon, "root_valuations": RootValuations, "roots_in_zp": RootsInZp,
		"sqrt": Sqrt, "is_square": IsSquare, "teichmuller": Teichmuller, "hilbert_symbol": HilbertSymbol, "square_class": SquareClass, "form_discriminant": FormDiscriminant, "hasse_invariant": HasseInvariant, "is_isotropic": IsIsotropic,
		"log": Log, "exp": Exp, "principal_unit": PrincipalUnit, "unit_power": UnitPower, "principal_root": PrincipalRoot, "nth_root_count": NthRootCount, "is_nth_power": IsNthPower, "nth_root": NthRoot,
		"valuation": Valuation, "rational_valuation": RationalValuation, "factorial_valuation": FactorialValuation, "binomial_valuation": BinomialValuation, "padic_abs": PadicAbs,
		"morita_gamma": MoritaGamma, "factorial_unit": FactorialUnit, "factorial_padic": FactorialPadic, "binomial_padic": BinomialPadic,
	}
	names := map[string]bool{}
	re := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)\(`)
	for _, module := range []string{"arith", "convert", "expansion", "gamma", "hensel", "logexp", "roots", "valuation"} {
		data := fixtureValue(fs.ReadFile(os.DirFS("../src"), module+".rs"))
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, m := range re.FindAllStringSubmatch(source, -1) {
			names[m[1]] = true
			convertCheck(t, ports[m[1]] != nil, m[1])
		}
	}
	convertCheck(t, len(names) == 46 && len(ports) == len(names), names)
	for name := range ports {
		convertCheck(t, names[name], name)
	}
}

func TestMoritaGammaFunctionalEquationEndpointsAndReflection(t *testing.T) {
	for _, p := range []uint64{3, 5, 7} {
		m, _ := primePower(p, 4)
		for n := int64(0); n < 200; n++ {
			x := fixtureValue(FromInteger(p, big.NewInt(n), 4))
			next := fixtureValue(FromInteger(p, big.NewInt(n+1), 4))
			g := fixtureValue(MoritaGamma(&x))
			h := fixtureValue(MoritaGamma(&next))
			factor := uint64(n)
			if factor%p == 0 {
				factor = 1
			}
			convertCheck(t, h.Unit()%m == (m-mulMod(factor, g.Unit(), m))%m && h.Valuation() == 0 && h.Precision() >= 4, n)
			if n <= 1 {
				want := uint64(1)
				if n == 1 {
					want = m - 1
				}
				convertCheck(t, g == fixtureValue(NewPadic(p, 0, want, 4)), g)
			}
		}
		for n := int64(-10); n < 10; n++ {
			x := fixtureValue(FromInteger(p, big.NewInt(n), 4))
			y := fixtureValue(FromInteger(p, big.NewInt(1-n), 4))
			g := fixtureValue(MoritaGamma(&x))
			h := fixtureValue(MoritaGamma(&y))
			a := ((n-1)%int64(p&0x7fffffffffffffff)+int64(p&0x7fffffffffffffff))%int64(p&0x7fffffffffffffff) + 1
			want := uint64(1)
			if a%2 != 0 {
				want = m - 1
			}
			convertCheck(t, mulMod(g.Unit(), h.Unit(), m) == want, n)
		}
	}
}

func TestMoritaGammaPrecisionAndInputBoundaries(t *testing.T) {
	x := fixtureValue(FromInteger(2, big.NewInt(3), 2))
	convertCheck(t, fixtureValue(MoritaGamma(&x)).Precision() == 1, x)
	for _, c := range []struct {
		x    Padic
		want string
	}{
		{fixtureValue(NewPadic(1048583, -1, 1, 1)), "InvalidInput:x"},
		{fixtureValue(Zero(1048583, 0)), "InvalidInput:x"},
		{fixtureValue(NewPadic(5, -1, 1, 4)), "NoValue"},
		{fixtureValue(Zero(5, 0)), "NoValue"},
	} {
		_, e := MoritaGamma(&c.x)
		convertCheck(t, errorOK(c.want, e), e)
	}
	x = fixtureValue(NewPadic(5, 1<<30, 1, 1))
	convertCheck(t, fixtureValue(MoritaGamma(&x)) == fixtureValue(NewPadic(5, 0, 1, 8)), x)
}

func TestFactorialUnitFactorialPadicBinomialPadic(t *testing.T) {
	for _, p := range []uint64{2, 3, 5, 7} {
		for n := int64(0); n <= 30; n++ {
			want := fixtureValue(FromInteger(p, new(big.Int).MulRange(1, n), 4))
			got := fixtureValue(FactorialPadic(p, uint64(n), 4))
			u := fixtureValue(FactorialUnit(p, uint64(n), 4))
			convertCheck(t, got == want && u.Unit() == want.Unit() && u.Valuation() == 0, n)
			for k := int64(0); k <= n; k++ {
				want = fixtureValue(FromInteger(p, new(big.Int).Binomial(n, k), 4))
				convertCheck(t, fixtureValue(BinomialPadic(p, uint64(n), uint64(k), 4)) == want, k)
			}
		}
	}
	for _, c := range []struct {
		p, n, k uint64
		r       uint32
		want    string
	}{{4, 0, 1, 0, "InvalidInput:p"}, {1048583, 0, 1, 1, "InvalidInput:p"}, {5, 0, 1, 0, "InvalidInput:prec"}, {5, 0, 1, 4, "InvalidInput:k"}} {
		_, e := BinomialPadic(c.p, c.n, c.k, c.r)
		convertCheck(t, errorOK(c.want, e), e)
	}
	_, e := FactorialPadic(2, ^uint64(0), 4)
	convertCheck(t, errorOK("NoValue", e), e)
}
