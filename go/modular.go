package padic

import (
	"math/big"
	"math/bits"
)

// mulMod computes a*b mod m with a full 128-bit product; m >= 1.
func mulMod(a, b, m uint64) uint64 {
	hi, lo := bits.Mul64(a, b)
	_, rem := bits.Div64(hi%m, lo, m)
	return rem
}

func powMod(b, e, m uint64) uint64 {
	base, acc := b%m, uint64(1)%m
	for e > 0 {
		if e&1 == 1 {
			acc = mulMod(acc, base, m)
		}
		base = mulMod(base, base, m)
		e >>= 1
	}
	return acc
}

// invMod uses Euclid's steps, keeping coefficients modulo m to avoid signed overflow.
func invMod(a, m uint64) (uint64, bool) {
	r0, r1, t0, t1 := m, a%m, uint64(0), uint64(1)%m
	for r1 != 0 {
		q := r0 / r1
		r0, r1 = r1, r0%r1
		product := mulMod(q, t1, m)
		next := t0 - product
		if t0 < product {
			next = m - (product - t0)
		}
		t0, t1 = t1, next
	}
	if r0 != 1 {
		return 0, false
	}
	return t0, true
}

func isPrime(n uint64) bool {
	bases := [...]uint64{2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37}
	if n < 2 {
		return false
	}
	for _, b := range bases {
		if n%b == 0 {
			return n == b
		}
	}
	s := bits.TrailingZeros64(n - 1)
	d := (n - 1) >> s
	for _, b := range bases {
		if !primeWitness(b, d, n, s) {
			return false
		}
	}
	return true
}

func primeWitness(b, d, n uint64, s int) bool {
	y := powMod(b, d, n)
	if y == 1 || y == n-1 {
		return true
	}
	for i := 1; i < s; i++ {
		y = mulMod(y, y, n)
		if y == n-1 {
			return true
		}
	}
	return false
}

func checkPrime(name string, p uint64) error {
	if !isPrime(p) {
		return &InvalidInputError{Name: name, Reason: "must be a prime"}
	}
	return nil
}

func primePower(p uint64, n uint32) (uint64, bool) {
	acc := uint64(1)
	for range n {
		if p > maxModulus/acc {
			return 0, false
		}
		acc *= p
	}
	return acc, true
}

// residue accepts signed integers, including the full Rust i128 domain.
func residue(n *big.Int, m uint64) uint64 {
	return new(big.Int).Mod(n, new(big.Int).SetUint64(m)).Uint64()
}

// splitValuation preserves n and supports the full Rust u128 domain.
func splitValuation(p uint64, n *big.Int) (uint32, *big.Int) {
	v, unit := uint32(0), new(big.Int).Set(n)
	q, r, divisor := new(big.Int), new(big.Int), new(big.Int).SetUint64(p)
	for unit.Sign() != 0 {
		q.QuoRem(unit, divisor, r)
		if r.Sign() != 0 {
			break
		}
		unit.Set(q)
		v++
	}
	return v, unit
}
