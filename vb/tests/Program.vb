Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Sky

Module Tests
    Private failures As Integer
    Private root As String = "."

    Function Main(args As String()) As Integer
        root = FindRoot()
        Dim names As String() = {"Numbers", "Single", "Array", "Structure", "Measured", "Rejected", "Page"}
        Dim tests As Action() = {AddressOf Numbers, AddressOf SingleForm, AddressOf ArrayForm, AddressOf StructureForm,
                                 AddressOf MeasuredForm, AddressOf Rejected, AddressOf Page}
        For i As Integer = 0 To tests.Length - 1
            Dim before As Integer = failures
            Try
                tests(i)()
            Catch e As Exception
                Fail(names(i) & ": unexpected " & e.ToString())
            End Try
            Console.WriteLine(If(failures = before, "ok   ", "FAIL ") & names(i))
        Next
        Console.WriteLine(If(failures = 0, "vb tests: all passed", "vb tests: " & failures.ToString(CultureInfo.InvariantCulture) & " failures"))
        Return If(failures = 0, 0, 1)
    End Function

    Private Sub Fail(message As String)
        failures += 1
        Console.Error.WriteLine("  failure: " & message)
    End Sub

    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then Fail(message)
    End Sub

    Private Function FindRoot() As String
        Dim dir As DirectoryInfo = New DirectoryInfo(Directory.GetCurrentDirectory())
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir.FullName, "capi", "include", "ricemath_sky.h"))
            dir = dir.Parent
        End While
        If dir Is Nothing Then Throw New InvalidOperationException("Run the tests inside the repository.")
        Return dir.FullName
    End Function

    Private Function Number(text As String) As Double
        Select Case text
            Case "nan", "NaN" : Return Double.NaN
            Case "inf", "Infinity" : Return Double.PositiveInfinity
            Case "-inf", "-Infinity" : Return Double.NegativeInfinity
            Case Else : Return Double.Parse(text, CultureInfo.InvariantCulture)
        End Select
    End Function

    ' Rows of tests/fixtures/values.tsv for one function: columns are
    ' function, variant, a1 .. a7, error, oracle, oracle digits, tolerance, period.
    Private Function Rows(name As String) As List(Of String())
        Dim list As New List(Of String())
        For Each line As String In File.ReadLines(Path.Combine(root, "tests", "fixtures", "values.tsv"))
            If line.StartsWith("#", StringComparison.Ordinal) Then Continue For
            Dim c As String() = line.Split(ControlChars.Tab)
            If c(0) = name Then list.Add(c)
        Next
        Return list
    End Function

    Private Function Within(actual As Double, c As String()) As Boolean
        Dim delta As Double = actual - Number(c(10))
        If c(13) = "tau" Then delta = Math.IEEERemainder(delta, 2 * Math.PI)
        Return Math.Abs(delta) <= Number(c(12))
    End Function

    ' Given the rows of julian_day (numbers only), when Visual Basic calls JulianDay, then each value is in the tolerance.
    Private Sub Numbers()
        Dim count As Integer = 0
        For Each c As String() In Rows("julian_day")
            If c(9) <> "-" Then Continue For
            Dim actual As Double = Sky.JulianDay(CInt(Number(c(2))), CUInt(Number(c(3))), Number(c(4)))
            Check(Within(actual, c), String.Join(" ", c) & " -> " & actual.ToString(CultureInfo.InvariantCulture))
            count += 1
        Next
        Check(count >= 5, "julian_day rows: " & count.ToString(CultureInfo.InvariantCulture))
    End Sub

    ' Given the delta_t rows whose year a Single holds exactly, when the Single is passed, then the value is in the tolerance.
    Private Sub SingleForm()
        Dim count As Integer = 0
        For Each c As String() In Rows("delta_t")
            If c(9) <> "-" Then Continue For
            Dim year As Single = CSng(Number(c(2)))
            If CDbl(year) <> Number(c(2)) Then Continue For
            Dim actual As Double = Sky.DeltaT(year)
            Check(Within(actual, c), String.Join(" ", c) & " -> " & actual.ToString(CultureInfo.InvariantCulture))
            count += 1
        Next
        Check(count >= 3, "delta_t Single rows: " & count.ToString(CultureInfo.InvariantCulture))
    End Sub

    ' Given the constellation rows with a boundary table, when an array is passed, then the abbreviation is the same.
    Private Sub ArrayForm()
        Dim count As Integer = 0
        For Each line As String In File.ReadLines(Path.Combine(root, "tests", "fixtures", "constellations.tsv"))
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.StartsWith("function", StringComparison.Ordinal) Then Continue For
            Dim c As String() = line.Split(ControlChars.Tab)
            If c(0) <> "constellation_at" OrElse c(5) = "-" OrElse c(5).StartsWith("NULL:", StringComparison.Ordinal) OrElse c(6) <> "-" Then Continue For
            Dim table As ConstellationBoundary() = c(5).Split(";"c).
                Select(Function(p) p.Split(","c)).
                Select(Function(f) New ConstellationBoundary(Number(f(0)), Number(f(1)), Number(f(2)), f(3))).ToArray()
            Dim actual As Constellation = Sky.ConstellationAt(Number(c(2)), Number(c(3)), Number(c(4)), table)
            Check(actual.HasMatch = (c(7) <> "-"), line)
            If actual.HasMatch Then Check(actual.Abbreviation = c(7), line)
            count += 1
        Next
        Check(count >= 3, "constellation_at rows: " & count.ToString(CultureInfo.InvariantCulture))
    End Sub

    ' Given the sun_position rows, when SunPosition returns a structure, then each field is in the tolerance.
    Private Sub StructureForm()
        Dim count As Integer = 0
        For Each c As String() In Rows("sun_position")
            If c(9) <> "-" Then Continue For
            Dim sun As SunPosition = Sky.SunPosition(Number(c(2)))
            Dim field As String = String.Concat(c(1).Split("_"c).Select(Function(p) Char.ToUpperInvariant(p(0)) & p.Substring(1)))
            Dim actual As Double = Convert.ToDouble(GetType(SunPosition).GetProperty(field).GetValue(sun), CultureInfo.InvariantCulture)
            Check(Within(actual, c), String.Join(" ", c) & " -> " & actual.ToString(CultureInfo.InvariantCulture))
            count += 1
        Next
        Check(count >= 20, "sun_position rows: " & count.ToString(CultureInfo.InvariantCulture))
    End Sub

    ' Given the reference table of gradients, when AngularSeparation gets Measured inputs, then std_dev and value agree.
    Private Sub MeasuredForm()
        Const sd As Double = 0.000001
        Dim count As Integer = 0
        For Each line As String In File.ReadAllLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv"))
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.StartsWith("function", StringComparison.Ordinal) Then Continue For
            Dim f As String() = line.Split(ControlChars.Tab)
            If f(0) <> "angular_separation" Then Continue For
            Dim x As Double() = f.Skip(2).Take(4).Where(Function(t) t.Length > 0).Select(AddressOf Number).ToArray()
            Dim result As MeasuredResult = Sky.AngularSeparation(New Measured(x(0), sd), New Measured(x(1), sd), New Measured(x(2), sd), New Measured(x(3), sd))
            Dim plain As Double = Sky.AngularSeparation(x(0), x(1), x(2), x(3))
            Dim output As String = result.Outputs(Integer.Parse(f(1), CultureInfo.InvariantCulture))
            Dim sum As Double = 0
            For i As Integer = 0 To x.Length - 1
                Dim want As Double = Number(f(6 + i))
                sum += want * want
            Next
            Dim expected As Double = Math.Sqrt(sum) * sd
            Check(Math.Abs(result.StdDev(output) - expected) <= 0.000000001 * expected, "std_dev " & result.StdDev(output).ToString(CultureInfo.InvariantCulture))
            Check(BitConverter.DoubleToInt64Bits(result.Value(output)) = BitConverter.DoubleToInt64Bits(plain), "value bits")
            count += 1
        Next
        Check(count >= 1, "angular_separation rows: " & count.ToString(CultureInfo.InvariantCulture))
        Dim bad As SkyException = Nothing
        Try
            Dim m As Measured = New Measured(1.0, -1.0)
        Catch e As SkyException
            bad = e
        End Try
        Check(bad IsNot Nothing AndAlso bad.Field = "std_dev", "negative std_dev names std_dev")
    End Sub

    ' Given a month of 13, when Visual Basic calls JulianDay, then it catches SkyException with the kind and the field.
    Private Sub Rejected()
        Dim caught As SkyException = Nothing
        Try
            Sky.JulianDay(2024, 13UI, 1.0)
        Catch e As SkyException
            caught = e
        End Try
        Check(caught IsNot Nothing, "no exception")
        If caught IsNot Nothing Then
            Check(caught.Kind = SkyErrorKind.InvalidInput, "kind " & caught.Kind.ToString())
            Check(caught.Field = "month", "field " & caught.Field)
            Check(caught.Reason.Length > 0, "reason")
        End If
    End Sub

    ' Given the page vb/README.md, when each function name on it is looked up, then the assembly has a method of that name.
    Private Sub Page()
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim methods As HashSet(Of String) = New HashSet(Of String)(
            GetType(Sky).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim count As Integer = 0
        For Each m As Match In Regex.Matches(page, "^### `(\w+)`", RegexOptions.Multiline)
            Check(methods.Contains(m.Groups(1).Value), "the assembly has no method " & m.Groups(1).Value)
            count += 1
        Next
        Check(count >= 50, "page sections: " & count.ToString(CultureInfo.InvariantCulture))
    End Sub
End Module
