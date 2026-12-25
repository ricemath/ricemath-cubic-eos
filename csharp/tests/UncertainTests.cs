using System.Globalization;
using RiceMath.CubicEos;

namespace RiceMath.CubicEos.Tests;

/// <summary>Tests of the overloads that take measured numbers.</summary>
internal static class UncertainTests
{
    private static double[] Parse(string text)
    {
        return text.Split(',').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();
    }

    /// <summary>Plain calls with double and float arguments compile without a cast and keep their result.</summary>
    internal static void PlainCalls()
    {
        Component<double> c = new(190.56, 4.599e6, 0.0115);
        Component<float> f = new(190.56f, 4.599e6f, 0.0115f);
        double a = CubicEos.PureA(Family.Pr, c, 150.0);
        float b = CubicEos.PureA(Family.Pr, f, 150.0f);
        double z = CubicEos.ZPhase(Family.Pr, 0.2, 0.03, Phase.Vapor);
        float zf = CubicEos.ZPhase(Family.Pr, 0.2f, 0.03f, Phase.Vapor);
        double m = CubicEos.MFactor(Family.Srk, 0.0115);
        float mf = CubicEos.MFactor(Family.Srk, 0.0115f);
        Program.Check(a > 0.0 && b > 0.0f && z > 0.0 && zf > 0.0f && m > 0.0 && mf > 0.0f, "plain results");
        Program.Check(Math.Abs(a - b) <= 1e-4 * a, "float and double agree");
        UncertainResult u = CubicEos.PureA(Family.Pr, new Component<Measured>(Measured.Exact(190.56), Measured.Exact(4.599e6), Measured.Exact(0.0115)), Measured.Exact(150.0));
        Program.Check(BitConverter.DoubleToInt64Bits(u.Value) == BitConverter.DoubleToInt64Bits(a), "uncertain value has the bits of the plain value");
        Program.Check(u.StdDev == 0.0 && u.Warnings.Length == 0, "exact inputs give std_dev 0");
    }

    /// <summary>Errors, warnings and the check of std_dev.</summary>
    internal static void Behavior()
    {
        Component<Measured> c = new(Measured.Exact(190.56), Measured.Exact(4.599e6), Measured.Exact(0.0115));
        foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            CubicEosException e = Program.Assert<CubicEosException>(() => CubicEos.PureA(Family.Pr, c, new Measured(150.0, bad)));
            Program.Check(e.Kind == ErrorKind.BadStdDev && e.Message.Contains("std_dev"), "bad std_dev: " + e.Message);
        }

