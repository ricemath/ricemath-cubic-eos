namespace RiceMath.CubicEos;

/// <summary>The result of a PH or PS flash: the temperature found, the two compositions and the flash.</summary>
public readonly record struct EnergyFlashResult(double T, double[] X, double[] Y, Flash<double> Flash);
/// <summary>The critical temperature (K), pressure (Pa) and volume of one mole of feed (m^3/mol).</summary>
public readonly record struct CriticalValues(double T, double P, double V);
/// <summary>One point of a phase envelope: temperature, pressure and the Z of both phases.</summary>
public readonly record struct EnvelopePoint(double T, double P, double ZLiquid, double ZVapor);
/// <summary>The branch of a phase envelope.</summary>
public enum EnvelopeBranch
{
    Bubble = 0,
    Dew = 1,
}
/// <summary>The points of an envelope, the incipient compositions (n per point) and the indices of the maxima.</summary>
public sealed record PhaseEnvelopeResult(EnvelopePoint[] Points, double[] Incipient, int MaxTemperatureIndex, int MaxPressureIndex);
/// <summary>A joined envelope: the points, the incipient compositions, the critical point and the two maxima.</summary>
public sealed record FullPhaseEnvelopeResult(EnvelopePoint[] Points, double[] Incipient, int CriticalIndex, CriticalValues Critical, EnvelopePoint MaxTemperature, EnvelopePoint MaxPressure);

public static unsafe partial class CubicEos
{
    /// <summary>Returns the required real buffer lengths for points and incipient compositions.</summary>
    public static (nuint Points, nuint Incipient) PhaseEnvelopeSize(nuint n, nuint points)
    {
        nuint* lengths = stackalloc nuint[2];
        NativeErrorDetail detail = default;
        int code = Native.rm_cubiceos_phase_envelope_size(n, points, lengths, &detail);
        if (code != 0)
            throw CubicEosException.FromStatus(code, &detail);
        return (lengths[0], lengths[1]);
    }

    private delegate int MixtureCall(NativeMixture* mixture, NativeErrorDetail* detail);

    // One helper holds the pinning of the mixture, so that each export needs only its own call.
    private static void WithMixture(Mixture<double> mixture, MixtureCall call)
    {
        ArgumentNullException.ThrowIfNull(mixture);
        Component<double> dummyComp = default;
        NativeErrorDetail detail = default;
        int code;
        fixed (Component<double>* comps = mixture.Comps)
        fixed (double* kij = mixture.Kij)
        {
            NativeMixture native = new()
            {
                Comps = comps == null ? &dummyComp : comps,
                CompsLen = (nuint)mixture.Comps.Length,
                Kij = kij,
                KijLen = (nuint)(mixture.Kij?.Length ?? 0),
                Family = (int)mixture.Family,
            };
            code = call(&native, &detail);
        }
        if (code != 0)
            throw CubicEosException.FromStatus(code, &detail);
    }

    private static EnergyFlashResult EnergyFlash(bool entropy, Mixture<double> mixture, double[] z, double[] coefficients, double[] reference, double p, double target, double tMin, double tMax)
    {
        double[] x = new double[z.Length];
        double[] y = new double[z.Length];
        double[] t = new double[1];
        Flash<double>[] flash = new Flash<double>[1];
        WithMixture(mixture, (m, d) =>
        {
            fixed (double* pz = z, pc = coefficients, pr = reference, px = x, py = y, pt = t)
            fixed (Flash<double>* pf = flash)
            {
                return entropy
                    ? Native.rm_cubiceos_ps_flash(m, pz, (nuint)z.Length, pc, (nuint)coefficients.Length, pr, (nuint)reference.Length, p, target, tMin, tMax, px, py, (nuint)z.Length, pt, pf, d)
                    : Native.rm_cubiceos_ph_flash(m, pz, (nuint)z.Length, pc, (nuint)coefficients.Length, pr, (nuint)reference.Length, p, target, tMin, tMax, px, py, (nuint)z.Length, pt, pf, d);
            }
        });
        return new EnergyFlashResult(t[0], x, y, flash[0]);
    }

    /// <summary>Finds the temperature and split at pressure <paramref name="p"/> and molar enthalpy <paramref name="target"/>. <paramref name="coefficients"/> holds n equal rows of Cp coefficients; <paramref name="reference"/> holds t_ref, p_ref, h_ref, s_ref per component.</summary>
    public static EnergyFlashResult PhFlash(Mixture<double> mixture, double[] z, double[] coefficients, double[] reference, double p, double target, double tMin, double tMax)
        => EnergyFlash(false, mixture, z, coefficients, reference, p, target, tMin, tMax);

    /// <summary>Finds the temperature and split at pressure <paramref name="p"/> and molar entropy <paramref name="target"/>. The arguments are those of <see cref="PhFlash"/>.</summary>
    public static EnergyFlashResult PsFlash(Mixture<double> mixture, double[] z, double[] coefficients, double[] reference, double p, double target, double tMin, double tMax)
        => EnergyFlash(true, mixture, z, coefficients, reference, p, target, tMin, tMax);

