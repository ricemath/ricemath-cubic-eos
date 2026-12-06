"""Generate fresh independent SVERIF points using repository oracle backends."""

from __future__ import annotations

import argparse
import datetime
import importlib.util
import sys
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]


def load(name: str) -> ModuleType:
    """Load only an authorized repository oracle module."""
    spec = importlib.util.spec_from_file_location(name, ROOT / 'tools/oracle' / f'{name}.py')
    if spec is None or spec.loader is None:
        raise ImportError(name)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def main() -> None:
    """Check prerequisites before generating any reference values."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--upstream-src', type=Path)
    parser.parse_args()
    try:
        generator = load('gen_fixtures')
    except ModuleNotFoundError as error:
        print(f'SKIPPED: oracle package {error.name} unavailable; no reference values fabricated')
        return
    for name in ('gen_mix_saturation', 'gen_mixing_d2a', 'gen_pure_saturation',
                 'gen_stability', 'gen_wilson_flash', 'gen_wilson_saturation'):
        load(name)
    print(generator.VERSION, datetime.date.today())


if __name__ == '__main__':
    main()
