// Console tests of RiceMath.Padic. The exit code is not zero when a test fails.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;

namespace RiceMath.Padic.Tests;

internal static class Program
{
    internal static string Root()
    {
        string? dir = Directory.GetCurrentDirectory();
        while (dir != null && !File.Exists(Path.Combine(dir, "capi", "include", "ricemath_padic.h")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return dir ?? throw new InvalidOperationException("run the tests inside the repository");
    }

    internal static void Check(bool ok, string what)
    {
        if (!ok)
        {
            throw new InvalidOperationException("FAILED: " + what);
        }
    }

    private static int Main(string[] args)
    {
        if (args.Length > 0 && args[0] == "child-load")
        {
            // Child process: prove that a bad variable gives a message that names it.
            try
            {
                Console.WriteLine(Padic.Version());
                return 0;
            }
            catch (DllNotFoundException e)
            {
                Console.WriteLine(e.Message);
                return 3;
            }
        }

        string tsv = args.Length > 0 ? args[0] : Path.Combine(Root(), "target", "wasm", "fixture_results.tsv");
        var tests = new (string, Action)[]
        {
            ("coverage", Coverage),
            ("behavior", Behavior),
            ("threads", Threads),
            ("loader", Loader),
            ("page", Page),
            ("replay", () => Replay.Run(tsv)),
        };
        int failed = 0;
        foreach (var (name, run) in tests)
        {
            try
            {
                run();
                Console.WriteLine("ok " + name);
            }
            catch (Exception e)
            {
                failed++;
                Console.WriteLine("FAIL " + name + ": " + e);
            }
        }

        return failed == 0 ? 0 : 1;
    }

    private static string Pascal(string c) =>
        string.Concat(c.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));

    internal static readonly Dictionary<string, string> NoMethod = new()
    {
        ["error_kind"] = "a status code is never given back as a number; read PadicException.Kind",
        ["error_kind_name"] = "a status code is never given back as a number; read PadicException.Kind",
        ["int128_from_i64"] = "C# has Int128, so a plain conversion replaces it",
        ["int128_from_u64"] = "C# has Int128, so a plain conversion replaces it",
    };

    private static void Coverage()
    {
        string root = Root();
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_padic.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        var methods = typeof(Padic).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name).ToHashSet();
        int count = 0;
        foreach (Match m in Regex.Matches(header, @"\brm_padic_([a-z0-9_]+)\("))
        {
            string c = m.Groups[1].Value;
            count++;
            if (methods.Contains(Pascal(c)))
            {
                continue;
            }

            Check(NoMethod.ContainsKey(c) && readme.Contains("rm_padic_" + c + ":"), "no method and no named reason for rm_padic_" + c);
        }

        Check(count >= 50, "header coverage saw too few functions");
        Console.WriteLine("header functions: " + count);
    }

    private static PadicException Catch(Action a)
    {
        try
        {
            a();
        }
        catch (PadicException e)
        {
            return e;
        }

        throw new InvalidOperationException("FAILED: no exception");
    }

    private static void Behavior()
    {
        Check(Padic.Version().Length > 0, "version");
        Check(Padic.Valuation(5, 250) == 3, "valuation");
        PadicException e = Catch(() => Padic.Valuation(5, 0));
        Check(e.Kind == PadicErrorKind.NoValue && e.Reason.Length > 0 && e.Code != 0, "valuation of zero");
        e = Catch(() => Padic.Valuation(4, 12));
        Check(e.Kind == PadicErrorKind.InvalidInput && e.Field.Length > 0, "composite prime: " + e.Message);
        PadicValue a = Padic.FromInteger(5, 7, 4);
        PadicValue b = Padic.FromInteger(7, 3, 4);
        e = Catch(() => Padic.Add(a, b));
        Check(e.Kind == PadicErrorKind.InvalidInput, "different primes");
        e = Catch(() => Padic.RootsModP(5, ReadOnlySpan<long>.Empty.ToArray(), 4));
        Check(e.Code != 0, "empty coefficients");
        Check(Padic.IsSquare(Padic.FromInteger(5, 4, 4)), "4 is a square");
        PadicValue x = Padic.FromRational(5, 1, 3, 4);
        Rational r = Padic.ToRational(x);
        Check(r.Numerator == 1 && r.Denominator == 3, "to rational");
        Check(Padic.Digits(x, 62).SequenceEqual(new ulong[] { 2, 3, 1, 3 }), "digits");
        PadicValue n = Padic.New(5, 0, 2, 3);
        Check(n.Unit == 2 && n.Prec == 3, "new");
        PadicValue z = Padic.Zero(5, 4);
        Check(z.Unit == 0 && z.Prec == 0 && z.Val == 4, "zero");
        Check(Padic.PadicAbs(5, 250, 1).Denominator == 125, "padic abs");
        Check(Padic.RootsModP(5, new long[] { -1, 0, 1 }, 8).Length == 2, "roots mod p");
        Check(Padic.FromDigits(5, 0, new ulong[] { 2, 3, 1, 3 }).Prec == 4, "from digits");
        Check(Padic.Valuation(5, -250) == 3, "negative");
        Check(Padic.Valuation(5, Int128.MaxValue / 3) >= 0, "wide");
        try
        {
            Padic.Digits(x, -1);
            Check(false, "negative capacity");
        }
        catch (ArgumentOutOfRangeException)
        {
        }
    }

