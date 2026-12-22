#!/usr/bin/env bash
# Select a runner-provided JDK with the final foreign-function API.
set -euo pipefail
for candidate in "${JAVA_HOME_25_X64:-}" "${JAVA_HOME_25_ARM64:-}" "${JAVA_HOME_25_AARCH64:-}" "${JAVA_HOME:-}"; do
  if [ -n "$candidate" ] && [ -x "$candidate/bin/javac" ]; then
    version=$("$candidate/bin/javac" -version 2>&1)
    major=${version#javac }; major=${major%%.*}
    if [[ "$major" =~ ^[0-9]+$ ]] && [ "$major" -ge 22 ]; then
      echo "JAVA_HOME=$candidate" >> "$GITHUB_ENV"
      echo "$candidate/bin" >> "$GITHUB_PATH"
      exit 0
    fi
  fi
done
echo 'ERROR: the runner must provide a JDK 22 or newer (JAVA_HOME_25_X64 or JAVA_HOME_25_ARM64)' >&2
exit 1
