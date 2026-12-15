#!/usr/bin/env bash
# Works out which packages have a version that has not been tagged yet, and
# writes `<package>=true|false` and `<package>_version` to $GITHUB_OUTPUT.
set -euo pipefail

plan() {
  local package=$1 version=$2 release=true

  if [[ -z "$version" ]]; then
    echo "::error::Could not read the version of $package"
    exit 1
  fi

  # Without any tag to compare to, knope would release the package as it is, so
  # insist on there being one.
  if [[ -z "$(git tag --list "$package/v*")" ]]; then
    echo "::error::$package has no $package/v* tag to compare to"
    exit 1
  fi

  if git rev-parse --quiet --verify "refs/tags/$package/v$version" > /dev/null; then
    release=false
  fi

  echo "$package $version: release=$release"
  echo "$package=$release" >> "$GITHUB_OUTPUT"
  echo "${package}_version=$version" >> "$GITHUB_OUTPUT"
}

cargo_version() {
  sed -n 's/^version = "\(.*\)"$/\1/p' "$1"
}

plan lib "$(cargo_version lib/Cargo.toml)"
plan cli "$(cargo_version cli/Cargo.toml)"
plan ui "$(sed -n 's/^version: //p' ui/pubspec.yaml)"