    /// <summary>Finds the critical temperature, pressure and volume of a mixture.</summary>
    public static CriticalValues CriticalPoint(Mixture<double> mixture, double[] z)
    {
        double[] o = new double[3];
        WithMixture(mixture, (m, d) =>
        {
            fixed (double* pz = z, po = o)
            {
                return Native.rm_cubiceos_critical_point(m, pz, (nuint)z.Length, po, d);
            }
        });
        return new CriticalValues(o[0], o[1], o[2]);
    }

    /// <summary>Finds the critical point from the start values <paramref name="tGuess"/> (K) and <paramref name="vGuess"/> (m^3/mol).</summary>
    public static CriticalValues CriticalPointFrom(Mixture<double> mixture, double[] z, double tGuess, double vGuess)
    {
        double[] o = new double[3];
        WithMixture(mixture, (m, d) =>
        {
            fixed (double* pz = z, po = o)
            {
                return Native.rm_cubiceos_critical_point_from(m, pz, (nuint)z.Length, tGuess, vGuess, po, d);
            }
        });
        return new CriticalValues(o[0], o[1], o[2]);
    }

    private static EnvelopePoint[] Points(double[] raw, int count)
    {
        EnvelopePoint[] points = new EnvelopePoint[count];
        for (int i = 0; i < count; i++)
            points[i] = new EnvelopePoint(raw[4 * i], raw[4 * i + 1], raw[4 * i + 2], raw[4 * i + 3]);
        return points;
    }

    /// <summary>Follows <paramref name="points"/> points of the bubble curve from the start temperature <paramref name="t"/>.</summary>
    public static PhaseEnvelopeResult PhaseEnvelope(Mixture<double> mixture, double[] z, double t, int points)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(points);
        double[] raw = new double[4 * points];
        double[] inc = new double[z.Length * points];
        nuint[] sizes = new nuint[3];
        WithMixture(mixture, (m, d) =>
        {
            fixed (double* pz = z, pp = raw, pi = inc)
            fixed (nuint* ps = sizes)
            {
                return Native.rm_cubiceos_phase_envelope(m, pz, (nuint)z.Length, t, pp, (nuint)raw.Length, pi, (nuint)inc.Length, ps, d);
            }
        });
        return new PhaseEnvelopeResult(Points(raw, (int)sizes[0]), inc[..((int)sizes[0] * z.Length)], (int)sizes[1], (int)sizes[2]);
    }

    /// <summary>Follows part of a bubble or dew curve with a chosen direction, step and number of points.</summary>
    public static PhaseEnvelopeResult PhaseEnvelopeWithOptions(Mixture<double> mixture, double[] z, double t, EnvelopeBranch branch, double step, int points)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(points);
        double[] raw = new double[4 * points];
        double[] inc = new double[z.Length * points];
        nuint[] sizes = new nuint[3];
        WithMixture(mixture, (m, d) =>
        {
            fixed (double* pz = z, pp = raw, pi = inc)
            fixed (nuint* ps = sizes)
            {
                return Native.rm_cubiceos_phase_envelope_with_options(m, pz, (nuint)z.Length, t, (int)branch, step, (nuint)points, pp, (nuint)raw.Length, pi, (nuint)inc.Length, ps, d);
            }
        });
        return new PhaseEnvelopeResult(Points(raw, (int)sizes[0]), inc[..((int)sizes[0] * z.Length)], (int)sizes[1], (int)sizes[2]);
    }

    /// <summary>Follows both branches to the critical point; each branch has at most <paramref name="npoints"/> points.</summary>
    public static FullPhaseEnvelopeResult FullPhaseEnvelope(Mixture<double> mixture, double[] z, double t, double step, int npoints)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(npoints);
        int total = 2 * npoints + 1;
        double[] raw = new double[4 * total];
        double[] inc = new double[z.Length * total];
        nuint[] sizes = new nuint[2];
        double[] v = new double[11];
        WithMixture(mixture, (m, d) =>
        {
            fixed (double* pz = z, pp = raw, pi = inc, pv = v)
            fixed (nuint* ps = sizes)
            {
                return Native.rm_cubiceos_full_phase_envelope(m, pz, (nuint)z.Length, t, step, (nuint)npoints, pp, (nuint)raw.Length, pi, (nuint)inc.Length, ps, pv, d);
            }
        });
        return new FullPhaseEnvelopeResult(
            Points(raw, (int)sizes[0]), inc[..((int)sizes[0] * z.Length)], (int)sizes[1],
            new CriticalValues(v[0], v[1], v[2]), new EnvelopePoint(v[3], v[4], v[5], v[6]), new EnvelopePoint(v[7], v[8], v[9], v[10]));
    }
}