        UncertainResult near = CubicEos.PureA(Family.Pr, c, new Measured(1.0, 0.6));
        Program.Check(near.Warnings.Length == 1 && near.Warnings[0].Contains("near_limit"), "near_limit warning");
        Program.Check(near.ToString().Contains("near_limit"), "ToString shows the warning");
        UncertainResult plain = CubicEos.PureA(Family.Pr, c, new Measured(150.0, 0.5));
        Program.Check(plain.Warnings.Length == 0 && plain.StdDev > 0.0 && plain.IsAvailable, "normal call");
        Program.Check(plain.Gradient.Length == 4, "gradient has one entry for each input");
        CubicEosException range = Program.Assert<CubicEosException>(() => CubicEos.PureA(Family.Pr, c, new Measured(-1.0, 0.1)));
        Program.Check(range.Kind == ErrorKind.InvalidInput, "nominal value outside the range is an error");
        double[] v = { 150.0, 150.0 };
        CubicEosException shape = Program.Assert<CubicEosException>(() => CubicEos.PureAPropagate(Family.Pr, v, v));
        Program.Check(shape.Kind == ErrorKind.InvalidInput, "wrong length of value");
        CubicEosException corr = Program.Assert<CubicEosException>(() => CubicEos.ZPhasePropagate(Family.Pr, Phase.Vapor, new[] { 0.2, 0.03 }, new[] { 0.0, 0.0 }, new[] { 1.0 }));
        Program.Check(corr.Kind == ErrorKind.BadCorrelation, "wrong size of correlation");
    }

    /// <summary>Replays the reference table with the overloads.</summary>
    internal static void Replay(string path)
    {
        int rows = 0;
        foreach (string line in File.ReadLines(path))
        {
            string[] c = line.Split('\t');
            if (c.Length < 8 || c[0] == "function")
            {
                continue;
            }

            Family family = (Family)int.Parse(c[1], CultureInfo.InvariantCulture);
            string[] formText = c[2].Split(':');
            int form = formText[0] switch { "twu" => 1, "mc" => 2, _ => 0 };
            double[] p = formText.Length > 1 ? Parse(formText[1]) : new[] { 0.0, 0.0, 0.0 };
            Phase phase = (Phase)(c[3] == "-" ? 0 : int.Parse(c[3], CultureInfo.InvariantCulture));
            double[] x = Parse(c[4]);
            Measured[] m = x.Select(Measured.Exact).ToArray();
            Component<Measured> comp = m.Length >= 3 ? new Component<Measured>(m[0], m[1], m[2]) : default;
            Component<double> plainComp = x.Length >= 3 ? new Component<double>(x[0], x[1], x[2]) : default;
            UncertainResult[] u;
            double[] plainValues;
            switch (c[0])
            {
                case "pure_b": u = new[] { CubicEos.PureB(family, comp) }; plainValues = new[] { CubicEos.PureB(family, plainComp) }; break;
                case "alpha_derivs":
                    u = CubicEos.AlphaDerivs(form, p[0], p[1], p[2], m[0], m[1]);
                    Derivatives<double> d = CubicEos.AlphaDerivs(form, p[0], p[1], p[2], x[0], x[1]);
                    plainValues = new[] { d.Value, d.D1, d.D2 };
                    break;
                case "pure_a_derivs":
                    u = CubicEos.PureADerivs(family, form, p[0], p[1], p[2], comp, m[3]);
                    Derivatives<double> e = CubicEos.PureADerivs(family, form, p[0], p[1], p[2], plainComp, x[3]);
                    plainValues = new[] { e.Value, e.D1, e.D2 };
                    break;
                case "pressure_alpha": u = new[] { CubicEos.PressureAlpha(family, form, p[0], p[1], p[2], comp, m[3], m[4]) }; plainValues = new[] { CubicEos.PressureAlpha(family, form, p[0], p[1], p[2], plainComp, x[3], x[4]) }; break;
                case "z_alpha": u = new[] { CubicEos.ZAlpha(family, form, p[0], p[1], p[2], comp, m[3], m[4], phase) }; plainValues = new[] { CubicEos.ZAlpha(family, form, p[0], p[1], p[2], plainComp, x[3], x[4], phase) }; break;
                case "ln_phi_alpha":
                    u = CubicEos.LnPhiAlpha(family, form, p[0], p[1], p[2], comp, m[3], m[4], phase);
                    plainValues = new[] { CubicEos.LnPhiAlpha(family, form, p[0], p[1], p[2], plainComp, x[3], x[4], phase) };
                    break;
                case "ln_phi_shift": u = new[] { CubicEos.LnPhiShift(m[0], m[1], m[2]) }; plainValues = new[] { CubicEos.LnPhiShift(x[0], x[1], x[2]) }; break;
                case "wilson_k": u = new[] { CubicEos.WilsonK(comp, m[3], m[4]) }; plainValues = new[] { CubicEos.WilsonK(plainComp, x[3], x[4]) }; break;
                case "wilson_ln_k": u = new[] { CubicEos.WilsonLnK(comp, m[3], m[4]) }; plainValues = new[] { CubicEos.WilsonLnK(plainComp, x[3], x[4]) }; break;
                case "wilson_pressure": u = new[] { CubicEos.WilsonPressure(comp, m[3]) }; plainValues = new[] { CubicEos.WilsonPressure(plainComp, x[3]) }; break;
                case "z_roots":
                    u = CubicEos.ZRoots(family, m[0], m[1]);
                    Roots<double> r = CubicEos.ZRoots(family, x[0], x[1]);
                    plainValues = new[] { r.Z0, r.Z1, r.Z2 };
                    break;
                case "z_phase": u = new[] { CubicEos.ZPhase(family, m[0], m[1], phase) }; plainValues = new[] { CubicEos.ZPhase(family, x[0], x[1], phase) }; break;
                case "saturation_pressure": u = new[] { CubicEos.SaturationPressure(family, comp, m[3]) }; plainValues = new[] { CubicEos.SaturationPressure(family, plainComp, x[3]) }; break;
                case "saturation_z": u = CubicEos.SaturationZ(family, comp, m[3]); plainValues = new[] { CubicEos.SaturationZ(family, plainComp, x[3]) }; break;
                case "saturation_temperature": u = new[] { CubicEos.SaturationTemperature(family, comp, m[3]) }; plainValues = new[] { CubicEos.SaturationTemperature(family, plainComp, x[3]) }; break;
                default: throw new InvalidOperationException("unknown function " + c[0]);
            }

            int index = c[5] switch { "d1" => 1, "d2" => 2, "z_v" => 1, "z" when c[0] == "ln_phi_alpha" => 1, "z" when c[0] == "z_roots" => (int)phase, _ => 0 };
            UncertainResult got = u[index];
            double want = double.Parse(c[6], CultureInfo.InvariantCulture);
            double[] grad = Parse(c[7]);
            Program.Check(got.Value != 0.0 || want == 0.0, c[0] + ": value");
            Program.Check(Math.Abs(got.Value - want) <= 1e-9 * Math.Abs(want) + 1e-300, c[0] + " " + c[4] + ": value " + got.Value + " differs from " + want);
            Program.Check(got.StdDev == 0.0, c[0] + ": exact inputs give std_dev 0");
            if (index < plainValues.Length && !(c[0] == "saturation_z" && index == 1))
            {
                Program.Check(BitConverter.DoubleToInt64Bits(got.Value) == BitConverter.DoubleToInt64Bits(plainValues[index]), c[0] + ": bits of the plain value");
            }

            double scale = grad.Max(Math.Abs);
            Program.Check(got.Gradient.Length == grad.Length, c[0] + ": gradient length");
            for (int i = 0; i < grad.Length; i++)
            {
                Program.Check(Math.Abs(got.Gradient[i] - grad[i]) <= 1e-6 * Math.Abs(grad[i]) + 1e-8 * scale, c[0] + " " + c[4] + ": gradient " + i + " " + got.Gradient[i] + " differs from " + grad[i]);
            }

            rows++;
        }

        Program.Check(rows > 100, "rows replayed: " + rows);
    }

    /// <summary>The lines that the uncertain example of csharp/README.md prints.</summary>
    internal static string[] ExampleLines()
    {
        Component<double> methane = new(190.56, 4.599e6, 0.0115);
        Component<Measured> measured = new(new Measured(190.56, 0.05), new Measured(4.599e6, 5.0e3), new Measured(0.0115, 0.002));
        double plain = CubicEos.PureA(Family.Pr, methane, 150.0);
        UncertainResult result = CubicEos.PureA(Family.Pr, measured, new Measured(150.0, 0.5));
        UncertainResult near = CubicEos.PureA(Family.Pr, measured, new Measured(1.0, 0.6));
        return new[]
        {
            "plain a: " + plain.ToString("G6", CultureInfo.InvariantCulture),
            "measured a: " + result.Value.ToString("G6", CultureInfo.InvariantCulture) + " +/- " + result.StdDev.ToString("G2", CultureInfo.InvariantCulture),
            "near limit: " + near.Warnings[0],
        };
    }

    /// <summary>The page shows the output of the uncertain example.</summary>
    internal static void Readme(string path)
    {
        string page = File.ReadAllText(path);
        foreach (string line in ExampleLines())
        {
            Program.Check(page.Contains(line + "\n"), "csharp/README.md lacks the output line: " + line);
        }

        Program.Check(page.Contains("Plain calls do not change."), "the page says that plain calls do not change");
    }
}
