// Replays the native results derived from every repository fixture set, with exact bits.
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;

namespace RiceMath.Padic.Tests;

internal static class Replay
{
    private sealed record Function(string Name, string Input, string Output, int[] Order, int Capacity);

    private static readonly int[] None = Array.Empty<int>();

    private static readonly Function[] Functions =
    {
        new("add", "vv", "v", None, 0), new("sub", "vv", "v", None, 0), new("mul", "vv", "v", None, 0),
        new("div", "vv", "v", None, 0), new("neg", "v", "v", None, 0), new("inverse", "v", "v", None, 0),
        new("log", "v", "v", None, 0), new("exp", "v", "v", None, 0), new("moritaGamma", "v", "v", None, 0),
        new("sqrt", "v", "v", None, 0), new("pow", "vi", "v", None, 0), new("isSquare", "v", "s", None, 0),
        new("teichmuller", "uus", "v", None, 0), new("fromInteger", "ujs", "v", None, 0),
        new("fromRational", "ujjs", "v", None, 0), new("valuation", "uj", "s", None, 0),
        new("rationalValuation", "ujj", "s", None, 0), new("factorialValuation", "uu", "u", None, 0),
        new("binomialValuation", "uuu", "u", None, 0), new("padicAbs", "ujj", "jj", None, 0),
        new("digits", "v", "U", None, 62), new("fromDigits", "usU", "v", None, 0),
        new("toRational", "v", "jj", None, 0), new("rootsModP", "uI", "U", None, 32),
        new("henselLift", "uusI", "v", new[] { 0, 3, 1, 2 }, 0), new("simpleRoots", "usI", "V", new[] { 0, 2, 1 }, 32),
        new("mahlerCoefficients", "V", "V", None, -1), new("mahlerValues", "V", "V", None, -1),
        new("henselLiftGeneral", "uussI", "v", new[] { 0, 4, 1, 2, 3 }, 0), new("newtonPolygon", "uI", "T", None, 33),
        new("rootValuations", "uI", "R", None, 33), new("rootsInZp", "usI", "V", new[] { 0, 2, 1 }, 32),
        new("factorialUnit", "uus", "v", None, 0), new("factorialPadic", "uus", "v", None, 0),
        new("binomialPadic", "uuus", "v", None, 0), new("principalUnit", "v", "v", None, 0),
        new("unitPower", "vv", "v", None, 0), new("principalRoot", "vu", "v", None, 0),
        new("nthRootCount", "uu", "u", None, 0), new("isNthPower", "vu", "s", None, 0),
        new("nthRoot", "vu", "v", None, 0), new("hilbertSymbol", "vv", "s", None, 0),
        new("squareClass", "v", "j", None, 0), new("formDiscriminant", "V", "j", None, 0),
        new("hasseInvariant", "V", "s", None, 0), new("isIsotropic", "V", "s", None, 0),
    };

    private static ulong[] Slots(string text) =>
        text == "-" ? Array.Empty<ulong>() : text.Split(',').Select(s => ulong.Parse(s, System.Globalization.NumberStyles.HexNumber, null)).ToArray();

    private static long Small(ulong bits) => (long)BitConverter.UInt64BitsToDouble(bits);

    private static ulong Small(long n) => BitConverter.DoubleToUInt64Bits(n);

    private static object Take(Queue<ulong> q, char type)
    {
        switch (type)
        {
            case 'V':
                var values = new List<PadicValue>();
                while (q.Count > 0)
                {
                    values.Add((PadicValue)Take(q, 'v'));
                }

                return values.ToArray();
            case 'I':
                var all = q.ToArray(); q.Clear(); return all.Select(x => unchecked((long)x)).ToArray();
            case 'U':
                var rest = q.ToArray(); q.Clear(); return rest;
            case 'v':
                ulong p = q.Dequeue();
                ulong unit = q.Dequeue();
                int val = (int)Small(q.Dequeue());
                uint prec = unchecked((uint)Small(q.Dequeue()));
                return new PadicValue(p, unit, val, prec);
            case 'j':
                ulong lo = q.Dequeue();
                return new Int128(q.Dequeue(), lo);
            case 's':
                return Small(q.Dequeue());
            case 'i':
                return unchecked((long)q.Dequeue());
            default:
                return q.Dequeue();
        }
    }

    private static object Coerce(object o, Type t)
    {
        if (o is long l)
        {
            if (t == typeof(uint)) { return unchecked((uint)l); }
            if (t == typeof(int)) { return unchecked((int)l); }
            if (t == typeof(ulong)) { return unchecked((ulong)l); }
            return l;
        }

