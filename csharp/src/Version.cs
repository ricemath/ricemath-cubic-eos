using System.Runtime.InteropServices;

namespace RiceMath.CubicEos;

public static unsafe partial class CubicEos
{
    /// <summary>The gas constant in J/(mol K).</summary>
    public const double GasConstant = 8.31446261815324;

    /// <summary>The largest number of components of a mixture.</summary>
    public const int MaxComponents = 64;

    /// <summary>The version text of the C library.</summary>
    public static string Version()
    {
        return Marshal.PtrToStringUTF8((IntPtr)Native.rm_cubiceos_version()) ?? string.Empty;
    }
}
