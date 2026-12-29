#!/usr/bin/env bash
# Archives the built pamm_cli binary and the Steam API library it needs into
# out/, as .zip on Windows and .tar.gz everywhere else.
# Usage: package-cli.sh <version> <target>
set -euo pipefail

version=$1
target=$2
archive="$PWD/out/pamm_cli-v$version-$target"

mkdir -p out
"$(dirname "$0")/copy-steam-api.sh" "target/$target/release"
cd "target/$target/release"

if [[ "$target" == *-windows-* ]]; then
  7z a "$archive.zip" pamm_cli.exe steam_api64.dll
else
  tar czf "$archive.tar.gz" pamm_cli libsteam_api.so
fi
