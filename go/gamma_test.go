package padic

import (
	"io/fs"
	"os"
	"regexp"
	"strings"
	"testing"
)

var ports = map[string]any{
	"add": Add, "sub": Sub, "neg": Neg, "mul": Mul, "div": Div, "inverse": Inverse, "pow": Pow,
	"from_integer": FromInteger, "from_rational": FromRational, "digits": Digits, "from_digits": FromDigits, "to_rational": ToRational, "mahler_coefficients": MahlerCoefficients, "mahler_values": MahlerValues,
	"roots_mod_p": RootsModP, "hensel_lift": HenselLift, "hensel_lift_general": HenselLiftGeneral, "simple_roots": SimpleRoots, "newton_polygon": NewtonPolygon, "root_valuations": RootValuations, "roots_in_zp": RootsInZp,
	"sqrt": Sqrt, "is_square": IsSquare, "teichmuller": Teichmuller, "hilbert_symbol": HilbertSymbol, "square_class": SquareClass, "form_discriminant": FormDiscriminant, "hasse_invariant": HasseInvariant, "is_isotropic": IsIsotropic,
	"log": Log, "exp": Exp, "principal_unit": PrincipalUnit, "unit_power": UnitPower, "principal_root": PrincipalRoot, "nth_root_count": NthRootCount, "is_nth_power": IsNthPower, "nth_root": NthRoot,
	"valuation": Valuation, "rational_valuation": RationalValuation, "factorial_valuation": FactorialValuation, "binomial_valuation": BinomialValuation, "padic_abs": PadicAbs,
	"morita_gamma": MoritaGamma, "factorial_unit": FactorialUnit, "factorial_padic": FactorialPadic, "binomial_padic": BinomialPadic,
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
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

func TestMoritaGammaPrecisionAndInputBoundaries(t *testing.T) {
	x := fixtureValue(FromInteger(2, parseInt("3"), 2))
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
