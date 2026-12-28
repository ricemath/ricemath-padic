' Console tests of the Visual Basic calls of RiceMath.Padic. The exit code is not zero when a test fails.
Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports RiceMath.Padic

Module Program
    Private Sub Check(ok As Boolean, what As String)
        If Not ok Then
            Throw New InvalidOperationException("FAILED: " & what)
        End If
    End Sub

    Private Function Root() As String
        Dim dir As String = Directory.GetCurrentDirectory()
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "capi", "include", "ricemath_padic.h"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then
            Throw New InvalidOperationException("run the tests inside the repository")
        End If
        Return dir
    End Function

    ' Slot decoding of the replay rows: the same layout as the C# replay.
    Private Function Slots(text As String) As List(Of ULong)
        Dim result As New List(Of ULong)()
        If text <> "-" Then
            For Each part As String In text.Split(","c)
                result.Add(ULong.Parse(part, NumberStyles.HexNumber, CultureInfo.InvariantCulture))
            Next
        End If
        Return result
    End Function

    Private Function Small(bits As ULong) As Long
        Return CLng(BitConverter.UInt64BitsToDouble(bits))
    End Function

    Private Function ToSigned(bits As ULong) As Long
        Return BitConverter.ToInt64(BitConverter.GetBytes(bits), 0)
    End Function

    Private Function TakeValue(q As Queue(Of ULong)) As PadicValue
        Dim p As ULong = q.Dequeue()
        Dim unit As ULong = q.Dequeue()
        Dim v As Integer = CInt(Small(q.Dequeue()))
        Dim prec As UInteger = CUInt(Small(q.Dequeue()))
        Return New PadicValue(p, unit, v, prec)
    End Function

    Private Function TakeInt128(q As Queue(Of ULong)) As Int128
        Dim lo As ULong = q.Dequeue()
        Dim hi As ULong = q.Dequeue()
        Return New Int128(hi, lo)
    End Function

    Private Function SameArray(a As ULong(), b As List(Of ULong)) As Boolean
        If a.Length <> b.Count Then
            Return False
        End If
        For i As Integer = 0 To a.Length - 1
            If a(i) <> b(i) Then
                Return False
            End If
        Next
        Return True
    End Function

    Private Function FieldOf(e As PadicException) As String
        Return If(e.Field.Length = 0, "-", e.Field)
    End Function

    ' Replay numbers of the data rows (see the C# replay): add, valuation, padicAbs-free forms.
    Private Const FnAdd As Integer = 0
    Private Const FnValuation As Integer = 17
    Private Const FnDigits As Integer = 22
    Private Const FnToRational As Integer = 24
    Private Const FnRootsModP As Integer = 25

    Private Sub ReplayRow(row As String(), counts As Dictionary(Of Integer, Integer))
        Dim number As Integer = Integer.Parse(row(2), CultureInfo.InvariantCulture)
        Dim input As Queue(Of ULong) = New Queue(Of ULong)(Slots(row(4)))
        Dim expected As List(Of ULong) = Slots(row(5))
        Dim status As Integer = Integer.Parse(row(6), CultureInfo.InvariantCulture)
        Dim exp As New Queue(Of ULong)(expected)
        Try
            Select Case number
                Case FnAdd ' record form
                    Dim a As PadicValue = TakeValue(input)
                    Dim b As PadicValue = TakeValue(input)
                    Dim r As PadicValue = Padic.Add(a, b)
                    Check(status = 0, "expected failure " & status.ToString(CultureInfo.InvariantCulture))
                    Check(r = TakeValue(exp), "add result")
                Case FnValuation ' numbers only
                    Dim p As ULong = input.Dequeue()
                    Dim n As Int128 = TakeInt128(input)
                    Dim r As UInteger = Padic.Valuation(p, n)
                    Check(status = 0, "expected failure")
                    Check(CLng(r) = Small(exp.Dequeue()), "valuation result")
                Case FnDigits ' array form
                    Dim x As PadicValue = TakeValue(input)
                    Dim r As ULong() = Padic.Digits(x, 62)
                    Check(status = 0, "expected failure")
                    Check(SameArray(r, expected), "digits result")
                Case FnToRational ' record form with two Int128
                    Dim x As PadicValue = TakeValue(input)
                    Dim r As Rational = Padic.ToRational(x)
                    Check(status = 0, "expected failure")
                    Check(r.Numerator = TakeInt128(exp) AndAlso r.Denominator = TakeInt128(exp), "toRational result")
                Case FnRootsModP ' array in, array out
                    Dim p As ULong = input.Dequeue()
                    Dim coeffs As New List(Of Long)()
                    While input.Count > 0
                        coeffs.Add(ToSigned(input.Dequeue()))
                    End While
                    Dim r As ULong() = Padic.RootsModP(p, coeffs.ToArray(), 32)
                    Check(status = 0, "expected failure")
                    Check(SameArray(r, expected), "rootsModP result")
                Case Else
                    Return
            End Select
        Catch e As PadicException
            Check(status <> 0 AndAlso e.Code = status AndAlso FieldOf(e) = row(7), "different error: " & e.Message)
        End Try
        counts(number) = counts.GetValueOrDefault(number) + 1
    End Sub

    Private Sub Replay(path As String)
        Dim counts As New Dictionary(Of Integer, Integer)()
        For Each line As String In File.ReadAllLines(path)
            If line.StartsWith("R" & vbTab, StringComparison.Ordinal) Then
                ReplayRow(line.Split(vbTab(0)), counts)
            End If
        Next
        For Each n As Integer In New Integer() {FnAdd, FnValuation, FnDigits, FnToRational, FnRootsModP}
            Check(counts.GetValueOrDefault(n) > 0, "no replay row for function " & n.ToString(CultureInfo.InvariantCulture))
        Next
        Console.WriteLine("replay: ok")
    End Sub

    Private Sub Errors()
        Dim caught As PadicException = Nothing
        Try
            Padic.Valuation(5UL, Int128.Zero)
        Catch e As PadicException
            caught = e
        End Try
        Check(caught IsNot Nothing, "no exception for a rejected input")
        Check(caught.Kind = PadicErrorKind.NoValue, "error kind")
        Check(caught.Reason = "the valuation of 0 is infinite", "error reason")
        Dim bad As PadicException = Nothing
        Try
            Padic.FromInteger(4UL, Int128.One, 3UI)
        Catch e As PadicException
            bad = e
        End Try
        Check(bad IsNot Nothing, "no exception for a prime that is not prime")
        Check(bad.Kind = PadicErrorKind.InvalidInput, "invalid input kind")
        Check(bad.Field.Length > 0, "error field")
        Console.WriteLine("errors: ok field=" & bad.Field)
    End Sub

    Private Sub Page()
        Dim text As String = File.ReadAllText(Path.Combine(Root(), "vb", "README.md"))
        Check(text.Contains("<!-- user-page -->"), "user-page mark")
        Check(Not text.Contains("<!-- package: in preparation -->"), "preparation mark")
        Dim names As New HashSet(Of String)()
        For Each m As MethodInfo In GetType(Padic).GetMethods(BindingFlags.Public Or BindingFlags.Static)
            names.Add(m.Name)
        Next
        Dim count As Integer = 0
        For Each line As String In text.Split(vbLf(0))
            If line.StartsWith("### ", StringComparison.Ordinal) Then
                Dim name As String = line.Substring(4).Trim()
                Check(names.Contains(name), "the page names a function that the assembly does not have: " & name)
                count += 1
            End If
        Next
        Check(count > 40, "the page has too few function sections")
        Console.WriteLine("page: ok " & count.ToString(CultureInfo.InvariantCulture) & " functions")
    End Sub

    Function Main(args As String()) As Integer
        Dim tsv As String = If(args.Length > 0, args(0), Path.Combine(Root(), "target", "vb", "fixture_results.tsv"))
        Dim failed As Integer = 0
        Dim tests As New List(Of KeyValuePair(Of String, Action))()
        tests.Add(New KeyValuePair(Of String, Action)("errors", AddressOf Errors))
        tests.Add(New KeyValuePair(Of String, Action)("page", AddressOf Page))
        tests.Add(New KeyValuePair(Of String, Action)("replay", Sub() Replay(tsv)))
        For Each t As KeyValuePair(Of String, Action) In tests
            Try
                t.Value.Invoke()
                Console.WriteLine("ok " & t.Key)
            Catch e As Exception
                failed += 1
                Console.WriteLine("FAIL " & t.Key & ": " & e.ToString())
            End Try
        Next
        Return If(failed = 0, 0, 1)
    End Function
End Module
