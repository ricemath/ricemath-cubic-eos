// Overloads that take measured numbers. The plain methods in CubicEos.g.cs do not change.
namespace RiceMath.CubicEos;

public static unsafe partial class CubicEos
{
    /// <summary>The propagate form of <c>m_factor_propagate</c>.</summary>
    public static UncertainResult[] MFactorPropagate(Family family, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_m_factor_propagate");
        string[] inputs = { "omega" };
        string[] outputs = { "m" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<int, double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)((int)family, v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult MFactor(Family family, Measured omega)
    {
        Split(out double[] pv, out double[] ps, omega);
        return Only(MFactorPropagate(family, pv, ps));
    }
    /// <summary>The propagate form of <c>alpha_propagate</c>.</summary>
    public static UncertainResult[] AlphaPropagate(Family family, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_alpha_propagate");
        string[] inputs = { "omega", "tr" };
        string[] outputs = { "alpha" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<int, double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)((int)family, v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult Alpha(Family family, Measured omega, Measured tr)
    {
        Split(out double[] pv, out double[] ps, omega, tr);
        return Only(AlphaPropagate(family, pv, ps));
    }
    /// <summary>The propagate form of <c>pure_a_propagate</c>.</summary>
    public static UncertainResult[] PureAPropagate(Family family, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_pure_a_propagate");
        string[] inputs = { "tc", "pc", "omega", "t" };
        string[] outputs = { "a" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<int, double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)((int)family, v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult PureA(Family family, Component<Measured> comp, Measured t)
    {
        Split(out double[] pv, out double[] ps, comp.Tc, comp.Pc, comp.Omega, t);
        return Only(PureAPropagate(family, pv, ps));
    }
    /// <summary>The propagate form of <c>pure_da_dt_propagate</c>.</summary>
    public static UncertainResult[] PureDaDtPropagate(Family family, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_pure_da_dt_propagate");
        string[] inputs = { "tc", "pc", "omega", "t" };
        string[] outputs = { "da_dt" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<int, double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)((int)family, v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult PureDaDt(Family family, Component<Measured> comp, Measured t)
    {
        Split(out double[] pv, out double[] ps, comp.Tc, comp.Pc, comp.Omega, t);
        return Only(PureDaDtPropagate(family, pv, ps));
    }
    /// <summary>The propagate form of <c>pure_b_propagate</c>.</summary>
    public static UncertainResult[] PureBPropagate(Family family, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_pure_b_propagate");
        string[] inputs = { "tc", "pc", "omega" };
        string[] outputs = { "b" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<int, double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)((int)family, v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult PureB(Family family, Component<Measured> comp)
    {
        Split(out double[] pv, out double[] ps, comp.Tc, comp.Pc, comp.Omega);
        return Only(PureBPropagate(family, pv, ps));
    }
    /// <summary>The propagate form of <c>wilson_k_propagate</c>.</summary>
    public static UncertainResult[] WilsonKPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_wilson_k_propagate");
        string[] inputs = { "tc", "pc", "omega", "t", "p" };
        string[] outputs = { "k" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)(v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult WilsonK(Component<Measured> comp, Measured t, Measured p)
    {
        Split(out double[] pv, out double[] ps, comp.Tc, comp.Pc, comp.Omega, t, p);
        return Only(WilsonKPropagate(pv, ps));
    }
    /// <summary>The propagate form of <c>wilson_ln_k_propagate</c>.</summary>
    public static UncertainResult[] WilsonLnKPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_wilson_ln_k_propagate");
        string[] inputs = { "tc", "pc", "omega", "t", "p" };
        string[] outputs = { "ln_k" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)(v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult WilsonLnK(Component<Measured> comp, Measured t, Measured p)
    {
        Split(out double[] pv, out double[] ps, comp.Tc, comp.Pc, comp.Omega, t, p);
        return Only(WilsonLnKPropagate(pv, ps));
    }
    /// <summary>The propagate form of <c>wilson_pressure_propagate</c>.</summary>
    public static UncertainResult[] WilsonPressurePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_wilson_pressure_propagate");
        string[] inputs = { "tc", "pc", "omega", "t" };
        string[] outputs = { "p" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)(v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult WilsonPressure(Component<Measured> comp, Measured t)
    {
        Split(out double[] pv, out double[] ps, comp.Tc, comp.Pc, comp.Omega, t);
        return Only(WilsonPressurePropagate(pv, ps));
    }
    /// <summary>The propagate form of <c>ln_phi_shift_propagate</c>.</summary>
    public static UncertainResult[] LnPhiShiftPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_ln_phi_shift_propagate");
        string[] inputs = { "c", "t", "p" };
        string[] outputs = { "ln_phi_shift" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)(v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult LnPhiShift(Measured c, Measured t, Measured p)
    {
        Split(out double[] pv, out double[] ps, c, t, p);
        return Only(LnPhiShiftPropagate(pv, ps));
    }
    /// <summary>The propagate form of <c>z_roots_propagate</c>.</summary>
    public static UncertainResult[] ZRootsPropagate(Family family, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_z_roots_propagate");
        string[] inputs = { "a", "b" };
        string[] outputs = { "z0", "z1", "z2" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<int, double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)((int)family, v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult[] ZRoots(Family family, Measured a, Measured b)
    {
        Split(out double[] pv, out double[] ps, a, b);
        return ZRootsPropagate(family, pv, ps);
    }
    /// <summary>The propagate form of <c>z_phase_propagate</c>.</summary>
    public static UncertainResult[] ZPhasePropagate(Family family, Phase phase, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_z_phase_propagate");
        string[] inputs = { "a", "b" };
        string[] outputs = { "z" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<int, int, double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)((int)family, (int)phase, v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult ZPhase(Family family, Measured a, Measured b, Phase phase)
    {
        Split(out double[] pv, out double[] ps, a, b);
        return Only(ZPhasePropagate(family, phase, pv, ps));
    }
    /// <summary>The propagate form of <c>alpha_derivs_propagate</c>.</summary>
    public static UncertainResult[] AlphaDerivsPropagate(int form, double f1, double f2, double f3, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_alpha_derivs_propagate");
        string[] inputs = { "tc", "t" };
        string[] outputs = { "value", "d1", "d2" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<int, double, double, double, double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)(form, f1, f2, f3, v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult[] AlphaDerivs(int form, double f1, double f2, double f3, Measured tc, Measured t)
    {
        Split(out double[] pv, out double[] ps, tc, t);
        return AlphaDerivsPropagate(form, f1, f2, f3, pv, ps);
    }
    /// <summary>The propagate form of <c>pure_a_derivs_propagate</c>.</summary>
    public static UncertainResult[] PureADerivsPropagate(Family family, int form, double f1, double f2, double f3, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_pure_a_derivs_propagate");
        string[] inputs = { "tc", "pc", "omega", "t" };
        string[] outputs = { "value", "d1", "d2" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<int, int, double, double, double, double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)((int)family, form, f1, f2, f3, v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult[] PureADerivs(Family family, int form, double f1, double f2, double f3, Component<Measured> comp, Measured t)
    {
        Split(out double[] pv, out double[] ps, comp.Tc, comp.Pc, comp.Omega, t);
        return PureADerivsPropagate(family, form, f1, f2, f3, pv, ps);
    }
    /// <summary>The propagate form of <c>pressure_alpha_propagate</c>.</summary>
    public static UncertainResult[] PressureAlphaPropagate(Family family, int form, double f1, double f2, double f3, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_pressure_alpha_propagate");
        string[] inputs = { "tc", "pc", "omega", "t", "v" };
        string[] outputs = { "p" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<int, int, double, double, double, double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)((int)family, form, f1, f2, f3, v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult PressureAlpha(Family family, int form, double f1, double f2, double f3, Component<Measured> comp, Measured t, Measured v)
    {
        Split(out double[] pv, out double[] ps, comp.Tc, comp.Pc, comp.Omega, t, v);
        return Only(PressureAlphaPropagate(family, form, f1, f2, f3, pv, ps));
    }
    /// <summary>The propagate form of <c>z_alpha_propagate</c>.</summary>
    public static UncertainResult[] ZAlphaPropagate(Family family, int form, double f1, double f2, double f3, Phase phase, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_z_alpha_propagate");
        string[] inputs = { "tc", "pc", "omega", "t", "p" };
        string[] outputs = { "z" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<int, int, double, double, double, int, double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)((int)family, form, f1, f2, f3, (int)phase, v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult ZAlpha(Family family, int form, double f1, double f2, double f3, Component<Measured> comp, Measured t, Measured p, Phase phase)
    {
        Split(out double[] pv, out double[] ps, comp.Tc, comp.Pc, comp.Omega, t, p);
        return Only(ZAlphaPropagate(family, form, f1, f2, f3, phase, pv, ps));
    }
    /// <summary>The propagate form of <c>ln_phi_alpha_propagate</c>.</summary>
    public static UncertainResult[] LnPhiAlphaPropagate(Family family, int form, double f1, double f2, double f3, Phase phase, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_ln_phi_alpha_propagate");
        string[] inputs = { "tc", "pc", "omega", "t", "p" };
        string[] outputs = { "ln_phi", "z" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<int, int, double, double, double, int, double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)((int)family, form, f1, f2, f3, (int)phase, v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult[] LnPhiAlpha(Family family, int form, double f1, double f2, double f3, Component<Measured> comp, Measured t, Measured p, Phase phase)
    {
        Split(out double[] pv, out double[] ps, comp.Tc, comp.Pc, comp.Omega, t, p);
        return LnPhiAlphaPropagate(family, form, f1, f2, f3, phase, pv, ps);
    }
    /// <summary>The propagate form of <c>saturation_pressure_propagate</c>.</summary>
    public static UncertainResult[] SaturationPressurePropagate(Family family, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_saturation_pressure_propagate");
        string[] inputs = { "tc", "pc", "omega", "t" };
        string[] outputs = { "p" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<int, double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)((int)family, v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult SaturationPressure(Family family, Component<Measured> comp, Measured t)
    {
        Split(out double[] pv, out double[] ps, comp.Tc, comp.Pc, comp.Omega, t);
        return Only(SaturationPressurePropagate(family, pv, ps));
    }
    /// <summary>The propagate form of <c>saturation_z_propagate</c>.</summary>
    public static UncertainResult[] SaturationZPropagate(Family family, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_saturation_z_propagate");
        string[] inputs = { "tc", "pc", "omega", "t" };
        string[] outputs = { "z_l", "z_v" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<int, double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)((int)family, v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult[] SaturationZ(Family family, Component<Measured> comp, Measured t)
    {
        Split(out double[] pv, out double[] ps, comp.Tc, comp.Pc, comp.Omega, t);
        return SaturationZPropagate(family, pv, ps);
    }
    /// <summary>The propagate form of <c>saturation_temperature_propagate</c>.</summary>
    public static UncertainResult[] SaturationTemperaturePropagate(Family family, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        nint fn = Native.Export("rm_cubiceos_saturation_temperature_propagate");
        string[] inputs = { "tc", "pc", "omega", "p" };
        string[] outputs = { "t" };
        return Propagate(inputs, outputs, value, stdDev, corr,
            (v, s, k, ov, os, og, note, d) => ((delegate* unmanaged[Cdecl]<int, double*, double*, double*, double*, double*, double*, int*, NativeErrorDetail*, int>)fn)((int)family, v, s, k, ov, os, og, note, d));
    }
    public static UncertainResult SaturationTemperature(Family family, Component<Measured> comp, Measured p)
    {
        Split(out double[] pv, out double[] ps, comp.Tc, comp.Pc, comp.Omega, p);
        return Only(SaturationTemperaturePropagate(family, pv, ps));
    }
}
