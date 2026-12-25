"""Given the reference data, the PH and PS flash, critical point and envelope agree."""

import sys
from pathlib import Path

import pyrmathcubiceos as ce
import pytest

ROOT = Path(__file__).resolve().parents[2]
EPS64 = sys.float_info.epsilon


def _rows(name: str) -> list[list[str]]:
    """Read the data rows of one reference file, in place, without the header."""
    lines = (ROOT / "tests" / "data" / name).read_text(encoding="utf-8").splitlines()
    return [line.split("\t") for line in lines if not line.startswith("#")][1:]


def _case(code: str, family: str) -> tuple[ce.Mixture, list[float]]:
    fields: dict[str, list[float]] = {}
    text = (ROOT / "tests" / "fixtures" / "cases.tsv").read_text(encoding="utf-8")
    for line in text.splitlines():
        if line.startswith("#"):
            continue
        number, field, values = line.split("\t")
        if number == code:
            fields[field] = [] if values == "-" else [float(v) for v in values.split(",")]
    comps = tuple(
        ce.Component(tc, fields["pc"][i], fields["omega"][i]) for i, tc in enumerate(fields["tc"])
    )
    return ce.Mixture(int(family), comps, tuple(fields.get("kij", []))), fields["x"]


def _close(got: float, want: float, relative: float, absolute: float = 0.0) -> None:
    assert abs(got - want) <= absolute + relative * abs(want), (got, want)


def test_given_flash_rows_when_ph_and_ps_flash_run_then_they_agree() -> None:
    """Given the flash rows, when PH and PS flash run, then T, V, Z, x and y agree."""
    count = 0
    for f in _rows("flash_energy.tsv"):
        mix, z = _case(f[2], f[1])
        n = len(z)
        coef = [v for i in range(n) for v in (30.0 + 5.0 * i, 0.01, 0.00001)]
        ref = [v for i in range(n) for v in (300.0, 1e5, 100.0 * i, float(i))]
        t = float(f[4])
        solve = ce.ps_flash if f[0] == "ps_flash" else ce.ph_flash
        r = solve(mix, z, coef, ref, float(f[5]), float(f[6]), 0.95 * t, 1.05 * t)
        _close(r.t, t, 2e-8, 1e-8)
        _close(r.flash.v, float(f[8]), 2e-8, 1e-8)
        _close(r.flash.z_liquid, float(f[9]), 2e-8, 1e-8)
        _close(r.flash.z_vapor, float(f[10]), 2e-8, 1e-8)
        for got, column in ((r.x, 11), (r.y, 12)):
            for g, w in zip(got, f[column].split("~"), strict=True):
                _close(g, float(w), 2e-8, 1e-8)
        count += 1
    assert count == 64


def test_given_critical_rows_when_solved_then_t_p_v_agree() -> None:
    """Given the critical rows, when solved, then T, P and V agree."""
    count = 0
    for f in _rows("critical_replay.tsv"):
        full = f[0] == "full_phase_envelope" and f[1] == "2" and f[2] == "2"
        if f[0] not in {"critical_point", "critical_point_from"} and not full:
            continue
        mix, z = _case(f[2], f[1])
        want = [float(f[3]), float(f[4]), float(f[5])]
        if f[0] == "critical_point":
            c = ce.critical_point(mix, z)
        elif f[0] == "critical_point_from":
            c = ce.critical_point_from(mix, z, want[0] * 1.01, want[2] * 1.01)
        else:
            full_envelope = ce.full_phase_envelope(mix, z, 250.0, 1.0 / 32.0, 400)
            assert 0 <= full_envelope.critical_index < len(full_envelope.points)
            assert full_envelope.max_temperature.t > 0.0
            assert full_envelope.max_pressure.p > 0.0
            c = full_envelope.critical
        for got, expected in zip((c.t, c.p, c.v), want, strict=True):
            _close(got, expected, 1e-5)
        count += 1
    assert count == 13


def test_given_envelope_rows_when_traced_then_points_agree() -> None:
    """Given the envelope rows, when traced, then T, P and the incipient fractions agree."""
    groups: dict[tuple[str, str, str], list[list[str]]] = {}
    for f in _rows("envelope.tsv"):
        if f[0].startswith("phase_envelope") and f[4] == "64":
            groups.setdefault((f[0], f[1], f[3]), []).append(f)
    for (name, family, branch), rows in groups.items():
        mix, z = _case("2", family)
        if name == "phase_envelope":
            r = ce.phase_envelope(mix, z, 180.0, 8)
        else:
            r = ce.phase_envelope_with_options(mix, z, 180.0, int(branch), 1.0 / 32.0, 8)
        assert len(r.points) == 8
        assert 0 <= r.max_temperature_index < 8
        assert 0 <= r.max_pressure_index < 8
        n = len(z)
        for f in rows:
            i = int(f[5])
            actual = [r.points[i].t, r.points[i].p, *r.incipient[i * n : (i + 1) * n]]
            for column in (7, 8):
                for got, want in zip(actual, f[column].split(","), strict=False):
                    _close(got, float(want), 32768.0 * EPS64)
    assert len(groups) == 9


def test_given_invalid_input_when_called_then_the_usual_error_is_raised() -> None:
    """Given an invalid input, when a function is called, then CubicEosError is raised."""
    mix, z = _case("2", "2")
    coef = [30.0, 0.01, 0.00001, 35.0, 0.01, 0.00001]
    ref = [300.0, 1e5, 0.0, 0.0, 300.0, 1e5, 100.0, 1.0]
    calls = [
        lambda: ce.ph_flash(mix, z, coef, ref, 2e6, -4000.0, 400.0, 250.0),
        lambda: ce.ps_flash(mix, z, coef, ref, -1.0, 0.0, 250.0, 400.0),
        lambda: ce.critical_point(mix, [1.0]),
        lambda: ce.critical_point_from(mix, z, -1.0, 1e-4),
        lambda: ce.phase_envelope(mix, z, 180.0, 0),
        lambda: ce.phase_envelope_with_options(mix, z, 180.0, 1, 0.0, 8),
        lambda: ce.full_phase_envelope(mix, z, 250.0, 2.0, 400),
    ]
    for call in calls:
        with pytest.raises(ce.CubicEosError):
            call()
    assert ce.omega_a(2) > 0.0
