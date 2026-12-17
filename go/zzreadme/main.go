package main

import (
	"fmt"
	"math/big"

	padic "ricemath.com/padic"
)

var _ = big.NewInt

func ex0() {
v, err := padic.Valuation(2, big.NewInt(40))
if err != nil {
	panic(err)
}
fmt.Println(v)
}

func ex1() {
v, err := padic.RationalValuation(3, big.NewInt(18), big.NewInt(5))
if err != nil {
	panic(err)
}
fmt.Println(v)
}

func ex2() {
v, err := padic.FactorialValuation(5, 100)
if err != nil {
	panic(err)
}
fmt.Println(v)
}

func ex3() {
v, err := padic.BinomialValuation(2, 10, 3)
if err != nil {
	panic(err)
}
fmt.Println(v)
}

func ex4() {
top, bottom, err := padic.PadicAbs(2, big.NewInt(40), big.NewInt(3))
if err != nil {
	panic(err)
}
fmt.Println(top, bottom)
}

func ex5() {
x, err := padic.FromInteger(7, big.NewInt(100), 4)
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation(), x.Unit(), x.Precision())
}

func ex6() {
x, err := padic.FromRational(5, big.NewInt(1), big.NewInt(3), 4)
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation(), x.Unit(), x.Precision())
}

func ex7() {
x, err := padic.Teichmuller(7, 2, 5)
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation(), x.Unit(), x.Precision())
}

func ex8() {
x, err := padic.FromDigits(5, 0, []uint64{1, 2, 3})
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation(), x.Unit(), x.Precision())
}

func ex9() {
a, err := padic.NewPadic(5, 0, 7, 3)
if err != nil {
	panic(err)
}
b, err := padic.NewPadic(5, 0, 12, 3)
if err != nil {
	panic(err)
}
s, err := padic.Add(&a, &b)
if err != nil {
	panic(err)
}
fmt.Println(s.Valuation(), s.Unit(), s.Precision())
}

func ex10() {
a, err := padic.NewPadic(5, 0, 7, 3)
if err != nil {
	panic(err)
}
b, err := padic.NewPadic(5, 0, 12, 3)
if err != nil {
	panic(err)
}
d, err := padic.Sub(&a, &b)
if err != nil {
	panic(err)
}
fmt.Println(d.Valuation(), d.Unit(), d.Precision())
}

func ex11() {
a, err := padic.NewPadic(5, 0, 7, 3)
if err != nil {
	panic(err)
}
n := padic.Neg(&a)
fmt.Println(n.Valuation(), n.Unit(), n.Precision())
}

func ex12() {
a, err := padic.NewPadic(5, 0, 7, 3)
if err != nil {
	panic(err)
}
b, err := padic.NewPadic(5, 0, 12, 3)
if err != nil {
	panic(err)
}
m, err := padic.Mul(&a, &b)
if err != nil {
	panic(err)
}
fmt.Println(m.Valuation(), m.Unit(), m.Precision())
}

func ex13() {
a, err := padic.NewPadic(5, 0, 7, 3)
if err != nil {
	panic(err)
}
b, err := padic.NewPadic(5, 0, 12, 3)
if err != nil {
	panic(err)
}
q, err := padic.Div(&a, &b)
if err != nil {
	panic(err)
}
fmt.Println(q.Valuation(), q.Unit(), q.Precision())
}

func ex14() {
a, err := padic.NewPadic(5, 0, 7, 3)
if err != nil {
	panic(err)
}
r, err := padic.Inverse(&a)
if err != nil {
	panic(err)
}
fmt.Println(r.Valuation(), r.Unit(), r.Precision())
}

func ex15() {
a, err := padic.NewPadic(5, 0, 7, 3)
if err != nil {
	panic(err)
}
r, err := padic.Pow(&a, 3)
if err != nil {
	panic(err)
}
fmt.Println(r.Valuation(), r.Unit(), r.Precision())
}

