#!/usr/bin/env bash
# Copies the Steam API library that pamm_cli links against next to the built
# binary, where packaging can find it. steamworks-sys leaves it in its OUT_DIR,
# whose path contains a hash.
# Usage: copy-steam-api.sh <release dir>
set -euo pipefail

dir=$1

if [[ -f "$dir/pamm_cli.exe" ]]; then
  lib=steam_api64.dll
else
  lib=libsteam_api.so
fi

# Matches both build/steamworks-sys-<hash>/out and build/steamworks-sys/<hash>/out,
# depending on the cargo version. Older outputs may linger, so use the newest.
newest=
while IFS= read -r candidate; do
  if [[ -z "$newest" || "$candidate" -nt "$newest" ]]; then
    newest=$candidate
  fi
done < <(find "$dir/build" -path "*/steamworks-sys*/out/$lib" -type f)

if [[ -z "$newest" ]]; then
  echo "$lib not found in $dir/build" >&2
  exit 1
fi

cp "$newest" "$dir/$lib"
