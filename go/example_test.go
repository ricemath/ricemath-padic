package padic_test

import (
	"errors"
	"fmt"
	"math/big"

	padic "github.com/ricemath/ricemath-padic-rust/go"
)

func ExampleAdd() {
	// docs:start
	a, err := padic.NewPadic(2, -2, 153, 10)
	if err != nil {
		panic(err)
	}
	b, err := padic.NewPadic(2, 5, 2756481364555852603, 62)
	if err != nil {
		panic(err)
	}
	sum, err := padic.Add(&a, &b)
	if err != nil {
		panic(err)
	}
	fmt.Printf("add: val=%d unit=%d prec=%d\n", sum.Valuation(), sum.Unit(), sum.Precision())
	// docs:end

	// Output:
	// add: val=-2 unit=537 prec=10
}

func ExampleFromInteger() {
	x, err := padic.FromInteger(2, big.NewInt(1), 1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("from_integer: val=%d unit=%d prec=%d\n", x.Valuation(), x.Unit(), x.Precision())
	// Output:
	// from_integer: val=0 unit=1 prec=1
}

func ExampleRootsModP() {
	var roots [2]uint64
	n, err := padic.RootsModP(2, []int64{-2, 0, 1}, roots[:])
	if err != nil {
		panic(err)
	}
	fmt.Printf("roots_mod_p: count=%d roots=%v\n", n, roots[:n])
	// Output:
	// roots_mod_p: count=1 roots=[0]
}

func ExampleSqrt() {
	x, err := padic.NewPadic(2, 0, 1, 3)
	if err != nil {
		panic(err)
	}
	root, err := padic.Sqrt(&x)
	if err != nil {
		panic(err)
	}
	fmt.Printf("sqrt: val=%d unit=%d prec=%d\n", root.Valuation(), root.Unit(), root.Precision())
	// Output:
	// sqrt: val=0 unit=1 prec=2
}

func Example_errors() {
	// docs:start
	_, err := padic.Valuation(2, big.NewInt(0))
	fmt.Printf("no value: %t\n", errors.Is(err, padic.ErrNoValue))
	var detail *padic.NoValueError
	if errors.As(err, &detail) {
		fmt.Printf("reason: %s\n", detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
	// docs:end

	// Output:
	// no value: true
	// reason: the valuation of 0 is infinite
	// error: no value: the valuation of 0 is infinite
}
