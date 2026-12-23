#!/usr/bin/env bash
# Use a runner-provided Java 25 JDK; fail clearly rather than downloading an unpinned JDK.
set -euo pipefail
for candidate in "${JAVA_HOME_25_X64:-}" "${JAVA_HOME_25_ARM64:-}" "${JAVA_HOME_25_AARCH64:-}" "${JAVA_HOME:-}"; do
  if [[ -x "$candidate/bin/javac" ]] && "$candidate/bin/javac" -version 2>&1 | grep -Eq '^javac (2[5-9]|[3-9][0-9])\.'; then
    echo "JAVA_HOME=$candidate" >> "$GITHUB_ENV"
    echo "$candidate/bin" >> "$GITHUB_PATH"
    exit 0
  fi
done
echo '::error::This job needs a runner-provided JDK 25 or later (JAVA_HOME_25_X64 or JAVA_HOME_25_ARM64).'
exit 1
