"""Independent high precision continuation with scipy checks; never calls Rust."""

import argparse
import platform
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy
from gen_mix_saturation import mirror, phi, reference
from gen_stability import CASES
from scipy.optimize import root

ROOT = Path(__file__).resolve().parents[2]


def equations(family: int, case: dict, branch: int, q: list, typ: type) -> list:
    """Form fugacity equality and normalization with independent EOS backends."""
    exp = mp.exp if typ is mp.mpf else np.exp
    log = mp.log if typ is mp.mpf else np.log
    n = len(case["x"])
    temp, pressure = exp(q[n]), exp(q[n + 1])
    feed = [typ(v) / sum(typ(v) for v in case["x"]) for v in case["x"]]
    amounts = [v * exp(-u if branch else u) for v, u in zip(feed, q[:n], strict=True)]
    total = sum(amounts)
    other = [v / total for v in amounts]
    x, y = (other, feed) if branch else (feed, other)
    state = family, case, temp, typ
    pl, pv = phi(state, x, pressure, 0), phi(state, y, pressure, 1)
    return [u + v - lp for u, lp, v in zip(q[:n], pl, pv, strict=True)] + [log(total)]


def jacobian(family: int, case: dict, branch: int, q: list) -> list:
    """Differentiate high precision equations, independently of float differences."""
    def equation(*args: object) -> list:
        return equations(family, case, branch, list(args), mp.mpf)
    return mp.jacobian(equation, mp.matrix(q)).tolist()


def point(case: dict, branch: int, q: list, typ: type) -> list:
    """Return T, P and normalized incipient composition for a solved point."""
    exp = mp.exp if typ is mp.mpf else np.exp
    n = len(case["x"])
    feed = [typ(v) / sum(typ(v) for v in case["x"]) for v in case["x"]]
    other = [v * exp(-u if branch else u) for v, u in zip(feed, q[:n], strict=True)]
    return [exp(q[n]), exp(q[n + 1]), *(v / sum(other) for v in other)]


def segment(family: int, case: dict, branch: int, temp: int) -> list:
    """Trace eight points with mpmath Newton; independently correct each with scipy."""
    coarse = mirror((family, case, np.float64(temp), np.float64), dew=bool(branch))
    seed = reference((family, case, mp.mpf(temp), mp.mpf), coarse, dew=bool(branch))
    n = len(case["x"])
    feed = [mp.mpf(v) / sum(mp.mpf(v) for v in case["x"]) for v in case["x"]]
    q = [mp.log(v / f) * (-1 if branch else 1)
         for v, f in zip(seed[1:], feed, strict=True)] + [mp.log(temp), mp.log(seed[0])]
    previous = mp.matrix([0] * n + [1, 0])
    coord = n
    results = []
    for index in range(8):
        if index:
            jac = jacobian(family, case, branch, q)
            augmented = mp.matrix(n + 2)
            for i in range(n + 1):
                for j in range(n + 2):
                    augmented[i, j] = jac[i][j]
            augmented[n + 1, coord] = 1
            tangent = mp.lu_solve(augmented, mp.matrix([0] * (n + 1) + [1]))
            if mp.fdot(tangent, previous) < 0:
                tangent = -tangent
            coord = max(range(n + 2), key=lambda j: abs(tangent[j]))
            tangent /= abs(tangent[coord])
            prediction = [a + b / 32 for a, b in zip(q, tangent, strict=True)]
            target = prediction[coord]
            def square(*args: object, coord: int = coord, target: object = target) -> list:
                return [*equations(family, case, branch, list(args), mp.mpf),
                        mp.mpf(args[coord]) - mp.mpf(target)]
            q = list(mp.findroot(square, prediction, tol=mp.mpf("1e-45")))
            previous = tangent
        target = float(q[coord])
        def square_x(args: np.ndarray, coord: int = coord, target: float = target) -> list:
            return [*equations(family, case, branch, list(args), float), args[coord] - target]
        independent = root(square_x, np.array([float(v) for v in q]), tol=1e-10)
        if max(abs(v) for v in square_x(independent.x)) > 1e-9:
            msg = "scipy residual too large"
            raise ArithmeticError(msg)
        oracle = point(case, branch, q, mp.mpf)
        check = point(case, branch, list(independent.x), float)
        if any(abs(float(o) / x - 1) > 1e-8 for o, x in zip(oracle, check, strict=True)):
            msg = "O and X disagree"
            raise ArithmeticError(msg)
        results.append((oracle, check))
    return results


@mp.workdps(60)
def generate(date: str) -> None:
    """Write reproducible references for both precisions, families and branches."""
    lines = [f"# generator: tools/oracle/gen_envelope.py 1.0; date {date}",
             (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
              f"numpy {np.__version__}; scipy {scipy.__version__}"),
             "# O: 60-digit continuation and Newton; X: scipy EOS and root correction",
             "# k=32768 residual/accumulation budget; bound k eps abs(O); no Rust calls",
             "function\tfamily\tcase\tbranch\tprecision\tindex\tk\toracle\tx"]
    for precision in (64, 32):
        case = CASES[2]
        if precision == 32:
            case = {k: [float(np.float32(v)) for v in vs] for k, vs in case.items()}
        for family in (1, 2, 3):
            for branch in (0, 1):
                for index, (oracle, check) in enumerate(segment(family, case, branch, 180)):
                    for function in ("phase_envelope", "phase_envelope_with_options"):
                        if function == "phase_envelope" and branch:
                            continue
                        fields = [function, str(family), "2", str(branch), str(precision),
                                  str(index), "32768", ",".join(f"{float(v):.17g}" for v in oracle),
                                  ",".join(f"{v:.17g}" for v in check)]
                        lines.append("\t".join(fields))
    (ROOT / "tests/data/envelope.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
