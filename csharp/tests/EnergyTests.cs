using System.Globalization;
using RiceMath.CubicEos;

namespace RiceMath.CubicEos.Tests;

/// <summary>Replays the reference data of the PH and PS flash, the critical point and the phase envelope, read in place.</summary>
internal static class EnergyTests
{
    private const double Eps64 = 2.220446049250313e-16;

    private static double Num(string text) => double.Parse(text, CultureInfo.InvariantCulture);

    private static double[] List(string text, char separator = ',') => text == "-" ? Array.Empty<double>() : text.Split(separator).Select(Num).ToArray();

    private static IEnumerable<string[]> Rows(string root, string name) =>
        File.ReadLines(Path.Combine(root, "tests", "data", name)).Where(l => !l.StartsWith('#')).Select(l => l.Split('\t'));

    private static (Mixture<double> Mixture, double[] Z) Case(string root, double code, double family)
    {
        Dictionary<string, double[]> fields = new();
        foreach (string[] f in File.ReadLines(Path.Combine(root, "tests", "fixtures", "cases.tsv")).Where(l => !l.StartsWith('#')).Skip(1).Select(l => l.Split('\t')))
        {
            if (Num(f[0]) == code)
            {
                fields[f[1]] = List(f[2]);
            }
        }

        Component<double>[] comps = fields["tc"].Select((tc, i) => new Component<double>(tc, fields["pc"][i], fields["omega"][i])).ToArray();
        double[]? kij = fields["kij"].Length == 0 ? null : fields["kij"];
        return (new Mixture<double>((Family)(int)family, comps, kij), fields["x"]);
    }

    private static void Close(double got, double want, double relative, double absolute, string what) =>
        Program.Check(Math.Abs(got - want) <= absolute + relative * Math.Abs(want), what + ": " + got.ToString("R", CultureInfo.InvariantCulture) + " differs from " + want.ToString("R", CultureInfo.InvariantCulture));

    internal static void Run(string root)
    {
        // Given envelope rows, when sizing their buffers, then both required lengths agree.
        foreach (string[] f in Rows(root, "envelope.tsv").Skip(1))
        {
            (Mixture<double> mix, double[] z) = Case(root, 2, Num(f[1]));
            var lengths = CubicEos.PhaseEnvelopeSize((nuint)z.Length, 8);
            Program.Check(lengths.Points == 4 * 8 && lengths.Incipient == (nuint)z.Length * 8, "envelope size replay");
        }
        Program.Assert<CubicEosException>(() => CubicEos.PhaseEnvelopeSize(0, 8));
        Program.Assert<CubicEosException>(() => CubicEos.PhaseEnvelopeSize(2, 0));
        Program.Assert<CubicEosException>(() => CubicEos.PhaseEnvelopeSize(2, nuint.MaxValue));
        Flash(root);
        Critical(root);
        Envelope(root);
        Invalid(root);
    }

    private static void Flash(string root)
    {
        int count = 0;
        foreach (string[] f in Rows(root, "flash_energy.tsv").Skip(1))
        {
            (Mixture<double> mix, double[] z) = Case(root, Num(f[2]), Num(f[1]));
            int n = z.Length;
            double[] coef = Enumerable.Range(0, n).SelectMany(i => new[] { 30.0 + 5.0 * i, 0.01, 0.00001 }).ToArray();
            double[] reference = Enumerable.Range(0, n).SelectMany(i => new[] { 300.0, 1e5, 100.0 * i, (double)i }).ToArray();
            double t = Num(f[4]);
            EnergyFlashResult r = f[0] == "ps_flash"
                ? CubicEos.PsFlash(mix, z, coef, reference, Num(f[5]), Num(f[6]), 0.95 * t, 1.05 * t)
                : CubicEos.PhFlash(mix, z, coef, reference, Num(f[5]), Num(f[6]), 0.95 * t, 1.05 * t);
            Close(r.T, t, 2e-8, 1e-8, f[0] + " T");
            Close(r.Flash.V, Num(f[8]), 2e-8, 1e-8, f[0] + " v");
            Close(r.Flash.ZLiquid, Num(f[9]), 2e-8, 1e-8, f[0] + " zl");
            Close(r.Flash.ZVapor, Num(f[10]), 2e-8, 1e-8, f[0] + " zv");
            double[] x = List(f[11], '~');
            double[] y = List(f[12], '~');
            for (int i = 0; i < n; i++)
            {
                Close(r.X[i], x[i], 2e-8, 1e-8, f[0] + " x");
                Close(r.Y[i], y[i], 2e-8, 1e-8, f[0] + " y");
            }

            count++;
        }

        Program.Check(count == 64, "flash rows: " + count);
    }

