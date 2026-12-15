# Shared helpers for the packaging scripts. Sourced, never executed.
# shellcheck shell=bash

PKG_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
PKG_DIST="${FLUORO_DIST_DIR:-$PKG_ROOT/dist}"

die() { echo "error: $*" >&2; exit 1; }

# 0.1.0 from `version: 0.1.0+1`.
pkg_version() {
  sed -n 's/^version:[[:space:]]*\([0-9][0-9.]*\).*/\1/p' "$PKG_ROOT/pubspec.yaml" | head -n1
}

# x64|arm64 (or the host's) -> normalised flutter/package architecture names.
pkg_arch_flutter() { # x64|arm64
  case "${1:-}" in
    x64|amd64|x86_64) echo x64 ;;
    arm64|aarch64) echo arm64 ;;
    '') case "$(uname -m)" in x86_64) echo x64 ;; aarch64|arm64) echo arm64 ;; *) die "unsupported host $(uname -m)" ;; esac ;;
    *) die "unknown architecture '$1' (use x64 or arm64)" ;;
  esac
}
pkg_arch_deb() { case "$1" in x64) echo amd64 ;; arm64) echo arm64 ;; esac; }
pkg_arch_appimage() { case "$1" in x64) echo x86_64 ;; arm64) echo aarch64 ;; esac; }

# The source pointer shipped inside every package (GPLv3 section 6).
# FLUORO_SOURCE_URL is where the corresponding source is published (CI sets it to the commit on GitHub); without it the
# pointer is the exact commit plus a written offer, and `tool/package/source.sh` makes the source tarball.
write_source_pointer() { # <file>
  local version commit location
  version="$(pkg_version)"
  commit="$(git -C "$PKG_ROOT" rev-parse HEAD 2>/dev/null || echo unknown)"
  location="${FLUORO_SOURCE_URL:-fluoro-$version-source.tar.gz, published next to the package you downloaded}"
  sed -e "s|{{VERSION}}|$version|g" -e "s|{{COMMIT}}|$commit|g" -e "s|{{LOCATION}}|$location|g" \
    "$PKG_ROOT/packaging/SOURCE.template.txt" > "$1"
}

# Copy LICENSE and SOURCE.txt into a directory.
add_legal_files() { # <dir>
  install -m 0644 "$PKG_ROOT/LICENSE" "$1/LICENSE"
  write_source_pointer "$1/SOURCE.txt"
  chmod 0644 "$1/SOURCE.txt"
}

# The Flutter release bundle: build it, or use --bundle DIR (CI that built it, tests with a stub).
resolve_bundle() { # <arch> <explicit-bundle-or-empty>
  if [ -n "$2" ]; then
    [ -d "$2" ] || die "bundle '$2' does not exist"
    echo "$2"; return
  fi
  [ "$(pkg_arch_flutter)" = "$1" ] || die "Flutter cannot cross-build Linux: run this on a $1 host (or pass --bundle)"
  (cd "$PKG_ROOT" && fvm flutter build linux --release) >&2 || die "flutter build linux failed"
  echo "$PKG_ROOT/build/linux/$1/release/bundle"
}
