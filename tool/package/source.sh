#!/usr/bin/env bash
# The corresponding source of the current commit, next to the packages: dist/fluoro-<version>-source.tar.gz
set -euo pipefail
. "$(dirname "$0")/lib.sh"
v="$(pkg_version)"
mkdir -p "$PKG_DIST"
out="$PKG_DIST/fluoro-$v-source.tar.gz"
git -C "$PKG_ROOT" archive --format=tar.gz --prefix="fluoro-$v/" -o "$out" HEAD
echo "$out"
