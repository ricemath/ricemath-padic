// Value types of the RiceMath.Padic assembly.
using System;
using System.Runtime.InteropServices;

namespace RiceMath.Padic;

/// <summary>The p-adic number p^Val * Unit + O(p^(Val + Prec)). A zero has Unit = Prec = 0 and Val as its absolute precision.</summary>
/// <param name="P">The prime.</param>
/// <param name="Unit">The unit part.</param>
/// <param name="Val">The valuation.</param>
/// <param name="Prec">The number of good base-p digits.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct PadicValue(ulong P, ulong Unit, int Val, uint Prec);

/// <summary>An exact signed fraction.</summary>
/// <param name="Numerator">The top.</param>
/// <param name="Denominator">The bottom.</param>
public readonly record struct Rational(Int128 Numerator, Int128 Denominator);

/// <summary>An exact unsigned fraction.</summary>
/// <param name="Numerator">The top.</param>
/// <param name="Denominator">The bottom.</param>
public readonly record struct UnsignedRational(UInt128 Numerator, UInt128 Denominator);

/// <summary>A vertex of a Newton polygon.</summary>
/// <param name="Degree">The degree.</param>
/// <param name="Valuation">The valuation.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Vertex(uint Degree, uint Valuation);

/// <summary>The valuation of a group of roots, as a fraction, with the number of roots.</summary>
/// <param name="Numerator">The top.</param>
/// <param name="Denominator">The bottom.</param>
/// <param name="Multiplicity">The number of roots.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct RootValuation(long Numerator, ulong Denominator, uint Multiplicity);

[StructLayout(LayoutKind.Sequential)]
internal struct NativeInt128
{
    public ulong Lo;
    public ulong Hi;

    public static NativeInt128 From(Int128 v) =>
        new() { Lo = unchecked((ulong)v), Hi = unchecked((ulong)(v >> 64)) };

    public readonly Int128 ToInt128() => new(Hi, Lo);

    public readonly UInt128 ToUInt128() => new(Hi, Lo);
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}
