namespace RiceMath.CubicEos;
/// <summary>The cubic equation of state family.</summary>
public enum Family
{
    VanDerWaals = 0,
    Srk = 1,
    Pr = 2,
    Pr78 = 3,
}
/// <summary>The phase that a root of the cubic is taken for.</summary>
public enum Phase
{
    Liquid = 0,
    Vapor = 1,
    Stable = 2,
}
/// <summary>The phase state that a flash reports.</summary>
public enum FlashPhase
{
    Unknown = -1,
    Liquid = 0,
    Vapor = 1,
    TwoPhase = 2,
    Single = 3,
}
/// <summary>The kind of an error of the library.</summary>
public enum ErrorKind
{
    InvalidInput = 1,
    NoValue = 2,
    NoConvergence = 3,
    NullPointer = 4,
    Panic = 5,
    UnknownError = 6,
    BadStdDev = 7,
    BadCorrelation = 8,
    Unavailable = 9,
}
/// <summary>Critical temperature (K), critical pressure (Pa) and acentric factor of a component.</summary>
public readonly record struct Component<T>(T Tc, T Pc, T Omega)
    where T : unmanaged;
/// <summary>A mixture: the family, the components and the optional n by n table of interaction values kij.</summary>
public sealed record Mixture<T>(Family Family, Component<T>[] Comps, T[]? Kij = null)
    where T : unmanaged;
/// <summary>Energy parameter a (Pa m^6/mol^2), covolume b (m^3/mol) and da/dT of a mixture.</summary>
public readonly record struct MixParams<T>(T A, T B, T DaDt)
    where T : unmanaged;
/// <summary>Reduced (dimensionless) a and b.</summary>
public readonly record struct ReducedValues<T>(T A, T B)
    where T : unmanaged;
/// <summary>A value and its first and second derivative.</summary>
public readonly record struct Derivatives<T>(T Value, T D1, T D2)
    where T : unmanaged;
/// <summary>The real roots of the cubic: how many are valid, and the three slots.</summary>
public readonly record struct Roots<T>(int Count, T Z0, T Z1, T Z2)
    where T : unmanaged;
/// <summary>The result of a flash: vapor fraction, the two Z values, the phase state and the step count.</summary>
public readonly record struct Flash<T>(T V, T ZLiquid, T ZVapor, FlashPhase Phase, uint Iterations)
    where T : unmanaged;
