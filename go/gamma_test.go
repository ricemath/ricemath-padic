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
			g, h := gammaAt(p, n), gammaAt(p, n+1)
			factor := uint64(n)
			if factor%p == 0 {
				factor = 1
			}
			convertCheck(t, h.Unit()%m == (m-mulMod(factor, g.Unit(), m))%m && h.Valuation() == 0 && h.Precision() >= 4, n)
			if n <= 1 {
				convertCheck(t, g == fixtureValue(NewPadic(p, 0, powMod(m-1, uint64(n), m), 4)), g)
			}
		}
		for n := int64(-10); n < 10; n++ {
			g, h := gammaAt(p, n), gammaAt(p, 1-n)
			a := ((n-1)%int64(p&0x7fffffffffffffff)+int64(p&0x7fffffffffffffff))%int64(p&0x7fffffffffffffff) + 1
			want := powMod(m-1, uint64(a&127), m)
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

func TestFactorialUnitFactorialPadicBinomialPadicReplay(t *testing.T) {
	replayData(t, "factorial", 617, func(a []string) ([]string, error) {
		p, n, k, r := parseUint(a[1]), parseUint(a[2]), parseUint(a[3]), convertPrecision(a[4])
		y, err := Padic{}, error(nil)
		if a[0] == "binomial_padic" {
			y, err = BinomialPadic(p, n, k, r)
		} else {
			y, err = map[string]func(uint64, uint64, uint32) (Padic, error){"factorial_unit": FactorialUnit, "factorial_padic": FactorialPadic}[a[0]](p, n, r)
		}
		return show(y), err
	})
}

func gammaAt(p uint64, n int64) Padic {
	x := fixtureValue(FromInteger(p, big.NewInt(n), 4))
	return fixtureValue(MoritaGamma(&x))
}
