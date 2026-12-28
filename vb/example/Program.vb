Imports System.Globalization
Imports RiceMath.CubicEos

Module Program
    Sub Main()
        Dim methane As New Component(Of Double)(190.56, 4.599E6, 0.0115)
        Dim z As Double = CubicEos.ZPhase(Family.Pr, 0.2, 0.03, Phase.Vapor)
        Console.WriteLine("Z = " & z.ToString("F4", CultureInfo.InvariantCulture))

        Dim measured As New Component(Of Measured)(
            New Measured(190.56, 0.05), New Measured(4.599E6, 5.0E3), New Measured(0.0115, 0.002))
        Dim plain As Double = CubicEos.PureA(Family.Pr, methane, 150.0)
        Dim result As UncertainResult = CubicEos.PureA(Family.Pr, measured, New Measured(150.0, 0.5))
        Console.WriteLine("plain a: " & plain.ToString("G6", CultureInfo.InvariantCulture))
        Console.WriteLine("measured a: " & result.Value.ToString("G6", CultureInfo.InvariantCulture) &
                          " +/- " & result.StdDev.ToString("G2", CultureInfo.InvariantCulture))
        Dim near As UncertainResult = CubicEos.PureA(Family.Pr, measured, New Measured(1.0, 0.6))
        Console.WriteLine("near limit: " & near.Warnings(0))

        Try
            CubicEos.PureA(Family.Pr, methane, -1.0)
        Catch e As CubicEosException
            Console.WriteLine("error kind: " & e.Kind.ToString() & ", field: " & e.Field)
        End Try
    End Sub
End Module
