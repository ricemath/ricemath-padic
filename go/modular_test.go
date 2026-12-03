package padic

import (
	"math/big"
	"testing"
)

// Rust modular.rs coverage: primes -> TestPadicPrimes; modular -> TestPadicModular.
func TestPadicPrimes(t *testing.T) {
	found := 0
	for n := uint64(0); n < 30; n++ {
		want := false
		for _, p := range []uint64{2, 3, 5, 7, 11, 13, 17, 19, 23, 29} {
			want = want || n == p
		}
		if isPrime(n) != want {
			t.Fatalf("isPrime(%d)", n)
		}
		if want {
			found++
		}
	}
	if found != 10 {
		t.Fatal(found)
	}
	for _, c := range []struct {
		n     uint64
		prime bool
	}{{1<<61 - 1, true}, {18446744073709551557, true}, {^uint64(0), false}, {3215031751, false}, {3825123056546413051, false}} {
		if isPrime(c.n) != c.prime {
			t.Fatalf("isPrime(%d)", c.n)
		}
	}
	checkPadicError(t, checkPrime("p", 4), "p")
	checkPadicError(t, checkPrime("p", 7), "")
}

func TestPadicModular(t *testing.T) {
	m := uint64(1<<61 - 1)
	if mulMod(m-1, m-1, m) != 1 || powMod(3, 0, 1) != 0 || powMod(2, 10, 1000) != 24 {
		t.Fatal("modular products")
	}
	for _, c := range []struct {
		a, m, want uint64
		ok         bool
	}{{3, 625, 417, true}, {5, 625, 0, false}, {4, 1, 0, true}, {2, ^uint64(0), 1 << 63, true}} {
		if got, ok := invMod(c.a, c.m); ok != c.ok || got != c.want {
			t.Fatalf("inverse %+v: %d %v", c, got, ok)
		}
	}
	for _, c := range []struct {
		p    uint64
		n    uint32
		want uint64
		ok   bool
	}{{2, 62, 1 << 62, true}, {2, 63, 0, false}, {3, 0, 1, true}, {^uint64(0), 2, 0, false}} {
		if got, ok := primePower(c.p, c.n); got != c.want || ok != c.ok {
			t.Fatalf("power %+v: %d %v", c, got, ok)
		}
	}
	min128 := new(big.Int).Neg(new(big.Int).Lsh(big.NewInt(1), 127))
	if residue(big.NewInt(-1), 9) != 8 || residue(min128, 7) != 5 {
		t.Fatal("signed residue")
	}
	for _, c := range []struct {
		p    uint64
		n    *big.Int
		v    uint32
		unit *big.Int
	}{{2, big.NewInt(96), 5, big.NewInt(3)}, {3, new(big.Int).Lsh(big.NewInt(1), 100), 0, new(big.Int).Lsh(big.NewInt(1), 100)}} {
		copyN := new(big.Int).Set(c.n)
		v, unit := splitValuation(c.p, c.n)
		if v != c.v || unit.Cmp(c.unit) != 0 || c.n.Cmp(copyN) != 0 {
			t.Fatal("split valuation")
		}
	}
	// Independent wide-integer oracle for products and inverses at the u64 boundary.
	for _, m := range []uint64{1, 625, 1 << 62, ^uint64(0)} {
		for _, a := range []uint64{0, 3, 1 << 63, ^uint64(0)} {
			mod := new(big.Int).SetUint64(m)
			want := new(big.Int).Mul(new(big.Int).SetUint64(a), new(big.Int).SetUint64(a))
			if mulMod(a, a, m) != want.Mod(want, mod).Uint64() {
				t.Fatal("wide product")
			}
			inverse := new(big.Int).ModInverse(new(big.Int).SetUint64(a), mod)
			got, ok := invMod(a, m)
			if ok != (inverse != nil) || (ok && got != inverse.Uint64()) {
				t.Fatal("wide inverse")
			}
		}
	}
}