func ex16() {
a, err := padic.NewPadic(5, 0, 38, 3)
if err != nil {
	panic(err)
}
out := make([]uint64, 62)
n, err := padic.Digits(&a, out)
if err != nil {
	panic(err)
}
fmt.Println(n, out[:n])
}

func ex17() {
x, err := padic.FromRational(7, big.NewInt(3), big.NewInt(4), 10)
if err != nil {
	panic(err)
}
top, bottom, err := padic.ToRational(&x)
if err != nil {
	panic(err)
}
fmt.Println(top, bottom)
}

func ex18() {
vals := make([]padic.Padic, 3)
for i, u := range []uint64{1, 2, 4} {
	v, err := padic.NewPadic(3, 0, u, 2)
	if err != nil {
		panic(err)
	}
	vals[i] = v
}
out := make([]padic.Padic, 3)
n, err := padic.MahlerCoefficients(vals, out)
if err != nil {
	panic(err)
}
for _, c := range out[:n] {
	fmt.Println(c.Valuation(), c.Unit(), c.Precision())
}
}

func ex19() {
coeffs := make([]padic.Padic, 3)
for i, u := range []uint64{1, 1, 2} {
	c, err := padic.NewPadic(3, 0, u, 2)
	if err != nil {
		panic(err)
	}
	coeffs[i] = c
}
out := make([]padic.Padic, 3)
n, err := padic.MahlerValues(coeffs, out)
if err != nil {
	panic(err)
}
for _, v := range out[:n] {
	fmt.Println(v.Valuation(), v.Unit(), v.Precision())
}
}

func ex20() {
x, err := padic.NewPadic(5, 0, 3, 4)
if err != nil {
	panic(err)
}
g, err := padic.MoritaGamma(&x)
if err != nil {
	panic(err)
}
fmt.Println(g.Valuation(), g.Unit(), g.Precision())
}

func ex21() {
x, err := padic.FactorialUnit(5, 10, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation(), x.Unit(), x.Precision())
}

func ex22() {
x, err := padic.FactorialPadic(5, 10, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation(), x.Unit(), x.Precision())
}

func ex23() {
x, err := padic.BinomialPadic(5, 10, 3, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation(), x.Unit(), x.Precision())
}

func ex24() {
roots := make([]uint64, 2)
n, err := padic.RootsModP(7, []int64{-2, 0, 1}, roots)
if err != nil {
	panic(err)
}
fmt.Println(n, roots[:n])
}

func ex25() {
x, err := padic.HenselLift(7, []int64{-2, 0, 1}, 3, 5)
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation(), x.Unit(), x.Precision())
}

func ex26() {
x, err := padic.HenselLiftGeneral(2, []int64{-17, 0, 1}, 1, 3, 10)
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation(), x.Unit(), x.Precision())
}

func ex27() {
roots := make([]padic.Padic, 2)
n, err := padic.SimpleRoots(7, []int64{-2, 0, 1}, 4, roots)
if err != nil {
	panic(err)
}
for _, r := range roots[:n] {
	fmt.Println(r.Valuation(), r.Unit(), r.Precision())
}
}

func ex28() {
pts := make([]padic.Vertex, 3)
n, err := padic.NewtonPolygon(2, []int64{4, 2, 1}, pts)
if err != nil {
	panic(err)
}
fmt.Println(n, pts[:n])
}

func ex29() {
vs := make([]padic.RootValuation, 3)
n, err := padic.RootValuations(2, []int64{4, 2, 1}, vs)
if err != nil {
	panic(err)
}
fmt.Println(n, vs[:n])
}

func ex30() {
roots := make([]padic.Padic, 2)
n, err := padic.RootsInZp(7, []int64{-2, 0, 1}, 4, roots)
if err != nil {
	panic(err)
}
for _, r := range roots[:n] {
	fmt.Println(r.Valuation(), r.Unit(), r.Precision())
}
}

func ex31() {
x, err := padic.NewPadic(7, 0, 2, 4)
if err != nil {
	panic(err)
}
r, err := padic.Sqrt(&x)
if err != nil {
	panic(err)
}
fmt.Println(r.Valuation(), r.Unit(), r.Precision())
}

