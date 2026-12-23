using System.Globalization;
using RiceMath.CubicEos;

var methane = new Component<double>(190.56, 4.599e6, 0.0115);
double z = CubicEos.ZPhase(Family.Pr, 0.2, 0.03, Phase.Vapor);
Console.WriteLine("Z = " + z.ToString("F4", CultureInfo.InvariantCulture));

try
{
    CubicEos.PureA(Family.Pr, methane, -1.0);
}
catch (CubicEosException e)
{
    Console.WriteLine("error kind: " + e.Kind);
}
