package com.ricemath.padic.kotlin

import com.ricemath.padic.PadicException
import java.math.BigInteger
import com.ricemath.padic.Padic as JavaPadic

/** A p-adic number `p^val * unit + O(p^(val + prec))`; fields `p`, `unit`, `val` and `prec`. */
typealias Value = JavaPadic.Value

/** A 128-bit integer as two 64-bit halves `lo` and `hi`. */
typealias Int128 = JavaPadic.Int128

/** An exact fraction with fields `numerator` and `denominator`. */
typealias Rational = JavaPadic.Rational

/** A vertex of a Newton polygon with fields `degree` and `valuation`. */
typealias Vertex = JavaPadic.Vertex

/** A root valuation with fields `numerator`, `denominator` and `multiplicity`. */
typealias RootValuation = JavaPadic.RootValuation

/** The exception of a failed call; `kind` and `detail` tell the reason. */
typealias PadicError = PadicException

/**
 * Kotlin calls for the p-adic library. Each function calls the Java package and does no
 * calculation. Each default argument is a choice for common use. A failed call throws
 * [PadicError].
 */
object Padic {
    /** Add two p-adic numbers. */
    @JvmStatic
    fun add(a: Value, b: Value): Value = JavaPadic.add(a, b)

    /** Subtract `b` from `a`. */
    @JvmStatic
    fun sub(a: Value, b: Value): Value = JavaPadic.sub(a, b)

    /** Multiply two p-adic numbers. */
    @JvmStatic
    fun mul(a: Value, b: Value): Value = JavaPadic.mul(a, b)

    /** Divide `a` by `b`. */
    @JvmStatic
    fun div(a: Value, b: Value): Value = JavaPadic.div(a, b)

    /** Negate a p-adic number. */
    @JvmStatic
    fun neg(x: Value): Value = JavaPadic.neg(x)

    /** Give the inverse of a unit. */
    @JvmStatic
    fun inverse(x: Value): Value = JavaPadic.inverse(x)

    /** Give the p-adic logarithm. */
    @JvmStatic
    fun log(x: Value): Value = JavaPadic.log(x)

    /** Give the p-adic exponential. */
    @JvmStatic
    fun exp(x: Value): Value = JavaPadic.exp(x)

    /** Give the Morita gamma function. */
    @JvmStatic
    fun moritaGamma(x: Value): Value = JavaPadic.moritaGamma(x)

    /** Give a square root. */
    @JvmStatic
    fun sqrt(x: Value): Value = JavaPadic.sqrt(x)

    /** Raise `x` to the integer power `e`. */
    @JvmStatic
    fun pow(x: Value, e: Long): Value = JavaPadic.pow(x, e)

    /** Tell if `x` is a square. */
    @JvmStatic
    fun isSquare(x: Value): Boolean = JavaPadic.isSquare(x)

    /** Give the Teichmueller representative of `a`. */
    @JvmStatic
    fun teichmuller(p: Long, a: Long, prec: Int = 20): Value = JavaPadic.teichmuller(p, a, prec)

    /** Make a p-adic number from a whole number. */
    @JvmStatic
    fun fromInteger(p: Long, n: BigInteger, prec: Int = 20): Value = JavaPadic.fromInteger(p, n, prec)

    /** Make a p-adic number from a fraction. */
    @JvmStatic
    fun fromRational(p: Long, num: BigInteger, den: BigInteger = BigInteger.ONE, prec: Int = 20): Value = JavaPadic.fromRational(p, num, den, prec)

    /** Make a zero with an absolute precision. */
    @JvmStatic
    fun zero(p: Long, absolutePrecision: Int): Value = JavaPadic.zero(p, absolutePrecision)

    /** Count the factors `p` of a whole number. */
    @JvmStatic
    fun valuation(p: Long, n: BigInteger): Int = JavaPadic.valuation(p, n)

    /** Count the factors `p` of a fraction. */
    @JvmStatic
    fun rationalValuation(p: Long, num: BigInteger, den: BigInteger): Int = JavaPadic.rationalValuation(p, num, den)

    /** Count the factors `p` of `n!`. */
    @JvmStatic
    fun factorialValuation(p: Long, n: Long): Long = JavaPadic.factorialValuation(p, n)

    /** Count the factors `p` of `n` choose `k`. */
    @JvmStatic
    fun binomialValuation(p: Long, n: Long, k: Long): Long = JavaPadic.binomialValuation(p, n, k)

    /** Give the p-adic absolute value as a fraction. */
    @JvmStatic
    fun padicAbs(p: Long, num: BigInteger, den: BigInteger): Rational = JavaPadic.padicAbs(p, num, den)

    /** Give the base-p digits of `x`. */
    @JvmStatic
    fun digits(x: Value, capacity: Int = 62): LongArray = JavaPadic.digits(x, capacity)

    /** Make a p-adic number from base-p digits. */
    @JvmStatic
    fun fromDigits(p: Long, startValuation: Int, digits: LongArray): Value = JavaPadic.fromDigits(p, startValuation, digits)

    /** Give a fraction that agrees with `x`. */
    @JvmStatic
    fun toRational(x: Value): Rational = JavaPadic.toRational(x)

    /** Give the roots of a polynomial modulo `p`. */
    @JvmStatic
    fun rootsModP(p: Long, coeffs: LongArray, capacity: Int = coeffs.size): LongArray = JavaPadic.rootsModP(p, coeffs, capacity)