func ex32() {
x, err := padic.NewPadic(7, 0, 3, 4)
if err != nil {
	panic(err)
}
ok, err := padic.IsSquare(&x)
if err != nil {
	panic(err)
}
fmt.Println(ok)
}

func ex33() {
a, err := padic.NewPadic(7, 0, 3, 2)
if err != nil {
	panic(err)
}
b, err := padic.NewPadic(7, 1, 1, 2)
if err != nil {
	panic(err)
}
s, err := padic.HilbertSymbol(&a, &b)
if err != nil {
	panic(err)
}
fmt.Println(s)
}

func ex34() {
x, err := padic.NewPadic(7, 1, 3, 2)
if err != nil {
	panic(err)
}
c, err := padic.SquareClass(&x)
if err != nil {
	panic(err)
}
fmt.Println(c)
}

func ex35() {
a, err := padic.NewPadic(7, 0, 1, 2)
if err != nil {
	panic(err)
}
b, err := padic.NewPadic(7, 1, 3, 2)
if err != nil {
	panic(err)
}
d, err := padic.FormDiscriminant([]padic.Padic{a, b})
if err != nil {
	panic(err)
}
fmt.Println(d)
}

func ex36() {
a, err := padic.NewPadic(7, 0, 1, 2)
if err != nil {
	panic(err)
}
b, err := padic.NewPadic(7, 1, 3, 2)
if err != nil {
	panic(err)
}
h, err := padic.HasseInvariant([]padic.Padic{a, b})
if err != nil {
	panic(err)
}
fmt.Println(h)
}

func ex37() {
a, err := padic.NewPadic(7, 0, 1, 2)
if err != nil {
	panic(err)
}
b, err := padic.NewPadic(7, 1, 3, 2)
if err != nil {
	panic(err)
}
ok, err := padic.IsIsotropic([]padic.Padic{a, b})
if err != nil {
	panic(err)
}
fmt.Println(ok)
}

func ex38() {
x, err := padic.NewPadic(5, 0, 6, 4)
if err != nil {
	panic(err)
}
l, err := padic.Log(&x)
if err != nil {
	panic(err)
}
fmt.Println(l.Valuation(), l.Unit(), l.Precision())
}

func ex39() {
x, err := padic.NewPadic(5, 1, 2, 3)
if err != nil {
	panic(err)
}
e, err := padic.Exp(&x)
if err != nil {
	panic(err)
}
fmt.Println(e.Valuation(), e.Unit(), e.Precision())
}

func ex40() {
x, err := padic.NewPadic(5, 0, 7, 3)
if err != nil {
	panic(err)
}
u, err := padic.PrincipalUnit(&x)
if err != nil {
	panic(err)
}
fmt.Println(u.Valuation(), u.Unit(), u.Precision())
}

func ex41() {
x, err := padic.NewPadic(5, 0, 6, 3)
if err != nil {
	panic(err)
}
a, err := padic.NewPadic(5, 0, 2, 3)
if err != nil {
	panic(err)
}
r, err := padic.UnitPower(&x, &a)
if err != nil {
	panic(err)
}
fmt.Println(r.Valuation(), r.Unit(), r.Precision())
}

func ex42() {
x, err := padic.NewPadic(5, 0, 6, 3)
if err != nil {
	panic(err)
}
r, err := padic.PrincipalRoot(&x, 3)
if err != nil {
	panic(err)
}
fmt.Println(r.Valuation(), r.Unit(), r.Precision())
}

func ex43() {
c, err := padic.NthRootCount(7, 3)
if err != nil {
	panic(err)
}
fmt.Println(c)
}

func ex44() {
x, err := padic.NewPadic(7, 0, 8, 3)
if err != nil {
	panic(err)
}
ok, err := padic.IsNthPower(&x, 3)
if err != nil {
	panic(err)
}
fmt.Println(ok)
}