    private static void Threads()
    {
        PadicValue a = Padic.FromRational(7, 5, 3, 8);
        PadicValue b = Padic.FromRational(7, 11, 13, 8);
        PadicValue want = Padic.Mul(a, b);
        var bad = new List<string>();
        var threads = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
        {
            for (int i = 0; i < 2000; i++)
            {
                try
                {
                    if (Padic.Mul(a, b) != want || Padic.Valuation(7, 49) != 2)
                    {
                        lock (bad) { bad.Add("different result"); }
                    }

                    Padic.Valuation(7, 0);
                }
                catch (PadicException p) when (p.Kind == PadicErrorKind.NoValue)
                {
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Check(bad.Count == 0, "threads: " + string.Join(",", bad));
    }

    private static void Loader()
    {
        string? self = Environment.ProcessPath;
        string dll = Path.Combine(AppContext.BaseDirectory, Assembly.GetExecutingAssembly().GetName().Name + ".dll");
        var info = new ProcessStartInfo(self!, "\"" + dll + "\" child-load")
        {
            RedirectStandardOutput = true,
            UseShellExecute = false,
        };
        info.Environment["RICEMATH_PADIC_LIB"] = Path.Combine(Path.GetTempPath(), "no-such-folder", "libricemath_padic_capi.so");
        using Process p = Process.Start(info)!;
        string output = p.StandardOutput.ReadToEnd();
        p.WaitForExit();
        Check(p.ExitCode == 3, "child exit " + p.ExitCode + " " + output);
        Check(output.Contains("RICEMATH_PADIC_LIB") && output.Contains("ricemath_padic_capi"), "message: " + output);
    }

    private static void Page()
    {
        string readme = File.ReadAllText(Path.Combine(Root(), "csharp", "README.md"));
        Check(readme.Contains("<!-- user-page -->"), "user-page mark");
        Check(readme.Contains("https://github.com/ricemath/ricemath-padic/tree/main/csharp"), "link");
        Check(readme.Contains("## Release notes"), "release notes");
        foreach (MethodInfo m in typeof(Padic).GetMethods(BindingFlags.Public | BindingFlags.Static).Where(m => m.DeclaringType == typeof(Padic)))
        {
            Check(readme.Contains("### " + m.Name + "\n"), "section for " + m.Name);
        }

        // The example of the page, run again here.
        var lines = new List<string>
        {
            "valuation: " + Padic.Valuation(5, 250),
            "digits: [" + string.Join(", ", Padic.Digits(Padic.FromRational(5, 1, 3, 4), 62)) + "]",
            "fraction: " + Padic.ToRational(Padic.FromRational(5, 1, 3, 4)),
        };
        foreach (string l in lines)
        {
            Check(readme.Contains(l.Replace(CultureInfo.InvariantCulture.NumberFormat.NegativeSign, "-")), "page output: " + l);
        }

        PadicException e = Catch(() => Padic.Valuation(5, 0));
        Check(readme.Contains(e.Kind + ": " + e.Reason), "page error output");
    }
}
