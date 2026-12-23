"""Build API replay rows from saved independent critical references, without Rust calls."""

from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def generate() -> None:
    """Preserve the reference values and derive workspace sizes with integer arithmetic."""
    source = ROOT / "tests/data/critical.tsv"
    lines = [
        "# generator: tools/oracle/gen_critical_replay.py 1.0; Python standard library only",
        "# values copied verbatim from gen_critical.py output; no existing data regenerated",
        "# critical_point_from and full_phase_envelope rows check the same critical endpoint",
        "# tolerance: 1e-5 relative for critical T, P, V; exact workspace sizes",
        *[line for line in source.read_text().splitlines() if line.startswith("#")],
        "function\tfamily\tcase\tt\tp\tv",
    ]
    for line in source.read_text().splitlines():
        if line.startswith("critical_point\t"):
            _, *fields = line.split("\t")
            lines.extend(
                "\t".join([name, *fields])
                for name in ("critical_point", "critical_point_from", "full_phase_envelope")
            )
    for n in (1, 2, 3, 10):
        critical = 2 * n * n + 10 * n
        envelope = max(critical, (n + 2) ** 2 + 8 * (n + 2) + 7 * n)
        for name, size in (("critical_work_size", critical),
                           ("full_envelope_work_size", envelope)):
            lines.append(f"{name}\t0\t{n}\t{size}\t0\t0")
    (ROOT / "tests/data/critical_replay.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    generate()
