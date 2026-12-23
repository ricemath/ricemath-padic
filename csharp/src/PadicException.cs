// The one exception class of the assembly.
using System;
using System.Text;

namespace RiceMath.Padic;

/// <summary>The error kinds of the native library.</summary>
public enum PadicErrorKind
{
    /// <summary>An argument is not valid.</summary>
    InvalidInput = 1,

    /// <summary>The result has no value.</summary>
    NoValue = 2,

    /// <summary>A null pointer was passed.</summary>
    NullPointer = 3,

    /// <summary>The library caught an internal panic.</summary>
    Panic = 4,

    /// <summary>The library gave an error that this assembly does not know.</summary>
    UnknownError = 5,
}

/// <summary>A failed call of the native library, with the fields of the C error detail.</summary>
public sealed class PadicException : Exception
{
    internal PadicException(int code, uint set, ulong expected, ulong found, ulong index,
        double expectedValue, double foundValue, string field, string reason)
        : base($"{KindOf(code)}: {field}: {reason}")
    {
        Kind = KindOf(code);
        Code = code;
        Set = set;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
        Field = field;
        Reason = reason;
    }

    /// <summary>Gets the error kind.</summary>
    public PadicErrorKind Kind { get; }

    /// <summary>Gets the encoded code of the C library.</summary>
    public int Code { get; }

    /// <summary>Gets the flags of the optional fields: 1 expected, 2 found, 4 index, 8 expected value, 16 found value.</summary>
    public uint Set { get; }

    /// <summary>Gets the expected integer (valid when bit 1 of Set is on).</summary>
    public ulong Expected { get; }

    /// <summary>Gets the found integer (valid when bit 2 of Set is on).</summary>
    public ulong Found { get; }

    /// <summary>Gets the index (valid when bit 4 of Set is on).</summary>
    public ulong Index { get; }

    /// <summary>Gets the expected number (valid when bit 8 of Set is on).</summary>
    public double ExpectedValue { get; }

    /// <summary>Gets the found number (valid when bit 16 of Set is on).</summary>
    public double FoundValue { get; }

    /// <summary>Gets the name of the argument at fault; it can be empty.</summary>
    public string Field { get; }

    /// <summary>Gets the reason in words.</summary>
    public string Reason { get; }

    internal static PadicErrorKind KindOf(int code) => (code & 255) switch
    {
        1 => PadicErrorKind.InvalidInput,
        2 => PadicErrorKind.NoValue,
        3 => PadicErrorKind.NullPointer,
        4 => PadicErrorKind.Panic,
        _ => PadicErrorKind.UnknownError,
    };

    internal static unsafe PadicException From(int code, NativeDetail* d)
    {
        int c = d->Code != 0 ? d->Code : code;
        return new PadicException(c, d->Set, d->Expected, d->Found, d->Index, d->ExpectedValue,
            d->FoundValue, Text(d->Field, 32), Text(d->Reason, 128));
    }

    private static unsafe string Text(byte* p, int max)
    {
        int n = 0;
        while (n < max && p[n] != 0)
        {
            n++;
        }

        return Encoding.UTF8.GetString(p, n);
    }
}
