#!/usr/bin/env bash
# Self-test of the Linux packaging scripts against a stub Flutter bundle (no flutter, no appimagetool needed).
set -euo pipefail
. "$(dirname "$0")/lib.sh"
fail() { echo "FAIL: $*" >&2; exit 1; }
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
export FLUORO_DIST_DIR="$tmp/dist" FLUORO_SOURCE_URL="https://example.invalid/fluoro"
v="$(pkg_version)"; [ "$v" = "$(sed -n 's/^version: *\([0-9.]*\).*/\1/p' "$PKG_ROOT/pubspec.yaml")" ] || fail version

for arch in x64 arm64; do
  b="$tmp/bundle-$arch"; mkdir -p "$b/lib" "$b/data"
  printf '#!/bin/sh\necho stub\n' > "$b/fluoro"; chmod +x "$b/fluoro"; : > "$b/lib/libfluoro_ffi.so"
  "$PKG_ROOT/tool/package/linux.sh" deb --arch "$arch" --bundle "$b" >/dev/null
  d="$FLUORO_DIST_DIR/fluoro_${v}-1_$(pkg_arch_deb "$arch").deb"
  [ -f "$d" ] || fail "no deb for $arch"
  info="$(dpkg-deb -I "$d")"
  for want in "Architecture: $(pkg_arch_deb "$arch")" udisks2 'polkitd | policykit-1' 'libgtk-3-0'; do
    grep -qF -- "$want" <<<"$info" || fail "control of $arch lacks '$want'"
  done
  files="$(dpkg-deb -c "$d")"
  for want in ./usr/lib/fluoro/fluoro ./usr/share/doc/fluoro/LICENSE ./usr/share/doc/fluoro/SOURCE.txt ./usr/share/doc/fluoro/copyright \
              ./usr/share/applications/fluoro.desktop ./usr/bin/fluoro; do
    grep -qF -- "$want" <<<"$files" || fail "deb $arch lacks $want"
  done
  grep -q 'root/root' <<<"$files" || fail "files not owned by root"
  x="$tmp/x-$arch"; dpkg-deb -x "$d" "$x"
  cmp "$x/usr/share/doc/fluoro/LICENSE" "$PKG_ROOT/LICENSE" || fail "LICENSE differs"
  grep -q 'https://example.invalid/fluoro' "$x/usr/share/doc/fluoro/SOURCE.txt" || fail "source pointer lacks URL"
  [ "$("$x/usr/bin/fluoro")" = stub ] || fail "symlink does not reach the executable"

  "$PKG_ROOT/tool/package/linux.sh" appimage --arch "$arch" --bundle "$b" --appdir-only >/dev/null
  a="$FLUORO_DIST_DIR/Fluoro-$arch.AppDir"
  for want in AppRun fluoro.desktop fluoro.png usr/lib/fluoro/fluoro usr/share/doc/fluoro/LICENSE usr/share/doc/fluoro/SOURCE.txt; do
    [ -e "$a/$want" ] || fail "AppDir $arch lacks $want"
  done
  [ "$("$a/AppRun")" = stub ] || fail "AppRun does not start the app"
  command -v desktop-file-validate >/dev/null && desktop-file-validate "$a/fluoro.desktop"
done
# The deb of the same commit twice is byte-identical.
b="$tmp/bundle-x64"; "$PKG_ROOT/tool/package/linux.sh" deb --arch x64 --bundle "$b" >/dev/null
first="$(sha256sum "$FLUORO_DIST_DIR"/fluoro_${v}-1_amd64.deb | cut -d' ' -f1)"
sleep 1; "$PKG_ROOT/tool/package/linux.sh" deb --arch x64 --bundle "$b" >/dev/null
[ "$first" = "$(sha256sum "$FLUORO_DIST_DIR"/fluoro_${v}-1_amd64.deb | cut -d' ' -f1)" ] || fail "deb is not reproducible"

"$PKG_ROOT/tool/package/source.sh" >/dev/null
list="$(tar -tzf "$FLUORO_DIST_DIR/fluoro-$v-source.tar.gz")"; grep -qF "fluoro-$v/LICENSE" <<<"$list" || fail "source tarball lacks LICENSE"
# Windows packaging cannot run here: check what the sources promise.
grep -q '^PrivilegesRequired=lowest' "$PKG_ROOT/packaging/windows/fluoro.iss" || fail "installer must not require elevation"
grep -q 'LicenseFile=' "$PKG_ROOT/packaging/windows/fluoro.iss" || fail "installer lacks the license"
grep -q "'fluoro_helper.exe'" "$PKG_ROOT/tool/package/windows.ps1" || fail "windows.ps1 does not require the helper"
grep -q 'SOURCE.txt' "$PKG_ROOT/tool/package/windows.ps1" || fail "windows.ps1 lacks the source pointer"
! grep -qE 'requireAdministrator|highestAvailable' "$PKG_ROOT/windows/runner/runner.exe.manifest" || fail "app manifest elevates"
echo "packaging self-test: OK"
