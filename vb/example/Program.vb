Imports System
Imports RiceMath.Padic

Module Program
    Sub Main()
        Console.WriteLine("valuation: " & Padic.Valuation(5UL, Int128.Parse("250")))
        Dim x As PadicValue = Padic.FromRational(5UL, Int128.One, Int128.Parse("3"), 4UI)
        Console.WriteLine("digits: [" & String.Join(", ", Padic.Digits(x, 62)) & "]")
        Dim r As Rational = Padic.ToRational(x)
        Console.WriteLine("fraction: " & r.Numerator.ToString() & "/" & r.Denominator.ToString())
        Try
            Padic.Valuation(5UL, Int128.Zero)
        Catch e As PadicException
            Console.WriteLine("error: " & e.Kind.ToString() & ": " & e.Reason)
        End Try
    End Sub
End Module
