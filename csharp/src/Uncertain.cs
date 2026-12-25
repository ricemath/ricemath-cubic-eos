using System.Globalization;
using System.Runtime.InteropServices;
namespace RiceMath.CubicEos;

/// <summary>A measured number: a value and its standard deviation, in the unit of the value.</summary>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>An input that is exact: its standard deviation is 0.</summary>
    public static Measured Exact(double value)
    {
        return new Measured(value, 0.0);
    }

    /// <summary>Throws the exception of the binding when the standard deviation is negative, infinite or NaN.</summary>
    public void Check()
    {
        if (!(StdDev >= 0.0 && double.IsFinite(StdDev)))
        {
            throw CubicEosException.Make(ErrorKind.BadStdDev, "std_dev", "must be finite and not negative");
        }
    }
}

/// <summary>One output of an uncertain call: value, standard deviation, gradient and warnings.</summary>
public sealed record UncertainResult
{
    private readonly double value;
    private readonly double stdDev;

    internal UncertainResult(double value, double stdDev, double[] gradient, string[] warnings, string reason)
    {
        this.value = value;
        this.stdDev = stdDev;
        Gradient = gradient;
        Warnings = warnings;
        Reason = reason;
    }

    /// <summary>True when the output has a value. False when it jumps across a seam.</summary>
    public bool IsAvailable => Reason.Length == 0;

    /// <summary>The reason why the output is unavailable, or an empty string.</summary>
    public string Reason { get; }

    /// <summary>The value. It has the same bits as the plain call. Throws when the output is unavailable.</summary>
    public double Value => IsAvailable ? value : throw CubicEosException.Make(ErrorKind.Unavailable, "", Reason);

    /// <summary>The standard deviation of the value. Throws when the output is unavailable.</summary>
    public double StdDev => IsAvailable ? stdDev : throw CubicEosException.Make(ErrorKind.Unavailable, "", Reason);

    /// <summary>The partial derivatives of the output with respect to each input, in the plain order.</summary>
    public double[] Gradient { get; }

    /// <summary>Warnings, for example near_limit. Empty when the call is normal.</summary>
    public string[] Warnings { get; }

    /// <inheritdoc />
    public override string ToString()
    {
        if (!IsAvailable)
        {
            return "unavailable: " + Reason;
        }

        string text = value.ToString("R", CultureInfo.InvariantCulture) + " +/- " + stdDev.ToString("R", CultureInfo.InvariantCulture);
        return Warnings.Length == 0 ? text : text + " (warning: " + string.Join("; ", Warnings) + ")";
    }
}

internal static unsafe partial class Native
{
    private static readonly Lazy<nint> Handle = new(() => Resolve(LibraryName, typeof(Native).Assembly, null));

    internal static nint Export(string name)
    {
        return NativeLibrary.GetExport(Handle.Value, name);
    }

    internal static string NoteText(int note)
    {
        nint text = NativeLibrary.GetExport(Handle.Value, "rm_cubiceos_note_text");
        sbyte* start = ((delegate* unmanaged[Cdecl]<int, sbyte*>)text)(note);
        return start == null ? "" : Marshal.PtrToStringUTF8((nint)start) ?? "";
    }
}

public static unsafe partial class CubicEos
{
    private unsafe delegate int Caller(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, double* outGrad, int* note, NativeErrorDetail* detail);

    private static void Split(out double[] value, out double[] stdDev, params Measured[] inputs)
    {
        value = new double[inputs.Length];
        stdDev = new double[inputs.Length];
        for (int i = 0; i < inputs.Length; i++)
        {
            inputs[i].Check();
            value[i] = inputs[i].Value;
            stdDev[i] = inputs[i].StdDev;
        }
    }

    private static UncertainResult Only(UncertainResult[] all)
    {
        return all[0];
    }

    private static UncertainResult[] Propagate(string[] inputs, string[] outputs, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, Caller call)
    {
        int n = inputs.Length;
        int m = outputs.Length;
        if (value.Length != n || stdDev.Length != n)
        {
            throw CubicEosException.Make(ErrorKind.InvalidInput, "value", "needs " + n + " values and " + n + " standard deviations");
        }

        if (corr.Length != 0 && corr.Length != n * n)
        {
            throw CubicEosException.Make(ErrorKind.BadCorrelation, "corr", "needs " + (n * n) + " entries, row by row");
        }

        double[] ov = new double[m];
        double[] os = new double[m];
        double[] og = new double[m * n];
        double[] pvArr = value.ToArray();
        double[] psArr = stdDev.ToArray();
        double[] pcArr = corr.Length == 0 ? new double[1] : corr.ToArray();
        int[] noteBuf = new int[1];
        NativeErrorDetail detail = default;
        int code;
        fixed (double* pv = pvArr)
        fixed (double* ps = psArr)
        fixed (double* pc = pcArr)
        fixed (double* pov = ov)
        fixed (double* pos = os)
        fixed (double* pog = og)
        fixed (int* pn = noteBuf)
        {
            code = call(pv, ps, corr.Length == 0 ? null : pc, pov, pos, pog, pn, &detail);
        }

        int note = noteBuf[0];
        if (code != 0)
        {
            throw CubicEosException.FromStatus(code, &detail);
        }

        string[] warnings = Array.Empty<string>();
        string reason = "";
        int kind = note & 255;
        if (kind == 1)
        {
            int at = (note >> 8) - 1;
            warnings = [Native.NoteText(note) + (at >= 0 && at < n ? " (input " + inputs[at] + ")" : "")];
        }

        var results = new UncertainResult[m];
        for (int j = 0; j < m; j++)
        {
            bool missing = double.IsNaN(ov[j]);
            if (missing)
            {
                reason = Native.NoteText(note);
                if (reason.Length == 0)
                {
                    reason = "the output is not available";
                }
            }

            results[j] = new UncertainResult(ov[j], os[j], og.AsSpan(j * n, n).ToArray(), missing ? Array.Empty<string>() : warnings, missing ? reason : "");
        }

        return results;
    }
}
