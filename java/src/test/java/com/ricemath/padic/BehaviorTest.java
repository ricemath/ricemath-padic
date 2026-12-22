package com.ricemath.padic;

import java.math.BigInteger;
import java.util.ArrayList;
import java.util.concurrent.Callable;
import java.util.concurrent.CyclicBarrier;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;

/** Exercises constructors, Java bounds, C errors and independent calls on four threads. */
public final class BehaviorTest {
    private BehaviorTest() { }

    private static void require(boolean ok, String message) {
        if (!ok) { throw new AssertionError(message); }
    }

    private static void rejected() {
        try {
            Padic.newValue(5, 0, 5, 4);
            throw new AssertionError("Invalid unit accepted");
        } catch (PadicException error) {
            require(error.kind() == PadicException.Kind.INVALID_INPUT, "Wrong kind");
            require(error.detail().field().equals("unit"), "Wrong field");
            require(!error.detail().reason().isBlank(), "Missing reason");
            require(error.getMessage().contains("INVALID_INPUT")
                && error.getMessage().contains("expectedValue="), "Incomplete error message");
            require(Padic.errorKind(error.detail().code()) == error.kind(), "Category mismatch");
            require(Padic.errorKindName(error.detail().code()).equals("invalid_input"), "Category name");
        }
        try {
            Padic.valuation(5, BigInteger.ZERO);
            throw new AssertionError("Infinite valuation accepted");
        } catch (PadicException error) {
            require(error.kind() == PadicException.Kind.NO_VALUE, "Wrong zero kind");
            require(error.detail().reason().equals("the valuation of 0 is infinite"), "Wrong zero reason");
        }
    }

    /** Runs behavioral checks.
     * @param args unused
     */
    public static void main(String[] args) throws Exception {
        rejected();
        var x = Padic.newValue(5, 0, 1, 4);
        require(x.equals(Padic.fromInteger(5, BigInteger.ONE, 4)), "Constructor");
        require(Padic.zero(5, -3).equals(new Padic.Value(5, 0, -3, 0)), "Zero constructor");
        require(Padic.int128FromI64(Long.MIN_VALUE).signed().equals(BigInteger.valueOf(Long.MIN_VALUE)), "Signed helper");
        require(Padic.int128FromU64(-1).unsigned().equals(BigInteger.ONE.shiftLeft(64).subtract(BigInteger.ONE)), "Unsigned helper");
        require(!Padic.version().isBlank(), "Missing version");
        var min = BigInteger.ONE.shiftLeft(127).negate();
        require(Padic.valuation(2, min) == 127, "Minimum i128");
        for (BigInteger outside : new BigInteger[] {min.subtract(BigInteger.ONE), min.negate()}) {
            try {
                Padic.fromInteger(5, outside, 4);
                throw new AssertionError("Out of range input accepted");
            } catch (IllegalArgumentException expected) {
                require(expected.getMessage().contains("128-bit"), "Range message");
            }
        }
        try {
            Padic.digits(x, -1);
            throw new AssertionError("Negative capacity accepted");
        } catch (IllegalArgumentException expected) {
            require(expected.getMessage().contains("capacity"), "Capacity message");
        }
        try {
            Padic.fromDigits(5, 0, new long[0]);
            throw new AssertionError("Empty digits accepted");
        } catch (PadicException expected) {
            require(expected.detail().field().equals("digits"), "Empty input field");
        }
        try {
            Padic.digits(x, 0);
            throw new AssertionError("Small output accepted");
        } catch (PadicException expected) {
            require(expected.detail().field().equals("out"), "Output capacity field");
        }
        CyclicBarrier barrier = new CyclicBarrier(4);
        try (var pool = Executors.newFixedThreadPool(4)) {
            var jobs = new ArrayList<Callable<Void>>();
            for (int thread = 0; thread < 4; thread++) {
                final int exponent = thread + 1;
                jobs.add(() -> {
                    barrier.await(5, TimeUnit.SECONDS);
                    for (int iteration = 0; iteration < 100; iteration++) {
                        require(Padic.valuation(5, BigInteger.valueOf(5).pow(exponent)) == exponent, "Concurrent valuation");
                        require(Padic.add(x, Padic.neg(x)).unit() == 0, "Concurrent cancellation");
                        rejected();
                    }
                    return null;
                });
            }
            for (var result : pool.invokeAll(jobs, 15, TimeUnit.SECONDS)) { result.get(); }
        }
        System.out.println("Java errors, bounds, constructors and 4-thread calls: PASS");
    }
}