    private static void Critical(string root)
    {
        int count = 0;
        foreach (string[] f in Rows(root, "critical_replay.tsv").Skip(1).Where(f => f[0] is "critical_point" or "critical_point_from" || (f[0] == "full_phase_envelope" && f[1] == "2" && f[2] == "2")))
        {
            (Mixture<double> mix, double[] z) = Case(root, Num(f[2]), Num(f[1]));
            double[] want = { Num(f[3]), Num(f[4]), Num(f[5]) };
            CriticalValues c = f[0] switch
            {
                "critical_point" => CubicEos.CriticalPoint(mix, z),
                "critical_point_from" => CubicEos.CriticalPointFrom(mix, z, want[0] * 1.01, want[2] * 1.01),
                _ => CubicEos.FullPhaseEnvelope(mix, z, 250.0, 1.0 / 32.0, 400).Critical,
            };
            Close(c.T, want[0], 1e-5, 0, f[0] + " T");
            Close(c.P, want[1], 1e-5, 0, f[0] + " P");
            Close(c.V, want[2], 1e-5, 0, f[0] + " V");
            count++;
        }

        Program.Check(count == 13, "critical rows: " + count);
    }

    private static void Envelope(string root)
    {
        (Mixture<double> mix, double[] z) = Case(root, 2, 1);
        int groups = 0;
        foreach (var group in Rows(root, "envelope.tsv").Skip(1).Where(f => f[0].StartsWith("phase_envelope", StringComparison.Ordinal) && f[4] == "64")
            .GroupBy(f => (f[0], f[1], f[3])))
        {
            (Mixture<double> m, _) = Case(root, 2, Num(group.Key.Item2));
            PhaseEnvelopeResult r = group.Key.Item1 == "phase_envelope"
                ? CubicEos.PhaseEnvelope(m, z, 180.0, 8)
                : CubicEos.PhaseEnvelopeWithOptions(m, z, 180.0, group.Key.Item3 == "0" ? EnvelopeBranch.Bubble : EnvelopeBranch.Dew, 1.0 / 32.0, 8);
            Program.Check(r.Points.Length == 8, "envelope points: " + r.Points.Length);
            foreach (string[] f in group)
            {
                int i = int.Parse(f[5], CultureInfo.InvariantCulture);
                double[] actual = new[] { r.Points[i].T, r.Points[i].P }.Concat(r.Incipient[(i * z.Length)..((i + 1) * z.Length)]).ToArray();
                foreach (int column in new[] { 7, 8 })
                {
                    double[] want = List(f[column]);
                    for (int k = 0; k < want.Length; k++)
                    {
                        Close(actual[k], want[k], 32768.0 * Eps64, 0, string.Join(" ", f[..6]));
                    }
                }
            }

            groups++;
        }

        Program.Check(groups == 9, "envelope groups: " + groups);
    }

    private static void Invalid(string root)
    {
        (Mixture<double> mix, double[] z) = Case(root, 2, 2);
        double[] coef = { 30.0, 0.01, 0.00001, 35.0, 0.01, 0.00001 };
        double[] reference = { 300.0, 1e5, 0.0, 0.0, 300.0, 1e5, 100.0, 1.0 };
        CubicEosException a = Program.Assert<CubicEosException>(() => CubicEos.PhFlash(mix, z, coef, reference, 2e6, -4000.0, 400.0, 250.0));
        Program.Check(a.Kind == ErrorKind.InvalidInput, "ph_flash kind " + a.Kind);
        CubicEosException b = Program.Assert<CubicEosException>(() => CubicEos.PsFlash(mix, z, coef, reference, -1.0, 0.0, 250.0, 400.0));
        Program.Check(b.Kind == ErrorKind.InvalidInput, "ps_flash kind " + b.Kind);
        Program.Assert<CubicEosException>(() => CubicEos.CriticalPoint(mix, new[] { 1.0 }));
        Program.Assert<CubicEosException>(() => CubicEos.CriticalPointFrom(mix, z, -1.0, 1e-4));
        Program.Assert<CubicEosException>(() => CubicEos.PhaseEnvelope(mix, z, 180.0, 0));
        Program.Assert<CubicEosException>(() => CubicEos.PhaseEnvelopeWithOptions(mix, z, 180.0, EnvelopeBranch.Dew, 0.0, 8));
        Program.Assert<CubicEosException>(() => CubicEos.FullPhaseEnvelope(mix, z, 250.0, 2.0, 400));
        Program.Check(CubicEos.OmegaA(Family.Pr) > 0.0, "the process must go on after an error");
    }
}
