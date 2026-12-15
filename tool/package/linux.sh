#!/usr/bin/env bash
# Linux packages: a .deb and an AppImage, for one architecture.
#
#   tool/package/linux.sh [deb|appimage|all] [--arch x64|arm64] [--bundle DIR] [--appdir-only]
#
# Flutter cannot cross-build Linux, so --arch must match the host unless --bundle points at a release bundle built on
# the target architecture. Output goes to dist/ (override with FLUORO_DIST_DIR).
# Needs: dpkg-deb (deb), appimagetool on PATH or in $APPIMAGETOOL (appimage), cargo + fvm (unless --bundle).
set -euo pipefail
. "$(dirname "$0")/lib.sh"

what=all; arch=""; bundle=""; appdir_only=0
while [ $# -gt 0 ]; do
  case "$1" in
    deb|appimage|all) what="$1" ;;
    --arch) arch="$2"; shift ;;
    --bundle) bundle="$2"; shift ;;
    --appdir-only) appdir_only=1 ;;
    *) die "unknown argument '$1'" ;;
  esac
  shift
done

arch="$(pkg_arch_flutter "$arch")"
version="$(pkg_version)"
[ -n "$version" ] || die "cannot read the version from pubspec.yaml"
bundle="$(resolve_bundle "$arch" "$bundle")"
[ -x "$bundle/fluoro" ] || die "'$bundle/fluoro' is missing: not a Flutter Linux release bundle"
[ -e "$bundle/lib/libfluoro_ffi.so" ] || echo "warning: $bundle/lib/libfluoro_ffi.so not found (native library missing from the bundle?)" >&2

# Reproducible timestamps: the commit time, when there is one.
export SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-$(git -C "$PKG_ROOT" log -1 --format=%ct 2>/dev/null || date +%s)}"
ICON_SRC="${FLUORO_ICON:-$PKG_ROOT/macos/Runner/Assets.xcassets/AppIcon.appiconset/app_icon_256.png}"
[ -f "$ICON_SRC" ] || die "icon '$ICON_SRC' not found"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
mkdir -p "$PKG_DIST"

stage_bundle() { # <dest dir>
  mkdir -p "$1"
  cp -a "$bundle/." "$1/"
  chmod -R u+rwX,go+rX,go-w "$1"
}

build_deb() {
  local debarch root out
  debarch="$(pkg_arch_deb "$arch")"
  root="$work/deb"
  stage_bundle "$root/usr/lib/fluoro"
  mkdir -p "$root/usr/bin" "$root/usr/share/applications" "$root/usr/share/icons/hicolor/256x256/apps" \
           "$root/usr/share/doc/fluoro" "$root/DEBIAN"
  ln -s ../lib/fluoro/fluoro "$root/usr/bin/fluoro"
  install -m 0644 "$PKG_ROOT/packaging/linux/fluoro.desktop" "$root/usr/share/applications/fluoro.desktop"
  install -m 0644 "$ICON_SRC" "$root/usr/share/icons/hicolor/256x256/apps/fluoro.png"
  add_legal_files "$root/usr/share/doc/fluoro"
  cat > "$root/usr/share/doc/fluoro/copyright" <<COPYRIGHT
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: Fluoro
Source: see SOURCE.txt in this directory

Files: *
Copyright: 2026 Fluoro contributors
License: GPL-3+
 This program is free software: you can redistribute it and/or modify it under the terms of the GNU General
 Public License as published by the Free Software Foundation, version 3 of the License, or (at your option)
 any later version. On Debian systems the full text is in /usr/share/common-licenses/GPL-3, and a copy ships
 as /usr/share/doc/fluoro/LICENSE.
COPYRIGHT
  chmod 0644 "$root/usr/share/doc/fluoro/copyright"
  # Fluoro asks udisks2 for a writable Drive descriptor over D-Bus, authorised by polkit (ADR 0002): both are
  # runtime services, hence hard dependencies. The alternatives cover the polkit rename and the t64 transition.
  cat > "$root/DEBIAN/control" <<CONTROL
Package: fluoro
Version: $version-1
Section: utils
Priority: optional
Architecture: $debarch
Depends: libc6, libgtk-3-0 | libgtk-3-0t64, udisks2, polkitd | policykit-1
Maintainer: Fluoro contributors <noreply@invalid>
Installed-Size: $(du -sk "$root/usr" | cut -f1)
Homepage: see /usr/share/doc/fluoro/SOURCE.txt
Description: Make bootable USB drives from Windows and Linux images
 Fluoro flashes an Image onto a Drive to make it bootable: Linux hybrid
 Images are copied as is, Windows installer Images are extracted onto FAT32,
 and Windows installers can be customised. Drive access goes through udisks2
 and polkit, so Fluoro never runs as root.
CONTROL
  (cd "$root" && find usr -type f -print0 | sort -z | xargs -0 md5sum > DEBIAN/md5sums)
  out="$PKG_DIST/fluoro_${version}-1_${debarch}.deb"
  dpkg-deb --root-owner-group -Zxz --build "$root" "$out" >/dev/null
  echo "$out"
}

build_appimage() {
  local dir="$work/Fluoro.AppDir" ai out
  ai="$(pkg_arch_appimage "$arch")"
  stage_bundle "$dir/usr/lib/fluoro"
  mkdir -p "$dir/usr/share/doc/fluoro"
  add_legal_files "$dir/usr/share/doc/fluoro"
  install -m 0644 "$PKG_ROOT/packaging/linux/fluoro.desktop" "$dir/fluoro.desktop"
  install -m 0644 "$ICON_SRC" "$dir/fluoro.png"
  ln -s fluoro.png "$dir/.DirIcon"
  cat > "$dir/AppRun" <<'APPRUN'
#!/bin/sh
# udisks2 and polkit are services of the host and cannot be bundled: Fluoro needs them installed and running.
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/lib/fluoro/fluoro" "$@"
APPRUN
  chmod 0755 "$dir/AppRun"
  if [ "$appdir_only" = 1 ]; then
    rm -rf "$PKG_DIST/Fluoro-$arch.AppDir"; cp -a "$dir" "$PKG_DIST/Fluoro-$arch.AppDir"
    echo "$PKG_DIST/Fluoro-$arch.AppDir"; return
  fi
  local tool="${APPIMAGETOOL:-$(command -v appimagetool || true)}"
  [ -n "$tool" ] || die "appimagetool not found: put it on PATH or set APPIMAGETOOL (https://github.com/AppImage/appimagetool/releases, pick the $ai build; or rerun with --appdir-only)"
  out="$PKG_DIST/fluoro-$version-linux-$arch.AppImage"
  ARCH="$ai" "$tool" --no-appstream "$dir" "$out" >/dev/null
  echo "$out"
}

case "$what" in
  deb) build_deb ;;
  appimage) build_appimage ;;
  all) build_deb; build_appimage ;;
esac
