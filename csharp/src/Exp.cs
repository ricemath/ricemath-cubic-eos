namespace RiceMath.CubicEos;
internal static unsafe partial class Native
{
    [System.Runtime.InteropServices.DllImport(LibraryName, EntryPoint = "rm_cubiceos_alpha_derivs_propagate")]
    internal static extern int Exp(int form, double f1, double f2, double f3, double* v, double* s, double* c, double* ov, double* os, double* og, int* note, NativeErrorDetail* d);
}