    /** Lift a simple root modulo `p`. */
    @JvmStatic
    fun henselLift(p: Long, coeffs: LongArray, a0: Long, prec: Int = 20): Value = JavaPadic.henselLift(p, coeffs, a0, prec)

    /** Give the simple roots of a polynomial. */
    @JvmStatic
    fun simpleRoots(p: Long, coeffs: LongArray, prec: Int = 20, capacity: Int = coeffs.size): Array<Value> = JavaPadic.simpleRoots(p, coeffs, prec, capacity)

    /** Give the Mahler coefficients of a list of values. */
    @JvmStatic
    fun mahlerCoefficients(values: Array<Value>, capacity: Int = values.size): Array<Value> = JavaPadic.mahlerCoefficients(values, capacity)

    /** Give the values of a Mahler series. */
    @JvmStatic
    fun mahlerValues(values: Array<Value>, capacity: Int = values.size): Array<Value> = JavaPadic.mahlerValues(values, capacity)

    /** Lift a root with a known valuation of the derivative. */
    @JvmStatic
    fun henselLiftGeneral(p: Long, coeffs: LongArray, a0: Long, k: Int, prec: Int = 20): Value = JavaPadic.henselLiftGeneral(p, coeffs, a0, k, prec)

    /** Give the vertices of the Newton polygon. */
    @JvmStatic
    fun newtonPolygon(p: Long, coeffs: LongArray, capacity: Int = coeffs.size): Array<Vertex> = JavaPadic.newtonPolygon(p, coeffs, capacity)

    /** Give the valuations of the roots with multiplicity. */
    @JvmStatic
    fun rootValuations(p: Long, coeffs: LongArray, capacity: Int = coeffs.size): Array<RootValuation> = JavaPadic.rootValuations(p, coeffs, capacity)

    /** Give all roots in the p-adic integers. */
    @JvmStatic
    fun rootsInZp(p: Long, coeffs: LongArray, prec: Int = 20, capacity: Int = coeffs.size): Array<Value> = JavaPadic.rootsInZp(p, coeffs, prec, capacity)

    /** Give the unit part of `n!`. */
    @JvmStatic
    fun factorialUnit(p: Long, n: Long, prec: Int = 20): Value = JavaPadic.factorialUnit(p, n, prec)

    /** Give `n!` as a p-adic number. */
    @JvmStatic
    fun factorialPadic(p: Long, n: Long, prec: Int = 20): Value = JavaPadic.factorialPadic(p, n, prec)

    /** Give `n` choose `k` as a p-adic number. */
    @JvmStatic
    fun binomialPadic(p: Long, n: Long, k: Long, prec: Int = 20): Value = JavaPadic.binomialPadic(p, n, k, prec)

    /** Give the principal unit part of `x`. */
    @JvmStatic
    fun principalUnit(x: Value): Value = JavaPadic.principalUnit(x)

    /** Raise a unit `x` to a p-adic power `a`. */
    @JvmStatic
    fun unitPower(x: Value, a: Value): Value = JavaPadic.unitPower(x, a)

    /** Give the principal `n`-th root. */
    @JvmStatic
    fun principalRoot(x: Value, n: Long): Value = JavaPadic.principalRoot(x, n)

    /** Count the `n`-th roots of unity. */
    @JvmStatic
    fun nthRootCount(p: Long, n: Long): Long = JavaPadic.nthRootCount(p, n)

    /** Tell if `x` is an `n`-th power. */
    @JvmStatic
    fun isNthPower(x: Value, n: Long): Boolean = JavaPadic.isNthPower(x, n)

    /** Give an `n`-th root. */
    @JvmStatic
    fun nthRoot(x: Value, n: Long): Value = JavaPadic.nthRoot(x, n)

    /** Give the Hilbert symbol. */
    @JvmStatic
    fun hilbertSymbol(a: Value, b: Value): Int = JavaPadic.hilbertSymbol(a, b)

    /** Give the square class of `x`. */
    @JvmStatic
    fun squareClass(x: Value): Int128 = JavaPadic.squareClass(x)

    /** Give the discriminant of a diagonal form. */
    @JvmStatic
    fun formDiscriminant(diag: Array<Value>): Int128 = JavaPadic.formDiscriminant(diag)

    /** Give the Hasse invariant of a diagonal form. */
    @JvmStatic
    fun hasseInvariant(diag: Array<Value>): Int = JavaPadic.hasseInvariant(diag)

    /** Tell if a diagonal form is isotropic. */
    @JvmStatic
    fun isIsotropic(diag: Array<Value>): Boolean = JavaPadic.isIsotropic(diag)

    /** Make an `Int128` from a signed 64-bit number. */
    @JvmStatic
    fun int128FromI64(v: Long): Int128 = JavaPadic.int128FromI64(v)

    /** Make an `Int128` from an unsigned 64-bit number. */
    @JvmStatic
    fun int128FromU64(v: Long): Int128 = JavaPadic.int128FromU64(v)

    /** Check and make a `Value`. */
    @JvmStatic
    fun newValue(p: Long, startValuation: Int, unit: Long, prec: Int): Value = JavaPadic.newValue(p, startValuation, unit, prec)

    /** Give the error kind of a status code. */
    @JvmStatic
    fun errorKind(code: Int): PadicException.Kind = JavaPadic.errorKind(code)

    /** Give the name of the error kind of a status code. */
    @JvmStatic
    fun errorKindName(code: Int): String = JavaPadic.errorKindName(code)

    /** Give the version of the C library. */
    @JvmStatic
    fun version(): String = JavaPadic.version()
}
