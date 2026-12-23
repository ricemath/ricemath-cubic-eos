using System.Globalization;
using RiceMath.CubicEos;

namespace RiceMath.CubicEos.Tests;

/// <summary>Replays the result lines that the repository writes for every fixture row.</summary>
internal static class Replay
{
    private const double Eps64 = 2.220446049250313e-16;
    private const double Eps32 = 1.1920928955078125e-7;

    internal static void Run(string path)
    {
        int checkedRows = 0;
        foreach (string line in File.ReadLines(path))
        {
            string[] f = line.Split('\t');
            if (f.Length < 8 || f[0] != "R")
            {
                continue;
            }

            bool is32 = f[1] == "f32";
            int function = int.Parse(f[2], CultureInfo.InvariantCulture);
            double[] a = Decode(f[4], is32);
            double[] want = Decode(f[5], is32);
            int status = int.Parse(f[6], CultureInfo.InvariantCulture);
            double[]? got;
            bool threw = false;
            try
            {
                got = is32 ? Call32(function, a) : Call64(function, a);
            }
            catch (CubicEosException e)
            {
                got = null;
                threw = true;
                Program.Check(status != 0 && (int)e.Kind == (status & 255), f[3] + ": unexpected error " + e.Message);
            }

            if (got == null && !threw)
            {
                continue;
            }

            if (status != 0)
            {
                Program.Check(threw, f[3] + ": expected an error");
                checkedRows++;
                continue;
            }

            Program.Check(got != null && got.Length == want.Length, f[3] + ": result length");
            for (int i = 0; i < want.Length; i++)
            {
                double eps = is32 ? Eps32 : Eps64;
                double tolerance = 64.0 * eps * Math.Abs(want[i]);
                Program.Check(Math.Abs(got![i] - want[i]) <= tolerance, f[3] + ": " + got[i].ToString("R", CultureInfo.InvariantCulture)
                    + " differs from " + want[i].ToString("R", CultureInfo.InvariantCulture));
            }

            checkedRows++;
        }

        Program.Check(checkedRows > 1000, "too few fixture rows replayed: " + checkedRows);
    }

    private static double[] Decode(string text, bool is32)
    {
        if (text == "-")
        {
            return Array.Empty<double>();
        }

        // The fixture rows hold the bits of an f64 value for both forms.
        return text.Split(',').Select(h => BitConverter.UInt64BitsToDouble(Convert.ToUInt64(h, 16))).ToArray();
    }

    private static Mixture<double> Mix(double[] a, ref int i, out double[] x)
    {
        Family family = (Family)(int)a[i++];
        int n = (int)a[i++];
        Component<double>[] comps = new Component<double>[n];
        for (int k = 0; k < n; k++)
        {
            comps[k] = new Component<double>(a[i], a[i + 1], a[i + 2]);
            i += 3;
        }

        int kc = (int)a[i++];
        double[]? kij = kc == 0 ? null : a[i..(i + kc)];
        i += kc;
        x = a[i..(i + n)];
        i += n;
        return new Mixture<double>(family, comps, kij);
    }

