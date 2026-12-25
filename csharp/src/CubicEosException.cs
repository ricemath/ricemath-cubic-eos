using System.Runtime.InteropServices;
namespace RiceMath.CubicEos;
/// <summary>Thrown when the library rejects a call. It names the error kind and the detail fields.</summary>
public sealed class CubicEosException : Exception
{
    private CubicEosException(
        string message,
        ErrorKind kind,
        int? position,
        string field,
        string reason,
        ulong? expected,
        ulong? found,
        ulong? index,
        double? expectedValue,
        double? foundValue)
        : base(message)
    {
        Kind = kind;
        Position = position;
        Field = field;
        Reason = reason;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }
    /// <summary>The error kind.</summary>
    public ErrorKind Kind { get; }
    /// <summary>The zero-based position of the argument in the C call, or null.</summary>
    public int? Position { get; }
    /// <summary>The name of the input that the error is about, or an empty string.</summary>
    public string Field { get; }
    /// <summary>A short reason, or an empty string.</summary>
    public string Reason { get; }
    /// <summary>The expected count, when the library sets it.</summary>
    public ulong? Expected { get; }
    /// <summary>The count that was found, when the library sets it.</summary>
    public ulong? Found { get; }
    /// <summary>The index of the bad entry, when the library sets it.</summary>
    public ulong? Index { get; }
    /// <summary>The expected value, when the library sets it.</summary>
    public double? ExpectedValue { get; }
    /// <summary>The value that was found, when the library sets it.</summary>
    public double? FoundValue { get; }
    internal static CubicEosException Make(ErrorKind kind, string field, string reason)
    {
        string message = kind.ToString() + (field.Length > 0 ? " (" + field + ")" : "") + (reason.Length > 0 ? ": " + reason : "");
        return new CubicEosException(message, kind, null, field, reason, null, null, null, null, null);
    }
    internal static unsafe CubicEosException FromStatus(int code, NativeErrorDetail* detail)
    {
        int rawKind = Native.rm_cubiceos_error_kind(code);
        ErrorKind kind = rawKind is >= 1 and <= 9 ? (ErrorKind)rawKind : ErrorKind.UnknownError;
        string kindName = Marshal.PtrToStringUTF8((IntPtr)Native.rm_cubiceos_error_kind_name(code)) ?? kind.ToString();
        int? position = code >= 256 ? (code / 256) - 1 : null;
        string field = Native.Text(detail->Field, 32);
        string reason = Native.Text(detail->Reason, 128);
        uint set = detail->Set;
        string message = kindName;
        if (field.Length > 0)
        {
            message += " (" + field + ")";
        }
        if (reason.Length > 0)
        {
            message += ": " + reason;
        }
        return new CubicEosException(
            message,
            kind,
            position,
            field,
            reason,
            (set & 1) != 0 ? detail->Expected : null,
            (set & 2) != 0 ? detail->Found : null,
            (set & 4) != 0 ? detail->Index : null,
            (set & 8) != 0 ? detail->ExpectedValue : null,
            (set & 16) != 0 ? detail->FoundValue : null);
    }
}
