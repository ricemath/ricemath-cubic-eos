using System.Reflection;
using System.Runtime.InteropServices;
using System.Text;
namespace RiceMath.CubicEos;

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeMixture
{
    public void* Comps;
    public nuint CompsLen;
    public void* Kij;
    public nuint KijLen;
    public int Family;
}
[StructLayout(LayoutKind.Sequential)]
internal struct NativeRoots<T>
    where T : unmanaged
{
    public nuint Count;
    public T Z0;
    public T Z1;
    public T Z2;
}
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}
internal static unsafe partial class Native
{
    internal const string LibraryName = "ricemath_cubic_eos_capi";
    internal const string EnvironmentVariable = "RICEMATH_CUBIC_EOS_LIB";
    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }
    internal static nuint Size(int value)
    {
        return value < 0 ? nuint.MaxValue : (nuint)value;
    }
    internal static string Text(byte* start, int max)
    {
        int length = 0;
        while (length < max && start[length] != 0)
        {
            length++;
        }
        return Encoding.UTF8.GetString(start, length);
    }
    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return LibraryName + ".dll";
        }
        if (OperatingSystem.IsMacOS())
        {
            return "lib" + LibraryName + ".dylib";
        }
        return "lib" + LibraryName + ".so";
    }
    internal static string PlatformId()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        return os + "-" + arch;
    }
    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != LibraryName)
        {
            return IntPtr.Zero;
        }
        string? fromVariable = Environment.GetEnvironmentVariable(EnvironmentVariable);
        if (!string.IsNullOrEmpty(fromVariable))
        {
            if (NativeLibrary.TryLoad(fromVariable, out IntPtr handle))
            {
                return handle;
            }
            throw new DllNotFoundException(
                $"The file named by the environment variable {EnvironmentVariable} cannot be loaded: {fromVariable}. "
                + $"Set it to the full path of {FileName()}.");
        }
        string packaged = Path.Combine(
            AppContext.BaseDirectory, "runtimes", PlatformId(), "native", FileName());
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out IntPtr packagedHandle))
        {
            return packagedHandle;
        }
        if (NativeLibrary.TryLoad(FileName(), assembly, searchPath, out IntPtr systemHandle))
        {
            return systemHandle;
        }
        throw new DllNotFoundException(
            $"The cubic EOS library was not found. Set the environment variable {EnvironmentVariable} "
            + $"to the full path of {FileName()}, or put that file where the system finds libraries.");
    }
}
