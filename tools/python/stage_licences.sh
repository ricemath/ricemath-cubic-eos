#!/usr/bin/env bash
# Copies the licence files of the repository root into python/ before a wheel build.
# Run from the repository root. Stops with an error when one of the root files is missing,
# because maturin gives no error for a licence file of license-files that is not there.
set -euo pipefail

for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$name" ]; then
    echo "stage_licences: $name is missing in the repository root" >&2
    exit 1
  fi
done

cp LICENSE-MIT LICENSE-APACHE NOTICE python/
