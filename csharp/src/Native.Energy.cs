using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
namespace RiceMath.CubicEos;
/// <summary>The imports of the f64 PH and PS flash, critical point and phase envelope exports.</summary>
internal static unsafe partial class Native
{
    [LibraryImport(LibraryName)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_cubiceos_phase_envelope_size(nuint n, nuint points, nuint* lengths, void* detail);
    [LibraryImport(LibraryName)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_cubiceos_ph_flash(void* mixture, double* z, nuint zLen, double* coefficients, nuint coefficientsLen, double* reference, nuint referenceLen, double p, double target, double tMin, double tMax, double* x, double* y, nuint xyLen, double* tOut, void* @out, void* detail);
    [LibraryImport(LibraryName)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_cubiceos_ps_flash(void* mixture, double* z, nuint zLen, double* coefficients, nuint coefficientsLen, double* reference, nuint referenceLen, double p, double target, double tMin, double tMax, double* x, double* y, nuint xyLen, double* tOut, void* @out, void* detail);
    [LibraryImport(LibraryName)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_cubiceos_critical_point(void* mixture, double* z, nuint zLen, double* @out, void* detail);
    [LibraryImport(LibraryName)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_cubiceos_critical_point_from(void* mixture, double* z, nuint zLen, double tGuess, double vGuess, double* @out, void* detail);
    [LibraryImport(LibraryName)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_cubiceos_phase_envelope(void* mixture, double* z, nuint zLen, double t, double* points, nuint pointsLen, double* incipient, nuint incipientLen, nuint* sizes, void* detail);
    [LibraryImport(LibraryName)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_cubiceos_phase_envelope_with_options(void* mixture, double* z, nuint zLen, double t, int branch, double step, nuint npoints, double* points, nuint pointsLen, double* incipient, nuint incipientLen, nuint* sizes, void* detail);
    [LibraryImport(LibraryName)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_cubiceos_full_phase_envelope(void* mixture, double* z, nuint zLen, double t, double step, nuint npoints, double* points, nuint pointsLen, double* incipient, nuint incipientLen, nuint* sizes, double* values, void* detail);
}
