package main

import (
	"fmt"

	padic "ricemath.com/padic"
)

func main() {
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
	
}
