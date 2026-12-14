# LauncherZapretByVoron — build & packaging script.
#
#   .\build.ps1              build release exe + assemble dist/ + zip
#   .\build.ps1 -SkipBuild   only repackage from the existing target/
#   .\build.ps1 -Installer   also compile the Inno Setup installer
#
# Requirements: Rust/Cargo; for -Installer: Inno Setup 6 (winget install -e --id JRSoftware.InnoSetup)
param(
    [switch]$SkipBuild,
    [switch]$Installer
)

$ErrorActionPreference = 'Stop'
$root    = Split-Path $PSScriptRoot -Parent
$app     = Join-Path $root 'app'
$dist    = Join-Path $root 'dist'
$distApp = Join-Path $dist 'LauncherZapretByVoron'

# Version from Cargo.toml (single source of truth)
$cargo   = Get-Content (Join-Path $app 'Cargo.toml') -Raw
$version = [regex]::Match($cargo, '(?m)^version\s*=\s*"([^"]+)"').Groups[1].Value
Write-Host "Version: $version"

# ---- compile ----
if (-not $SkipBuild) {
    Push-Location $app
    # Native stderr (cargo warnings) must not trip $ErrorActionPreference;
    # the exit code is checked explicitly instead.
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    cargo build --release
    $code = $LASTEXITCODE
    $ErrorActionPreference = $prevEap
    Pop-Location
    if ($code -ne 0) { throw "cargo build failed (exit $code)" }
}

# ---- assemble dist ----
if (Test-Path $dist) { Remove-Item $dist -Recurse -Force }
New-Item -ItemType Directory -Path $distApp -Force | Out-Null

$exe = Join-Path $app 'target\release\launcher-zapret-voron.exe'
if (-not (Test-Path $exe)) { throw "release exe not found: $exe (run without -SkipBuild)" }
Copy-Item $exe (Join-Path $distApp 'LauncherZapretByVoron.exe')
Copy-Item (Join-Path $root 'engine') (Join-Path $distApp 'engine') -Recurse

$zip = Join-Path $dist "LauncherZapretByVoron-$version-win64.zip"
Compress-Archive -Path $distApp -DestinationPath $zip -Force
Write-Host "dist ready: $distApp"
Write-Host "portable zip: $zip"

# ---- installer (modern dark single-file, .NET Framework via csc) ----
if ($Installer) {
    $csc = 'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe'
    if (-not (Test-Path $csc)) { throw 'csc (.NET Framework) not found' }
    # Patch the installer version to match the app (single source of truth: Cargo.toml).
    $src = [System.IO.File]::ReadAllText((Join-Path $root 'installer-dotnet\Setup.cs'), [System.Text.Encoding]::UTF8)
    $src = $src -replace 'public const string AppVersion = "[^"]+";', ('public const string AppVersion = "' + $version + '";')
    $tmpSetup = Join-Path $env:TEMP 'lzv_setup_build.cs'
    [System.IO.File]::WriteAllText($tmpSetup, $src)
    $outExe = Join-Path $root "installer\LauncherZapretByVoron-$version-setup.exe"
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    & $csc /nologo /target:winexe /codepage:65001 /out:"$outExe" "$tmpSetup" `
        /reference:System.Windows.Forms.dll /reference:System.Drawing.dll `
        "/win32manifest:$root\installer-dotnet\app.manifest" `
        "/win32icon:$root\app\icons\icon.ico" `
        "/resource:$zip,payload.zip"
    $cscCode = $LASTEXITCODE
    $ErrorActionPreference = $prevEap
    if ($cscCode -ne 0) { throw 'csc installer compile failed' }
    Write-Host "installer ready: $outExe"
}