    private static double[]? Call64(int function, double[] a)
    {
        Family family = a.Length > 0 ? (Family)(int)a[0] : Family.VanDerWaals;
        int i = 0;
        switch (function)
        {
            case 0:
                return new[] { CubicEos.OmegaA(family) };
            case 1:
                return new[] { CubicEos.OmegaB(family) };
            case 2:
                return new[] { CubicEos.MFactor(family, a[1]) };
            case 3:
                return new[] { CubicEos.Alpha(family, a[1], a[2]) };
            case 4:
                return new[] { CubicEos.PureA(family, new Component<double>(a[1], a[2], a[3]), a[4]) };
            case 5:
                return new[] { CubicEos.PureDaDt(family, new Component<double>(a[1], a[2], a[3]), a[4]) };
            case 6:
                return new[] { CubicEos.PureB(family, new Component<double>(a[1], a[2], a[3])) };
            case 7:
                {
                    Mixture<double> m = Mix(a, ref i, out double[] x);
                    MixParams<double> p = CubicEos.MixtureParams(m, x, a[i]);
                    return new[] { p.A, p.B, p.DaDt };
                }

            case 9:
                {
                    int n = (int)a[0];
                    return new[] { CubicEos.RachfordRice(a[1..(1 + n)], a[(1 + n)..(1 + (2 * n))]) };
                }

            case 10:
                {
                    int n = (int)a[0];
                    PhaseCompositionsResult<double> r = CubicEos.PhaseCompositions(
                        a[1..(1 + n)], a[(1 + n)..(1 + (2 * n))], a[1 + (2 * n)]);
                    return r.X.Concat(r.Y).ToArray();
                }

            case 11:
            case 12:
            case 13:
                {
                    Mixture<double> m = Mix(a, ref i, out double[] x);
                    double t = a[i];
                    double p = a[i + 1];
                    double z = a[i + 2];
                    return new[]
                    {
                    function == 11 ? CubicEos.ResidualEnthalpy(m, x, t, p, z)
                    : function == 12 ? CubicEos.ResidualEntropy(m, x, t, p, z)
                    : CubicEos.ResidualGibbs(m, x, t, p, z),
                };
                }

            case 14:
                {
                    Roots<double> r = CubicEos.ZRoots(family, a[1], a[2]);
                    return new[] { r.Count, r.Z0, r.Z1, r.Z2 }.Select((v, k) => k > r.Count ? 0.0 : v).ToArray();
                }

            case 15:
                return new[] { CubicEos.ZPhase(family, a[1], a[2], (Phase)(int)a[3]) };
            case 16:
                {
                    Mixture<double> m = Mix(a, ref i, out double[] x);
                    return new[] { CubicEos.Pressure(m, x, a[i], a[i + 1]) };
                }

            case 17:
                {
                    int n = (int)a[0];
                    return new[] { CubicEos.TranslatedVolume(a[1..(1 + n)], a[(1 + n)..(1 + (2 * n))], a[1 + (2 * n)]) };
                }

            case 18:
                return new[] { CubicEos.LnPhiShift(a[0], a[1], a[2]) };
            case 19:
                return new[] { CubicEos.WilsonK(new Component<double>(a[0], a[1], a[2]), a[3], a[4]) };
            case 20:
                return new[] { CubicEos.WilsonLnK(new Component<double>(a[0], a[1], a[2]), a[3], a[4]) };
            case 21:
                return new[] { CubicEos.WilsonPressure(new Component<double>(a[0], a[1], a[2]), a[3]) };
            case 28:
                {
                    Mixture<double> m = Mix(a, ref i, out double[] x);
                    return CubicEos.LnPhi(m, x, a[i], a[i + 1], a[i + 2]);
                }

            default:
                return null;
        }
    }

    private static double[]? Call32(int function, double[] d)
    {
        float[] a = d.Select(v => (float)v).ToArray();
        Family family = a.Length > 0 ? (Family)(int)a[0] : Family.VanDerWaals;
        switch (function)
        {
            case 0:
                return new[] { (double)CubicEos.OmegaAF32(family) };
            case 1:
                return new[] { (double)CubicEos.OmegaBF32(family) };
            case 2:
                return new[] { (double)CubicEos.MFactor(family, a[1]) };
            case 3:
                return new[] { (double)CubicEos.Alpha(family, a[1], a[2]) };
            case 4:
                return new[] { (double)CubicEos.PureA(family, new Component<float>(a[1], a[2], a[3]), a[4]) };
            case 5:
                return new[] { (double)CubicEos.PureDaDt(family, new Component<float>(a[1], a[2], a[3]), a[4]) };
            case 6:
                return new[] { (double)CubicEos.PureB(family, new Component<float>(a[1], a[2], a[3])) };
            case 18:
                return new[] { (double)CubicEos.LnPhiShift(a[0], a[1], a[2]) };
            case 19:
                return new[] { (double)CubicEos.WilsonK(new Component<float>(a[0], a[1], a[2]), a[3], a[4]) };
            case 20:
                return new[] { (double)CubicEos.WilsonLnK(new Component<float>(a[0], a[1], a[2]), a[3], a[4]) };
            case 21:
                return new[] { (double)CubicEos.WilsonPressure(new Component<float>(a[0], a[1], a[2]), a[3]) };
            default:
                return null;
        }
    }
}
