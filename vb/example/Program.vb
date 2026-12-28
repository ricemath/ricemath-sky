Imports System
Imports System.Globalization
Imports RiceMath.Sky

Module Example
    Sub Main()
        Dim jd As Double = Sky.JulianDay(2024, 6UI, 21.0)
        Dim dt As Double = Sky.DeltaT(2024.5)
        Dim tt As Double = Sky.TtFromUt1(jd, dt)
        Dim inv As CultureInfo = CultureInfo.InvariantCulture
        Console.WriteLine("JD UT1: " & jd.ToString("F9", inv))
        Console.WriteLine("Delta T: " & dt.ToString("F9", inv) & " s")
        Console.WriteLine("JD TT: " & tt.ToString("F9", inv))
    End Sub
End Module