func ex45() {
x, err := padic.NewPadic(7, 0, 8, 3)
if err != nil {
	panic(err)
}
r, err := padic.NthRoot(&x, 3)
if err != nil {
	panic(err)
}
fmt.Println(r.Valuation(), r.Unit(), r.Precision())
}

func ex46() {
x, err := padic.NewPadic(5, 2, 7, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.Prime(), x.Valuation(), x.Unit(), x.Precision())
}

func ex47() {
z, err := padic.Zero(5, 4)
if err != nil {
	panic(err)
}
fmt.Println(z.IsZero(), z.AbsolutePrecision())
}

func ex48() {
x, err := padic.NewPadic(5, 2, 7, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.Prime())
}

func ex49() {
x, err := padic.NewPadic(5, 2, 7, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.Valuation())
}

func ex50() {
x, err := padic.NewPadic(5, 2, 7, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.Unit())
}

func ex51() {
x, err := padic.NewPadic(5, 2, 7, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.Precision())
}

func ex52() {
x, err := padic.NewPadic(5, 2, 7, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.AbsolutePrecision())
}

func ex53() {
x, err := padic.NewPadic(5, 2, 7, 3)
if err != nil {
	panic(err)
}
fmt.Println(x.IsZero())
}

func main() {
	fmt.Println("=== 0")
	ex0()
	fmt.Println("=== 1")
	ex1()
	fmt.Println("=== 2")
	ex2()
	fmt.Println("=== 3")
	ex3()
	fmt.Println("=== 4")
	ex4()
	fmt.Println("=== 5")
	ex5()
	fmt.Println("=== 6")
	ex6()
	fmt.Println("=== 7")
	ex7()
	fmt.Println("=== 8")
	ex8()
	fmt.Println("=== 9")
	ex9()
	fmt.Println("=== 10")
	ex10()
	fmt.Println("=== 11")
	ex11()
	fmt.Println("=== 12")
	ex12()
	fmt.Println("=== 13")
	ex13()
	fmt.Println("=== 14")
	ex14()
	fmt.Println("=== 15")
	ex15()
	fmt.Println("=== 16")
	ex16()
	fmt.Println("=== 17")
	ex17()
	fmt.Println("=== 18")
	ex18()
	fmt.Println("=== 19")
	ex19()
	fmt.Println("=== 20")
	ex20()
	fmt.Println("=== 21")
	ex21()
	fmt.Println("=== 22")
	ex22()
	fmt.Println("=== 23")
	ex23()
	fmt.Println("=== 24")
	ex24()
	fmt.Println("=== 25")
	ex25()
	fmt.Println("=== 26")
	ex26()
	fmt.Println("=== 27")
	ex27()
	fmt.Println("=== 28")
	ex28()
	fmt.Println("=== 29")
	ex29()
	fmt.Println("=== 30")
	ex30()
	fmt.Println("=== 31")
	ex31()
	fmt.Println("=== 32")
	ex32()
	fmt.Println("=== 33")
	ex33()
	fmt.Println("=== 34")
	ex34()
	fmt.Println("=== 35")
	ex35()
	fmt.Println("=== 36")
	ex36()
	fmt.Println("=== 37")
	ex37()
	fmt.Println("=== 38")
	ex38()
	fmt.Println("=== 39")
	ex39()
	fmt.Println("=== 40")
	ex40()
	fmt.Println("=== 41")
	ex41()
	fmt.Println("=== 42")
	ex42()
	fmt.Println("=== 43")
	ex43()
	fmt.Println("=== 44")
	ex44()
	fmt.Println("=== 45")
	ex45()
	fmt.Println("=== 46")
	ex46()
	fmt.Println("=== 47")
	ex47()
	fmt.Println("=== 48")
	ex48()
	fmt.Println("=== 49")
	ex49()
	fmt.Println("=== 50")
	ex50()
	fmt.Println("=== 51")
	ex51()
	fmt.Println("=== 52")
	ex52()
	fmt.Println("=== 53")
	ex53()
}
