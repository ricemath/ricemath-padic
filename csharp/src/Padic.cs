// Public entry points of the RiceMath.Padic assembly.
using System;

namespace RiceMath.Padic;

/// <summary>The p-adic functions of the native library. Every failed call throws <see cref="PadicException"/>.</summary>
public static unsafe class Padic
{
    static Padic() => Loader.Install();

    /// <summary>Returns the version text of the native library.</summary>
    /// <returns>The version.</returns>
    public static string Version()
    {
        return System.Runtime.InteropServices.Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;
    }

    /// <summary>Adds two p-adic numbers. The answer is only as exact as the less exact input.</summary>
    /// <param name="a">Input of the call.</param>
    /// <param name="b">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue Add(PadicValue a, PadicValue b)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.Add(&a, &b, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Subtracts one p-adic number from another. A zero answer means only that the two agree to their precision.</summary>
    /// <param name="a">Input of the call.</param>
    /// <param name="b">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue Sub(PadicValue a, PadicValue b)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.Sub(&a, &b, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Multiplies two p-adic numbers.</summary>
    /// <param name="a">Input of the call.</param>
    /// <param name="b">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue Mul(PadicValue a, PadicValue b)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.Mul(&a, &b, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Divides one p-adic number by another.</summary>
    /// <param name="a">Input of the call.</param>
    /// <param name="b">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue Div(PadicValue a, PadicValue b)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.Div(&a, &b, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Flips the sign of a p-adic number.</summary>
    /// <param name="x">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue Neg(PadicValue x)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.Neg(&x, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Gives `1 / x`. Use it when you need to divide by `x` later.</summary>
    /// <param name="x">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue Inverse(PadicValue x)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.Inverse(&x, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Gives the p-adic logarithm of a number. Use it to turn products into sums.</summary>
    /// <param name="x">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue Log(PadicValue x)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.Log(&x, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Gives the p-adic exponential of a number that is small enough to converge.</summary>
    /// <param name="x">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue Exp(PadicValue x)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.Exp(&x, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Gives Morita's p-adic gamma function, a smooth stand-in for the factorial on p-adic numbers. It is not the usual gamma function.</summary>
    /// <param name="x">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue MoritaGamma(PadicValue x)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.MoritaGamma(&x, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Finds a square root of a p-adic number, if one exists.</summary>
    /// <param name="x">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue Sqrt(PadicValue x)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.Sqrt(&x, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Raises a p-adic number to a whole power. A negative power divides.</summary>
    /// <param name="x">Input of the call.</param>
    /// <param name="e">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue Pow(PadicValue x, long e)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.Pow(&x, e, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Tells you whether a p-adic number has a square root. Use it when you do not need the root itself.</summary>
    /// <param name="x">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static bool IsSquare(PadicValue x)
    {
        int result = 0;
        NativeDetail detail = default;
        int code = Native.IsSquare(&x, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result != 0;
    }

    /// <summary>Gives the "cleanest" p-adic number that has the same last digit as `a`. Use it when you need a root of 1 that matches a residue.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="a">Input of the call.</param>
    /// <param name="prec">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue Teichmuller(ulong p, ulong a, uint prec)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.Teichmuller(p, a, prec, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Turns a whole number into a p-adic number. Use it to enter your data.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="n">Input of the call.</param>
    /// <param name="prec">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue FromInteger(ulong p, Int128 n, uint prec)
    {
        NativeInt128 nN = NativeInt128.From(n);
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.FromInteger(p, &nN, prec, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Turns a fraction into a p-adic number. Use it when your data is a fraction such as 3/7.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="num">Input of the call.</param>
    /// <param name="den">Input of the call.</param>
    /// <param name="prec">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue FromRational(ulong p, Int128 num, Int128 den, uint prec)
    {
        NativeInt128 numN = NativeInt128.From(num);
        NativeInt128 denN = NativeInt128.From(den);
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.FromRational(p, &numN, &denN, prec, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Calls the native function.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="val">Input of the call.</param>
    /// <param name="unit">Input of the call.</param>
    /// <param name="prec">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue New(ulong p, int val, ulong unit, uint prec)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.New(p, val, unit, prec, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Builds a zero that is known only up to a power of `p`, written `O(p^a)`.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="absolutePrecision">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue Zero(ulong p, int absolutePrecision)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.Zero(p, absolutePrecision, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Reads the power of `p` that stands in front of the digits. For a zero it gives the power of the error term.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="n">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static uint Valuation(ulong p, Int128 n)
    {
        NativeInt128 nN = NativeInt128.From(n);
        uint result = 0;
        NativeDetail detail = default;
        int code = Native.Valuation(p, &nN, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Tells you how many times your prime divides a fraction. A negative answer means the prime divides the bottom part more often.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="num">Input of the call.</param>
    /// <param name="den">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static int RationalValuation(ulong p, Int128 num, Int128 den)
    {
        NativeInt128 numN = NativeInt128.From(num);
        NativeInt128 denN = NativeInt128.From(den);
        int result = 0;
        NativeDetail detail = default;
        int code = Native.RationalValuation(p, &numN, &denN, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Tells you how many times your prime divides `n!` (1 x 2 x ... x n). You get the answer without building the huge product.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="n">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static ulong FactorialValuation(ulong p, ulong n)
    {
        ulong result = 0;
        NativeDetail detail = default;
        int code = Native.FactorialValuation(p, n, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Tells you how many times your prime divides "n choose k", the number of ways to pick `k` items from `n`.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="n">Input of the call.</param>
    /// <param name="k">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static ulong BinomialValuation(ulong p, ulong n, ulong k)
    {
        ulong result = 0;
        NativeDetail detail = default;
        int code = Native.BinomialValuation(p, n, k, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Tells you how "big" a fraction is when you look at it through your prime. A number with many factors of `p` counts as small.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="num">Input of the call.</param>
    /// <param name="den">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static UnsignedRational PadicAbs(ulong p, Int128 num, Int128 den)
    {
        NativeInt128 numN = NativeInt128.From(num);
        NativeInt128 denN = NativeInt128.From(den);
        NativeInt128 resultNum = default;
        NativeInt128 resultDen = default;
        NativeDetail detail = default;
        int code = Native.PadicAbs(p, &numN, &denN, &resultNum, &resultDen, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return new UnsignedRational(resultNum.ToUInt128(), resultDen.ToUInt128());
    }

    /// <summary>Writes the digits of a p-adic number into your list, lowest digit first.</summary>
    /// <param name="x">Input of the call.</param>
    /// <param name="capacity">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static ulong[] Digits(PadicValue x, int capacity)
    {
        if (capacity < 0) { throw new ArgumentOutOfRangeException(nameof(capacity)); }
        var buffer = new ulong[capacity];
        ulong bufferD = default;
        nuint count = 0;
        NativeDetail detail = default;
        fixed (ulong* bufferQP = buffer)
        {
            ulong* bufferQ = bufferQP == null ? &bufferD : bufferQP;
            int code = Native.Digits(&x, bufferQ, (nuint)capacity, &count, &detail);
            if (code != 0) { throw PadicException.From(code, &detail); }
            return buffer[..(int)count];
        }
    }

    /// <summary>Builds a p-adic number from its digits, lowest digit first.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="val">Input of the call.</param>
    /// <param name="digits">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue FromDigits(ulong p, int val, ReadOnlySpan<ulong> digits)
    {
        ulong digitsD = default;
        PadicValue result = default;
        NativeDetail detail = default;
        fixed (ulong* digitsQP = digits)
        {
            ulong* digitsQ = digitsQP == null ? &digitsD : digitsQP;
            int code = Native.FromDigits(p, val, digitsQ, (nuint)digits.Length, &result, &detail);
            if (code != 0) { throw PadicException.From(code, &detail); }
            return result;
        }
    }

    /// <summary>Builds a p-adic number from its digits, lowest digit first. This form takes an array.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="val">Input of the call.</param>
    /// <param name="digits">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue FromDigits(ulong p, int val, ulong[] digits) => FromDigits(p, val, new ReadOnlySpan<ulong>(digits));

    /// <summary>Finds the small fraction that a p-adic number stands for. Use it to get a readable answer back.</summary>
    /// <param name="x">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static Rational ToRational(PadicValue x)
    {
        NativeInt128 resultNum = default;
        NativeInt128 resultDen = default;
        NativeDetail detail = default;
        int code = Native.ToRational(&x, &resultNum, &resultDen, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return new Rational(resultNum.ToInt128(), resultDen.ToInt128());
    }

    /// <summary>Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="coeffs">Input of the call.</param>
    /// <param name="capacity">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static ulong[] RootsModP(ulong p, ReadOnlySpan<long> coeffs, int capacity)
    {
        long coeffsD = default;
        if (capacity < 0) { throw new ArgumentOutOfRangeException(nameof(capacity)); }
        var buffer = new ulong[capacity];
        ulong bufferD = default;
        nuint count = 0;
        NativeDetail detail = default;
        fixed (long* coeffsQP = coeffs)
        {
            long* coeffsQ = coeffsQP == null ? &coeffsD : coeffsQP;
            fixed (ulong* bufferQP = buffer)
            {
                ulong* bufferQ = bufferQP == null ? &bufferD : bufferQP;
                int code = Native.RootsModP(p, coeffsQ, (nuint)coeffs.Length, bufferQ, (nuint)capacity, &count, &detail);
                if (code != 0) { throw PadicException.From(code, &detail); }
                return buffer[..(int)count];
            }
        }
    }

    /// <summary>Finds every whole number from 0 to `p - 1` that makes the polynomial divisible by `p`. These are the starting points for exact roots. This form takes an array.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="coeffs">Input of the call.</param>
    /// <param name="capacity">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static ulong[] RootsModP(ulong p, long[] coeffs, int capacity) => RootsModP(p, new ReadOnlySpan<long>(coeffs), capacity);

    /// <summary>Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there).</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="coeffs">Input of the call.</param>
    /// <param name="a0">Input of the call.</param>
    /// <param name="prec">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue HenselLift(ulong p, ReadOnlySpan<long> coeffs, ulong a0, uint prec)
    {
        long coeffsD = default;
        PadicValue result = default;
        NativeDetail detail = default;
        fixed (long* coeffsQP = coeffs)
        {
            long* coeffsQ = coeffsQP == null ? &coeffsD : coeffsQP;
            int code = Native.HenselLift(p, coeffsQ, (nuint)coeffs.Length, a0, prec, &result, &detail);
            if (code != 0) { throw PadicException.From(code, &detail); }
            return result;
        }
    }

    /// <summary>Improves one known root modulo `p` to many digits. Use it when the root is simple (the polynomial is not flat there). This form takes an array.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="coeffs">Input of the call.</param>
    /// <param name="a0">Input of the call.</param>
    /// <param name="prec">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue HenselLift(ulong p, long[] coeffs, ulong a0, uint prec) => HenselLift(p, new ReadOnlySpan<long>(coeffs), a0, prec);

    /// <summary>Finds every simple root in the p-adic whole numbers, with many digits.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="coeffs">Input of the call.</param>
    /// <param name="prec">Input of the call.</param>
    /// <param name="capacity">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue[] SimpleRoots(ulong p, ReadOnlySpan<long> coeffs, uint prec, int capacity)
    {
        long coeffsD = default;
        if (capacity < 0) { throw new ArgumentOutOfRangeException(nameof(capacity)); }
        var buffer = new PadicValue[capacity];
        PadicValue bufferD = default;
        nuint count = 0;
        NativeDetail detail = default;
        fixed (long* coeffsQP = coeffs)
        {
            long* coeffsQ = coeffsQP == null ? &coeffsD : coeffsQP;
            fixed (PadicValue* bufferQP = buffer)
            {
                PadicValue* bufferQ = bufferQP == null ? &bufferD : bufferQP;
                int code = Native.SimpleRoots(p, coeffsQ, (nuint)coeffs.Length, prec, bufferQ, (nuint)capacity, &count, &detail);
                if (code != 0) { throw PadicException.From(code, &detail); }
                return buffer[..(int)count];
            }
        }
    }

    /// <summary>Finds every simple root in the p-adic whole numbers, with many digits. This form takes an array.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="coeffs">Input of the call.</param>
    /// <param name="prec">Input of the call.</param>
    /// <param name="capacity">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue[] SimpleRoots(ulong p, long[] coeffs, uint prec, int capacity) => SimpleRoots(p, new ReadOnlySpan<long>(coeffs), prec, capacity);

    /// <summary>Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers.</summary>
    /// <param name="values">Input of the call.</param>
    /// <param name="capacity">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue[] MahlerCoefficients(ReadOnlySpan<PadicValue> values, int capacity)
    {
        PadicValue valuesD = default;
        if (capacity < 0) { throw new ArgumentOutOfRangeException(nameof(capacity)); }
        var buffer = new PadicValue[capacity];
        PadicValue bufferD = default;
        nuint count = 0;
        NativeDetail detail = default;
        fixed (PadicValue* valuesQP = values)
        {
            PadicValue* valuesQ = valuesQP == null ? &valuesD : valuesQP;
            fixed (PadicValue* bufferQP = buffer)
            {
                PadicValue* bufferQ = bufferQP == null ? &bufferD : bufferQP;
                int code = Native.MahlerCoefficients(valuesQ, (nuint)values.Length, bufferQ, (nuint)capacity, &count, &detail);
                if (code != 0) { throw PadicException.From(code, &detail); }
                return buffer[..(int)count];
            }
        }
    }

    /// <summary>Turns a list of sample values `f(0), f(1), ...` into the Mahler coefficients, which describe a function on whole numbers. This form takes an array.</summary>
    /// <param name="values">Input of the call.</param>
    /// <param name="capacity">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue[] MahlerCoefficients(PadicValue[] values, int capacity) => MahlerCoefficients(new ReadOnlySpan<PadicValue>(values), capacity);

    /// <summary>Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values.</summary>
    /// <param name="values">Input of the call.</param>
    /// <param name="capacity">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue[] MahlerValues(ReadOnlySpan<PadicValue> values, int capacity)
    {
        PadicValue valuesD = default;
        if (capacity < 0) { throw new ArgumentOutOfRangeException(nameof(capacity)); }
        var buffer = new PadicValue[capacity];
        PadicValue bufferD = default;
        nuint count = 0;
        NativeDetail detail = default;
        fixed (PadicValue* valuesQP = values)
        {
            PadicValue* valuesQ = valuesQP == null ? &valuesD : valuesQP;
            fixed (PadicValue* bufferQP = buffer)
            {
                PadicValue* bufferQ = bufferQP == null ? &bufferD : bufferQP;
                int code = Native.MahlerValues(valuesQ, (nuint)values.Length, bufferQ, (nuint)capacity, &count, &detail);
                if (code != 0) { throw PadicException.From(code, &detail); }
                return buffer[..(int)count];
            }
        }
    }

    /// <summary>Does the reverse of `mahler_coefficients`: it turns the coefficients back into the sample values. This form takes an array.</summary>
    /// <param name="values">Input of the call.</param>
    /// <param name="capacity">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue[] MahlerValues(PadicValue[] values, int capacity) => MahlerValues(new ReadOnlySpan<PadicValue>(values), capacity);

    /// <summary>Improves a root even when the polynomial is flat at the starting point, if the start is close enough.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="coeffs">Input of the call.</param>
    /// <param name="a0">Input of the call.</param>
    /// <param name="k">Input of the call.</param>
    /// <param name="prec">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue HenselLiftGeneral(ulong p, ReadOnlySpan<long> coeffs, ulong a0, uint k, uint prec)
    {
        long coeffsD = default;
        PadicValue result = default;
        NativeDetail detail = default;
        fixed (long* coeffsQP = coeffs)
        {
            long* coeffsQ = coeffsQP == null ? &coeffsD : coeffsQP;
            int code = Native.HenselLiftGeneral(p, coeffsQ, (nuint)coeffs.Length, a0, k, prec, &result, &detail);
            if (code != 0) { throw PadicException.From(code, &detail); }
            return result;
        }
    }

    /// <summary>Improves a root even when the polynomial is flat at the starting point, if the start is close enough. This form takes an array.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="coeffs">Input of the call.</param>
    /// <param name="a0">Input of the call.</param>
    /// <param name="k">Input of the call.</param>
    /// <param name="prec">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue HenselLiftGeneral(ulong p, long[] coeffs, ulong a0, uint k, uint prec) => HenselLiftGeneral(p, new ReadOnlySpan<long>(coeffs), a0, k, prec);

    /// <summary>Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="coeffs">Input of the call.</param>
    /// <param name="capacity">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static Vertex[] NewtonPolygon(ulong p, ReadOnlySpan<long> coeffs, int capacity)
    {
        long coeffsD = default;
        if (capacity < 0) { throw new ArgumentOutOfRangeException(nameof(capacity)); }
        var buffer = new Vertex[capacity];
        Vertex bufferD = default;
        nuint count = 0;
        NativeDetail detail = default;
        fixed (long* coeffsQP = coeffs)
        {
            long* coeffsQ = coeffsQP == null ? &coeffsD : coeffsQP;
            fixed (Vertex* bufferQP = buffer)
            {
                Vertex* bufferQ = bufferQP == null ? &bufferD : bufferQP;
                int code = Native.NewtonPolygon(p, coeffsQ, (nuint)coeffs.Length, bufferQ, (nuint)capacity, &count, &detail);
                if (code != 0) { throw PadicException.From(code, &detail); }
                return buffer[..(int)count];
            }
        }
    }

    /// <summary>Draws the "Newton polygon" of a polynomial: a lower outline that shows how big the roots are. This form takes an array.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="coeffs">Input of the call.</param>
    /// <param name="capacity">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static Vertex[] NewtonPolygon(ulong p, long[] coeffs, int capacity) => NewtonPolygon(p, new ReadOnlySpan<long>(coeffs), capacity);

    /// <summary>Tells you the sizes of the roots of a polynomial without finding them.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="coeffs">Input of the call.</param>
    /// <param name="capacity">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static RootValuation[] RootValuations(ulong p, ReadOnlySpan<long> coeffs, int capacity)
    {
        long coeffsD = default;
        if (capacity < 0) { throw new ArgumentOutOfRangeException(nameof(capacity)); }
        var buffer = new RootValuation[capacity];
        RootValuation bufferD = default;
        nuint count = 0;
        NativeDetail detail = default;
        fixed (long* coeffsQP = coeffs)
        {
            long* coeffsQ = coeffsQP == null ? &coeffsD : coeffsQP;
            fixed (RootValuation* bufferQP = buffer)
            {
                RootValuation* bufferQ = bufferQP == null ? &bufferD : bufferQP;
                int code = Native.RootValuations(p, coeffsQ, (nuint)coeffs.Length, bufferQ, (nuint)capacity, &count, &detail);
                if (code != 0) { throw PadicException.From(code, &detail); }
                return buffer[..(int)count];
            }
        }
    }

    /// <summary>Tells you the sizes of the roots of a polynomial without finding them. This form takes an array.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="coeffs">Input of the call.</param>
    /// <param name="capacity">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static RootValuation[] RootValuations(ulong p, long[] coeffs, int capacity) => RootValuations(p, new ReadOnlySpan<long>(coeffs), capacity);

    /// <summary>Finds every root in the p-adic whole numbers, even double roots.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="coeffs">Input of the call.</param>
    /// <param name="prec">Input of the call.</param>
    /// <param name="capacity">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue[] RootsInZp(ulong p, ReadOnlySpan<long> coeffs, uint prec, int capacity)
    {
        long coeffsD = default;
        if (capacity < 0) { throw new ArgumentOutOfRangeException(nameof(capacity)); }
        var buffer = new PadicValue[capacity];
        PadicValue bufferD = default;
        nuint count = 0;
        NativeDetail detail = default;
        fixed (long* coeffsQP = coeffs)
        {
            long* coeffsQ = coeffsQP == null ? &coeffsD : coeffsQP;
            fixed (PadicValue* bufferQP = buffer)
            {
                PadicValue* bufferQ = bufferQP == null ? &bufferD : bufferQP;
                int code = Native.RootsInZp(p, coeffsQ, (nuint)coeffs.Length, prec, bufferQ, (nuint)capacity, &count, &detail);
                if (code != 0) { throw PadicException.From(code, &detail); }
                return buffer[..(int)count];
            }
        }
    }

    /// <summary>Finds every root in the p-adic whole numbers, even double roots. This form takes an array.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="coeffs">Input of the call.</param>
    /// <param name="prec">Input of the call.</param>
    /// <param name="capacity">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue[] RootsInZp(ulong p, long[] coeffs, uint prec, int capacity) => RootsInZp(p, new ReadOnlySpan<long>(coeffs), prec, capacity);

    /// <summary>Gives `n!` with all factors of `p` removed. Use it when only the part that `p` does not divide matters.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="n">Input of the call.</param>
    /// <param name="prec">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue FactorialUnit(ulong p, ulong n, uint prec)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.FactorialUnit(p, n, prec, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Gives `n!` as a p-adic number, with both the power of `p` and the digits.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="n">Input of the call.</param>
    /// <param name="prec">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue FactorialPadic(ulong p, ulong n, uint prec)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.FactorialPadic(p, n, prec, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Gives "n choose k" as a p-adic number.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="n">Input of the call.</param>
    /// <param name="k">Input of the call.</param>
    /// <param name="prec">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue BinomialPadic(ulong p, ulong n, ulong k, uint prec)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.BinomialPadic(p, n, k, prec, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Strips the power of `p` and the root-of-1 factor from a number, and leaves the part that is close to 1.</summary>
    /// <param name="x">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue PrincipalUnit(PadicValue x)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.PrincipalUnit(&x, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Raises a number that is close to 1 to a p-adic power, not just a whole power.</summary>
    /// <param name="x">Input of the call.</param>
    /// <param name="a">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue UnitPower(PadicValue x, PadicValue a)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.UnitPower(&x, &a, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Finds the n-th root of a number that is close to 1.</summary>
    /// <param name="x">Input of the call.</param>
    /// <param name="n">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue PrincipalRoot(PadicValue x, ulong n)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.PrincipalRoot(&x, n, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Counts how many n-th roots of 1 exist in the p-adic numbers.</summary>
    /// <param name="p">Input of the call.</param>
    /// <param name="n">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static ulong NthRootCount(ulong p, ulong n)
    {
        ulong result = 0;
        NativeDetail detail = default;
        int code = Native.NthRootCount(p, n, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Tells you whether a number is an n-th power.</summary>
    /// <param name="x">Input of the call.</param>
    /// <param name="n">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static bool IsNthPower(PadicValue x, ulong n)
    {
        int result = 0;
        NativeDetail detail = default;
        int code = Native.IsNthPower(&x, n, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result != 0;
    }

    /// <summary>Finds an n-th root of a number, when one exists.</summary>
    /// <param name="x">Input of the call.</param>
    /// <param name="n">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static PadicValue NthRoot(PadicValue x, ulong n)
    {
        PadicValue result = default;
        NativeDetail detail = default;
        int code = Native.NthRoot(&x, n, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Gives the Hilbert symbol of two numbers: `1` if `a x^2 + b y^2 = 1` can be solved, `-1` if not.</summary>
    /// <param name="a">Input of the call.</param>
    /// <param name="b">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static int HilbertSymbol(PadicValue a, PadicValue b)
    {
        int result = 0;
        NativeDetail detail = default;
        int code = Native.HilbertSymbol(&a, &b, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result;
    }

    /// <summary>Sorts a number into its "square class": two numbers share a class when one is the other times a square.</summary>
    /// <param name="x">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static Int128 SquareClass(PadicValue x)
    {
        NativeInt128 result = default;
        NativeDetail detail = default;
        int code = Native.SquareClass(&x, &result, &detail);
        if (code != 0) { throw PadicException.From(code, &detail); }
        return result.ToInt128();
    }

    /// <summary>Gives the square class of the product of the numbers on the diagonal of a quadratic form.</summary>
    /// <param name="diag">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static Int128 FormDiscriminant(ReadOnlySpan<PadicValue> diag)
    {
        PadicValue diagD = default;
        NativeInt128 result = default;
        NativeDetail detail = default;
        fixed (PadicValue* diagQP = diag)
        {
            PadicValue* diagQ = diagQP == null ? &diagD : diagQP;
            int code = Native.FormDiscriminant(diagQ, (nuint)diag.Length, &result, &detail);
            if (code != 0) { throw PadicException.From(code, &detail); }
            return result.ToInt128();
        }
    }

    /// <summary>Gives the square class of the product of the numbers on the diagonal of a quadratic form. This form takes an array.</summary>
    /// <param name="diag">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static Int128 FormDiscriminant(PadicValue[] diag) => FormDiscriminant(new ReadOnlySpan<PadicValue>(diag));

    /// <summary>Gives a sign that, with the discriminant, tells quadratic forms apart.</summary>
    /// <param name="diag">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static int HasseInvariant(ReadOnlySpan<PadicValue> diag)
    {
        PadicValue diagD = default;
        int result = 0;
        NativeDetail detail = default;
        fixed (PadicValue* diagQP = diag)
        {
            PadicValue* diagQ = diagQP == null ? &diagD : diagQP;
            int code = Native.HasseInvariant(diagQ, (nuint)diag.Length, &result, &detail);
            if (code != 0) { throw PadicException.From(code, &detail); }
            return result;
        }
    }

    /// <summary>Gives a sign that, with the discriminant, tells quadratic forms apart. This form takes an array.</summary>
    /// <param name="diag">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static int HasseInvariant(PadicValue[] diag) => HasseInvariant(new ReadOnlySpan<PadicValue>(diag));

    /// <summary>Tells you whether a quadratic form can be zero for some input that is not all zeros.</summary>
    /// <param name="diag">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static bool IsIsotropic(ReadOnlySpan<PadicValue> diag)
    {
        PadicValue diagD = default;
        int result = 0;
        NativeDetail detail = default;
        fixed (PadicValue* diagQP = diag)
        {
            PadicValue* diagQ = diagQP == null ? &diagD : diagQP;
            int code = Native.IsIsotropic(diagQ, (nuint)diag.Length, &result, &detail);
            if (code != 0) { throw PadicException.From(code, &detail); }
            return result != 0;
        }
    }

    /// <summary>Tells you whether a quadratic form can be zero for some input that is not all zeros. This form takes an array.</summary>
    /// <param name="diag">Input of the call.</param>
    /// <returns>The result of the call.</returns>
    public static bool IsIsotropic(PadicValue[] diag) => IsIsotropic(new ReadOnlySpan<PadicValue>(diag));

}
