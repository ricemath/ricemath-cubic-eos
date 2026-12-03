"""The Python version of capi/examples/example.c: same calls, same output lines."""

import sys

import ricemath_cubic_eos as eos


def main() -> None:
    """Print the six lines of the C example."""
    comps = (eos.Component(190.564, 4.5992e6, 0.01142), eos.Component(425.125, 3.796e6, 0.201))
    mix = eos.Mixture(eos.Family.PR, comps, ())
    z = [0.4, 0.6]
    sys.stdout.write(f"pure_a {eos.pure_a(eos.Family.PR, comps[0], 250):.15g}\n")
    sys.stdout.write(f"wilson_k {eos.wilson_k(comps[0], 250, 3e6):.15g}\n")
    p = eos.mixture_params(mix, z, 250, [0.0] * 24)
    sys.stdout.write(f"mixture_params {p.a:.15g} {p.b:.15g} {p.da_dt:.15g}\n")
    x, y = [0.0, 0.0], [0.0, 0.0]
    f = eos.pt_flash(mix, z, 250, 3e6, [0.0] * 24, x, y)
    sys.stdout.write(f"pt_flash {f.phase} {f.v:.15g} {f.iterations} {x[0]:.15g} {y[0]:.15g}\n")
    xf, yf = [0.0, 0.0], [0.0, 0.0]
    ff = eos.pt_flash_f32(mix, z, 250, 3e6, [0.0] * 24, xf, yf)
    sys.stdout.write(f"pt_flash_f32 {ff.v:.6g}\n")
    try:
        eos.pure_a(eos.Family.PR, comps[0], -1)
    except eos.CubicEosError as error:
        sys.stdout.write(
            f"pure_a(t=-1) {error.status} {error.kind} {error.kind_name} {error.position}"
            f" {error.name}\n"
        )


main()
