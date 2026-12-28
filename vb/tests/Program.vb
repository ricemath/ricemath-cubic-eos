Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.CubicEos

' A plain program: it calls the C# assembly from Visual Basic, one function of each form, and compares
' the results with the data that the C# tests replay, at the tolerance of the C# tests.
Module Program
    Private Const Eps64 As Double = 2.220446049250313E-16
    Private Const Eps32 As Double = 1.1920928955078125E-07
    Private failures As Integer

    Function Main(args As String()) As Integer
        If args.Length <> 3 Then
            Console.Error.WriteLine("usage: Tests <fixture_results.tsv> <uncertain_reference.tsv> <readme>")
            Return 2
        End If
        Dim fixture As String = args(0)
        Dim reference As String = args(1)
        Dim readme As String = args(2)
        Execute("replay of the fixture rows", Sub() Replay(fixture))
        Execute("measured numbers with a standard deviation", Sub() MeasuredReplay(reference))
        Execute("a rejected input", AddressOf Rejected)
        Execute("function names of the page", Sub() PageNames(readme))
        Console.WriteLine(If(failures = 0, "vb tests: all passed", "vb tests: " & failures.ToString(CultureInfo.InvariantCulture) & " failed"))
        Return If(failures = 0, 0, 1)
    End Function

    Private Sub Execute(name As String, test As Action)
        Try
            test()
            Console.WriteLine("ok   " & name)
        Catch e As Exception
            failures += 1
            Console.WriteLine("FAIL " & name & ": " & e.Message)
        End Try
    End Sub

    Private Sub Check(condition As Boolean, message As String)
        If Not condition Then
            Throw New InvalidOperationException(message)
        End If
    End Sub

    Private Function Num(text As String) As Double
        Return Double.Parse(text, CultureInfo.InvariantCulture)
    End Function

    Private Function Decode(text As String) As Double()
        If text = "-" Then
            Return Array.Empty(Of Double)()
        End If
        ' The fixture rows hold the bits of an f64 value for both forms.
        Return text.Split(","c).Select(Function(h) BitConverter.UInt64BitsToDouble(Convert.ToUInt64(h, 16))).ToArray()
    End Function

    Private Function Slice(a As Double(), first As Integer, count As Integer) As Double()
        Dim part(count - 1) As Double
        Array.Copy(a, first, part, 0, count)
        Return part
    End Function

    Private Function Slice32(a As Single(), first As Integer, count As Integer) As Single()
        Dim part(count - 1) As Single
        Array.Copy(a, first, part, 0, count)
        Return part
    End Function

    ' The first number is a family only for some functions; others start with a temperature.
    Private Function FamilyOf(a As Double()) As Family
        If a.Length > 0 AndAlso a(0) >= 0.0 AndAlso a(0) <= 3.0 Then
            Return CType(CInt(a(0)), Family)
        End If
        Return Family.VanDerWaals
    End Function

    ' The forms: numbers only (ZPhase), array (RachfordRice), structure (ZRoots, PureA with a Component).
    Private Function Call64([function] As Integer, a As Double()) As Double()
        Dim family As Family = FamilyOf(a)
        Select Case [function]
            Case 4
                Return {CubicEos.PureA(family, New Component(Of Double)(a(1), a(2), a(3)), a(4))}
            Case 6
                Return {CubicEos.PureB(family, New Component(Of Double)(a(1), a(2), a(3)))}
            Case 9
                Dim n As Integer = CInt(a(0))
                Return {CubicEos.RachfordRice(Slice(a, 1, n), Slice(a, 1 + n, n))}
            Case 14
                Dim r As Roots(Of Double) = CubicEos.ZRoots(family, a(1), a(2))
                Dim v As Double() = {r.Count, r.Z0, r.Z1, r.Z2}
                For k As Integer = 0 To 3
                    If k > r.Count Then v(k) = 0.0
                Next
                Return v
            Case 15
                Return {CubicEos.ZPhase(family, a(1), a(2), CType(CInt(a(3)), Phase))}
            Case Else
                Return Nothing
        End Select
    End Function

    ' The Single form.
    Private Function Call32([function] As Integer, d As Double()) As Double()
        Dim a As Single() = d.Select(Function(v) CSng(v)).ToArray()
        Dim family As Family = FamilyOf(a)
        Select Case [function]
            Case 3
                Return {CDbl(CubicEos.Alpha(family, a(1), a(2)))}
            Case 4
                Return {CDbl(CubicEos.PureA(family, New Component(Of Single)(a(1), a(2), a(3)), a(4)))}
            Case 6
                Return {CDbl(CubicEos.PureB(family, New Component(Of Single)(a(1), a(2), a(3))))}
            Case 19
                Return {CDbl(CubicEos.WilsonK(New Component(Of Single)(a(0), a(1), a(2)), a(3), a(4)))}
            Case Else
                Return Nothing
        End Select
    End Function

    Private Sub Replay(path As String)
        Dim rows As Integer = 0
        Dim singles As Integer = 0
        Dim errorRows As Integer = 0
        For Each line As String In File.ReadLines(path)
            Dim f As String() = line.Split(vbTab(0))
            If f.Length < 8 OrElse f(0) <> "R" Then
                Continue For
            End If
            Dim is32 As Boolean = f(1) = "f32"
            Dim [function] As Integer = Integer.Parse(f(2), CultureInfo.InvariantCulture)
            Dim a As Double() = Decode(f(4))
            Dim want As Double() = Decode(f(5))
            Dim status As Integer = Integer.Parse(f(6), CultureInfo.InvariantCulture)
            Dim got As Double() = Nothing
            Dim threw As Boolean = False
            Try
                got = If(is32, Call32([function], a), Call64([function], a))
            Catch e As CubicEosException
                threw = True
                Check(status <> 0 AndAlso CInt(e.Kind) = (status And 255), f(3) & ": unexpected error " & e.Message)
            End Try
            If got Is Nothing AndAlso Not threw Then
                Continue For
            End If
            If status <> 0 Then
                Check(threw, f(3) & ": expected an error")
                errorRows += 1
                Continue For
            End If
            Check(got IsNot Nothing AndAlso got.Length = want.Length, f(3) & ": result length")
            Dim eps As Double = If(is32, Eps32, Eps64)
            For i As Integer = 0 To want.Length - 1
                Dim tolerance As Double = 64.0 * eps * Math.Abs(want(i))
                Check(Math.Abs(got(i) - want(i)) <= tolerance,
                      f(3) & ": " & got(i).ToString("R", CultureInfo.InvariantCulture) & " differs from " & want(i).ToString("R", CultureInfo.InvariantCulture))
            Next
            rows += 1
            If is32 Then singles += 1
        Next
        Check(rows > 100, "too few fixture rows replayed: " & rows.ToString(CultureInfo.InvariantCulture))
        Check(singles > 10, "too few Single rows replayed: " & singles.ToString(CultureInfo.InvariantCulture))
        Check(errorRows > 0, "no rejected row replayed")
    End Sub

    ' Measured numbers: exact inputs give the value of the reference table and a standard deviation of 0.
    Private Sub MeasuredReplay(path As String)
        Dim rows As Integer = 0
        For Each line As String In File.ReadLines(path)
            Dim c As String() = line.Split(vbTab(0))
            If c.Length < 8 OrElse c(0) <> "pure_b" Then
                Continue For
            End If
            Dim family As Family = CType(Integer.Parse(c(1), CultureInfo.InvariantCulture), Family)
            Dim x As Double() = c(4).Split(","c).Select(AddressOf Num).ToArray()
            Dim comp As New Component(Of Measured)(Measured.Exact(x(0)), Measured.Exact(x(1)), Measured.Exact(x(2)))
            Dim got As UncertainResult = CubicEos.PureB(family, comp)
            Dim want As Double = Num(c(6))
            Check(Math.Abs(got.Value - want) <= 1.0E-9 * Math.Abs(want) + 1.0E-300, "pure_b " & c(4) & ": value " & got.Value.ToString("R", CultureInfo.InvariantCulture))
            Check(got.StdDev = 0.0, "pure_b: exact inputs give a standard deviation of 0")
            Dim plain As Double = CubicEos.PureB(family, New Component(Of Double)(x(0), x(1), x(2)))
            Check(BitConverter.DoubleToInt64Bits(got.Value) = BitConverter.DoubleToInt64Bits(plain), "pure_b: bits of the plain value")
            rows += 1
        Next
        Check(rows >= 8, "rows replayed: " & rows.ToString(CultureInfo.InvariantCulture))

        ' A real spread gives a standard deviation above 0.
        Dim spread As New Component(Of Measured)(New Measured(190.56, 0.05), New Measured(4.599E6, 5.0E3), New Measured(0.0115, 0.002))
        Dim r As UncertainResult = CubicEos.PureA(Family.Pr, spread, New Measured(150.0, 0.5))
        Check(r.StdDev > 0.0, "a measured input gives a standard deviation above 0")
    End Sub

    ' A rejected input: the exception has the kind and the field.
    Private Sub Rejected()
        Dim methane As New Component(Of Double)(190.56, 4.599E6, 0.0115)
        Dim caught As Boolean = False
        Try
            CubicEos.PureA(Family.Pr, methane, -1.0)
        Catch e As CubicEosException
            caught = True
            Check(e.Kind = ErrorKind.InvalidInput, "kind: " & e.Kind.ToString())
            Check(e.Field.Length > 0, "the field is empty")
        End Try
        Check(caught, "no exception for a rejected input")
    End Sub

    ' Each function name that the page shows exists in the assembly.
    Private Sub PageNames(path As String)
        Dim page As String = File.ReadAllText(path)
        Dim names As New HashSet(Of String)(
            GetType(CubicEos).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim seen As Integer = 0
        For Each m As Match In Regex.Matches(page, "CubicEos\.([A-Z][A-Za-z0-9]*)\(")
            Check(names.Contains(m.Groups(1).Value), "the page names a function that the assembly lacks: " & m.Groups(1).Value)
            seen += 1
        Next
        Check(seen > 50, "the page names too few functions: " & seen.ToString(CultureInfo.InvariantCulture))
    End Sub
End Module
