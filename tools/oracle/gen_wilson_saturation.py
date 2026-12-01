"""Generate Wilson saturation references independently; no crate calls or property tables."""

import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy
from scipy.optimize import brentq

ROOT = pathlib.Path(__file__).resolve().parents[2]
FUNCTIONS = [
    f"wilson_{phase}_{quantity}"
    for quantity in ("pressure", "temperature")
    for phase in ("bubble", "dew")
]


def cases() -> dict:
    """Read only the generated, recalled component inputs."""
    result = {}
    for line in (ROOT / "tests/fixtures/cases.tsv").read_text().splitlines():
        if line.startswith(("#", "case")):
            continue
        key, field, values = line.split("\t")
        result.setdefault(int(key), {})[field] = (
            [float(v) for v in values.split(",")] if values != "-" else []
        )
    return {k: v for k, v in result.items() if v.get("tc") and v.get("x")}


def oracle(case: dict, arg: float, *, dew: bool, temperature: bool) -> mp.mpf:
    """Route O: direct pressure sums and bisection at 60 decimal digits."""
    tc, pc, omega, amounts = ([mp.mpf(v) for v in case[key]] for key in ("tc", "pc", "omega", "x"))
    weights = [v / sum(amounts) for v in amounts]

    def pressure(t: mp.mpf) -> mp.mpf:
        pure = [
            p * mp.exp(mp.mpf("5.373") * (1 + w) * (1 - c / t))
            for c, p, w in zip(tc, pc, omega, strict=True)
        ]
        return (
            1 / sum(x / p for x, p in zip(weights, pure, strict=True))
            if dew
            else sum(x * p for x, p in zip(weights, pure, strict=True))
        )

    if not temperature:
        return pressure(mp.mpf(arg))
    lo, hi = mp.mpf(1), mp.mpf(10000)
    for _ in range(240):
        mid = (lo + hi) / 2
        if pressure(mid) < arg:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def reference_x(case: dict, arg: float, *, dew: bool, temperature: bool) -> float:
    """Route X: numpy pressure and scipy brentq in temperature."""
    tc, pc, omega, weights = (np.array(case[key]) for key in ("tc", "pc", "omega", "x"))
    weights /= weights.sum()

    def pressure(t: float) -> float:
        pure = pc * np.exp(5.373 * (1 + omega) * (1 - tc / t))
        return float(1 / np.dot(weights, 1 / pure) if dew else np.dot(weights, pure))

    return (
        brentq(lambda t: pressure(t) - arg, 50, 10000, xtol=1e-11) if temperature else pressure(arg)
    )


def mirror(case: dict, arg: float, *, dew: bool, temperature: bool, dtype: type) -> float:
    """Numpy scalar float mirror, including bracketed inverse-temperature Newton."""
    tc, pc, omega, amounts = (
        np.array(case[key], dtype=dtype) for key in ("tc", "pc", "omega", "x")
    )
    zero, one, two = dtype(0), dtype(1), dtype(2)
    weights = amounts / sum(amounts, zero)
    b = dtype(5.373) * (one + omega)
    arg = dtype(arg)
    if not temperature:
        pure = pc * np.exp(b * (one - tc / arg))
        result = sum((weights / pure if dew else weights * pure), zero)
        return float(one / result if dew else result)
    sign = -one if dew else one

    def residual(u: float) -> tuple:
        z = np.log(weights) + sign * (np.log(pc) - np.log(arg) + b * (one - tc * u))
        peak = max(z)
        w = np.exp(z - peak)
        s = sum(w, zero)
        return sign * (peak + np.log(s)), sign * sum(w * (-sign * b * tc), zero) / s

    lo, hi = zero, max(one / tc)
    while residual(hi)[0] > zero:
        hi *= two
    u = hi / two
    eps = np.finfo(dtype).eps
    for _ in range(100):
        r, d = residual(u)
        if r > zero:
            lo = u
        else:
            hi = u
        if abs(r) <= eps or hi - lo <= dtype(4) * eps * u:
            return float(one / u)
        nxt = u - r / d
        u = nxt if np.isfinite(nxt) and lo < nxt < hi else lo + (hi - lo) / two
    msg = "float mirror did not converge"
    raise ArithmeticError(msg)


def generate(date: str) -> None:
    """Write both types with measured power-of-two error bounds and error rows."""
    mp.mp.dps = 60
    inputs = list(cases().items())[:6]
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        lines = [
            f"# generator: tools/oracle/gen_wilson_saturation.py 1.0; date {date}",
            (
                f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
                f"numpy {np.__version__}; scipy {scipy.__version__}"
            ),
            "# bound: |y-o| <= k eps |o|; k power of two >= 4x numpy mirror error, >= 16",
            "function\tcase\targ\terror\to\tscale\tk\tx",
        ]
        for function in FUNCTIONS:
            dew, temperature = "dew" in function, "temperature" in function
            rows = []
            for key, case in inputs:
                for arg in [1e4, 1e5, 1e6, 5e6, 1e7] if temperature else [150, 200, 300, 450, 600]:
                    o = float(oracle(case, arg, dew=dew, temperature=temperature))
                    x = reference_x(case, arg, dew=dew, temperature=temperature)
                    assert abs(x - o) <= 1e-9 * abs(o)
                    err = abs(
                        mirror(case, arg, dew=dew, temperature=temperature, dtype=dtype) - o
                    ) / (np.finfo(dtype).eps * abs(o))
                    rows.append((key, arg, o, x, err))
            k = 2 ** math.ceil(math.log2(max(16, 4 * max(row[4] for row in rows))))
            lines.extend(
                f"{function}\t{key}\t{arg}\t-\t{o:.17g}\t{abs(o):.17g}\t{k}\t{x:.17g}"
                for key, arg, o, x, _ in rows
            )
            name = "p" if temperature else "t"
            lines.extend(
                f"{function}\t{inputs[0][0]}\t{arg}\tInvalidInput:{name}\t-\t-\t-\t-"
                for arg in ("0", "-1", "nan", "inf")
            )
            if temperature:
                lines.append(f"{function}\t{inputs[0][0]}\t1e30\tNoValue\t-\t-\t-\t-")
        (ROOT / f"tests/data/wilson_saturation{suffix}.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
