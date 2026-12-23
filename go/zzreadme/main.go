package main

import (
	"errors"
	"fmt"
	"math/big"

	padic "ricemath.com/padic"
)

func main() {
	_, err := padic.Valuation(2, big.NewInt(0))
	fmt.Printf("no value: %t\n", errors.Is(err, padic.ErrNoValue))
	var detail *padic.NoValueError
	if errors.As(err, &detail) {
		fmt.Printf("reason: %s\n", detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
}
