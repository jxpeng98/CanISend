#!/usr/bin/env bash
set -euo pipefail

# The next tag and integrity metadata can propagate before the tarball.
# Retry only a public read returning E404. Never retry publication here.
version="${1:?expected the exact npm version}"
root="${RUNNER_TEMP:?missing runner temp directory}"
log="$root/npm-readback.log"
for attempt in {1..21}; do
  if npm install --ignore-scripts --no-audit --no-fund --prefer-online \
      --cache "$root/npm-registry-cache" --prefix "$root/npm-registry" \
      "canisend@$version" >"$log" 2>&1; then
    cat "$log"
    exit 0
  else
    status=$?
  fi
  if [[ "$attempt" == 21 ]] || ! grep -Eq '^npm (error|ERR!) code E404[[:space:]]*$' "$log"; then
    cat "$log" >&2
    exit "$status"
  fi
  echo "Waiting for canisend@$version to reach the registry cache (attempt $attempt)."
  sleep 15
done
