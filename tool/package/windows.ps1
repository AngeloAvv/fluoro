<#
Windows packages: a portable zip and an Inno Setup installer, for one architecture.

  pwsh tool/package/windows.ps1 [-Target zip|installer|all] [-Arch x64|arm64] [-Bundle DIR] [-Iscc PATH]

Run it on a Windows machine of the target architecture: Flutter cannot cross-build Windows, so x64 packages are
built on x64 Windows and arm64 packages on Windows on ARM (or pass -Bundle with a release bundle built there).
Needs fvm (unless -Bundle), cargo with the matching `*-pc-windows-gnullvm` target and llvm-mingw on the PATH, and Inno Setup 6.3+ (ISCC.exe) for the installer.
Output goes to dist\ (override with $env:FLUORO_DIST_DIR).
#>
[CmdletBinding()]
param(
  [ValidateSet('zip', 'installer', 'all')][string]$Target = 'all',
  [ValidateSet('x64', 'arm64')][string]$Arch = $(if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'arm64' } else { 'x64' }),
  [string]$Bundle = '',
  [string]$Iscc = ''
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$dist = if ($env:FLUORO_DIST_DIR) { $env:FLUORO_DIST_DIR } else { Join-Path $root 'dist' }
New-Item -ItemType Directory -Force -Path $dist | Out-Null

$version = (Select-String -Path (Join-Path $root 'pubspec.yaml') -Pattern '^version:\s*([0-9][0-9.]*)').Matches[0].Groups[1].Value
if (-not $version) { throw 'cannot read the version from pubspec.yaml' }

# 1. The Flutter release bundle (it also builds fluoro_ffi.dll through the build hook and fluoro_helper.exe through CMake).
if (-not $Bundle) {
  Push-Location $root
  try { fvm flutter build windows --release; if ($LASTEXITCODE) { throw 'flutter build windows failed' } } finally { Pop-Location }
  $Bundle = Join-Path $root "build\windows\$Arch\runner\Release"
}
foreach ($f in 'fluoro.exe', 'fluoro_helper.exe', 'fluoro_ffi.dll') {
  if (-not (Test-Path (Join-Path $Bundle $f))) { throw "$f is missing from $Bundle (the Flash helper and the native library must ship)" }
}
# Fluoro itself must start without elevation; only the helper is elevated, through UAC, at Flash time.
if ((Get-Content -Raw (Join-Path $root 'windows\runner\runner.exe.manifest')) -match 'requireAdministrator|highestAvailable') {
  throw 'windows/runner/runner.exe.manifest asks for elevation at launch'
}

# 2. Stage: bundle + LICENSE + source pointer.
$stage = Join-Path ([IO.Path]::GetTempPath()) ("fluoro-stage-" + [guid]::NewGuid())
$bundleStage = Join-Path $stage 'Fluoro'
New-Item -ItemType Directory -Force -Path $bundleStage | Out-Null
try {
  Copy-Item -Path (Join-Path $Bundle '*') -Destination $bundleStage -Recurse
  Copy-Item (Join-Path $root 'LICENSE') (Join-Path $bundleStage 'LICENSE')
  $commit = (git -C $root rev-parse HEAD 2>$null); if (-not $commit) { $commit = 'unknown' }
  $location = if ($env:FLUORO_SOURCE_URL) { $env:FLUORO_SOURCE_URL } else { "fluoro-$version-source.tar.gz, published next to the package you downloaded" }
  (Get-Content -Raw (Join-Path $root 'packaging\SOURCE.template.txt')).Replace('{{VERSION}}', $version).Replace('{{COMMIT}}', $commit).Replace('{{LOCATION}}', $location) |
    Set-Content -NoNewline -Encoding utf8 (Join-Path $bundleStage 'SOURCE.txt')

  if ($Target -in 'zip', 'all') {
    $zip = Join-Path $dist "fluoro-$version-windows-$Arch-portable.zip"
    if (Test-Path $zip) { Remove-Item $zip }
    Compress-Archive -Path $bundleStage -DestinationPath $zip   # a single top-level Fluoro\ folder
    Write-Output $zip
  }
  if ($Target -in 'installer', 'all') {
    if (-not $Iscc) { $Iscc = (Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source }
    if (-not $Iscc) { $Iscc = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" }
    if (-not (Test-Path $Iscc)) { throw 'ISCC.exe (Inno Setup 6.3+) not found: install it or pass -Iscc' }
    & $Iscc "/DAppVersion=$version" "/DArch=$Arch" "/DBundleDir=$bundleStage" "/DOutputDir=$dist" "/DRepoDir=$root" (Join-Path $root 'packaging\windows\fluoro.iss') | Out-Null
    if ($LASTEXITCODE) { throw 'ISCC failed' }
    Write-Output (Join-Path $dist "fluoro-$version-windows-$Arch-setup.exe")
  }
} finally {
  Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue
}