        if (o is long[] la && t == typeof(long[])) { return la; }
        return o;
    }

    private static void Encode(List<ulong> o, object v, string layout)
    {
        switch (v)
        {
            case PadicValue x:
                o.Add(x.P); o.Add(x.Unit); o.Add(Small(x.Val)); o.Add(Small(x.Prec));
                break;
            case Vertex x:
                o.Add(Small(x.Degree)); o.Add(Small(x.Valuation));
                break;
            case RootValuation x:
                o.Add(unchecked((ulong)x.Numerator)); o.Add(x.Denominator); o.Add(Small(x.Multiplicity));
                break;
            case Rational x:
                Encode(o, x.Numerator, "j"); Encode(o, x.Denominator, "j");
                break;
            case UnsignedRational x:
                o.Add(unchecked((ulong)x.Numerator)); o.Add(unchecked((ulong)(x.Numerator >> 64)));
                o.Add(unchecked((ulong)x.Denominator)); o.Add(unchecked((ulong)(x.Denominator >> 64)));
                break;
            case Int128 x:
                o.Add(unchecked((ulong)x)); o.Add(unchecked((ulong)(x >> 64)));
                break;
            case bool x:
                o.Add(Small(x ? 1 : 0));
                break;
            case int x:
                o.Add(Small(x));
                break;
            case uint x:
                o.Add(Small(x));
                break;
            case ulong x:
                o.Add(x);
                break;
            case Array arr:
                foreach (object item in arr)
                {
                    Encode(o, item, layout.ToLowerInvariant());
                }

                break;
            default:
                throw new InvalidOperationException("cannot encode " + v.GetType());
        }
    }

    private static void One(string[] row, HashSet<int> covered)
    {
        int number = int.Parse(row[2]);
        covered.Add(number);
        Function f = Functions[number < 15 ? number : number - 2];
        var input = new Queue<ulong>(Slots(row[4]));
        var decoded = f.Input.Select(c => Take(input, c)).ToList();
        Program.Check(input.Count == 0, "unconsumed slots");
        var args = (f.Order.Length == 0 ? decoded : f.Order.Select(i => decoded[i]).ToList()).ToList();
        if (f.Capacity != 0)
        {
            args.Add((long)(f.Capacity == -1 ? ((Array)args[0]).Length : f.Capacity));
        }

        string name = char.ToUpperInvariant(f.Name[0]) + f.Name[1..];
        MethodInfo method = typeof(Padic).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .First(m => m.Name == name && m.GetParameters().Length == args.Count
                && m.GetParameters().All(p => !p.ParameterType.IsByRefLike));
        object[] call = method.GetParameters().Select((p, i) => Coerce(args[i], p.ParameterType)).ToArray();
        int status = int.Parse(row[6]);
        try
        {
            object? value = method.Invoke(null, call);
            Program.Check(status == 0, "expected native failure " + status);
            var bits = new List<ulong>();
            Encode(bits, value!, f.Output);
            Program.Check(bits.SequenceEqual(Slots(row[5])), "different result bits: " + string.Join(",", bits) + " != " + row[5]);
        }
        catch (TargetInvocationException t) when (t.InnerException is PadicException e)
        {
            string field = e.Field.Length == 0 ? "-" : e.Field;
            Program.Check(status != 0 && e.Code == status && field == row[7], "different error: " + e.Message);
        }
    }

    internal static void Run(string path)
    {
        int count = 0;
        int end = -1;
        var covered = new HashSet<int>();
        string[] lines = File.ReadAllLines(path);
        foreach (string line in lines)
        {
            if (line.StartsWith("R\t", StringComparison.Ordinal))
            {
                try
                {
                    One(line.Split('\t'), covered);
                }
                catch (Exception e)
                {
                    throw new InvalidOperationException(line, e);
                }

                count++;
            }
            else if (line.StartsWith("END ", StringComparison.Ordinal))
            {
                end = int.Parse(line[4..]);
            }
        }

        Program.Check(count > 0 && count == end && lines[^1] == "END " + count, "replay count mismatch");
        var expected = Enumerable.Range(0, 48).Where(i => i != 15 && i != 16).ToHashSet();
        Program.Check(covered.SetEquals(expected), "missing function replay");
        Console.WriteLine("exact replay: " + count + " rows, " + covered.Count + " functions");
    }
}
