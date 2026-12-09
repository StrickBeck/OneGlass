<#
.SYNOPSIS
  Собирает MSI-установщик OneGlass: dist\OneGlass-<версия>-x64.msi.

.DESCRIPTION
  1. cargo build --release (можно пропустить ключом -SkipCargo).
  2. wix build installer\oneglass.wxs (WiX Toolset v5, dotnet tool).
  В MSI входят только aisana.exe, DirectML.dll, среда VC++ (msvcp140*.dll,
  vcruntime140*.dll) и models\rfdetr-small.onnx, models\classes.txt.

  Нужен WiX v5:  dotnet tool install --global wix --version 5.0.2
  DLL VC++ берутся из Visual Studio (VC\Redist\MSVC\<версия>\x64\Microsoft.VC143.CRT)
  или из папки, указанной ключом -VcCrtDir.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File installer\build_msi.ps1
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File installer\build_msi.ps1 -SkipCargo
#>
param(
    [switch]$SkipCargo,
    [string]$VcCrtDir
)

$ErrorActionPreference = 'Stop'

$root      = Split-Path -Parent $PSScriptRoot
$wxs       = Join-Path $PSScriptRoot 'oneglass.wxs'
$modelsDir = Join-Path $root 'models'
$distDir   = Join-Path $root 'dist'

# Версия из [package] в Cargo.toml.
$cargoToml = Get-Content (Join-Path $root 'Cargo.toml') -Raw
if ($cargoToml -notmatch '(?m)^version\s*=\s*"([^"]+)"') {
    throw 'Не удалось прочитать version из Cargo.toml'
}
$version = $Matches[1]
Write-Host "OneGlass $version"

# Сборка exe и поиск папки target (она может быть вынесена в .cargo\config.toml).
Push-Location $root
try {
    if (-not $SkipCargo) {
        cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "cargo build --release завершился с кодом $LASTEXITCODE" }
    }
    $meta = cargo metadata --format-version 1 --no-deps | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'cargo metadata не сработал' }
} finally {
    Pop-Location
}
$binDir = Join-Path $meta.target_directory 'release'

# Папка с DLL среды VC++ (x64) из установленной Visual Studio.
if (-not $VcCrtDir) {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not (Test-Path $vswhere)) { throw 'Не найден vswhere.exe. Укажите папку ключом -VcCrtDir.' }
    $vsPath = & $vswhere -latest -products * -property installationPath
    $verFile = Join-Path $vsPath 'VC\Auxiliary\Build\Microsoft.VCRedistVersion.default.txt'
    if (-not (Test-Path $verFile)) { throw "Нет файла $verFile. Укажите папку ключом -VcCrtDir." }
    $redistVer = (Get-Content $verFile -TotalCount 1).Trim()
    $crt = Get-ChildItem (Join-Path $vsPath "VC\Redist\MSVC\$redistVer\x64") -Directory -Filter 'Microsoft.VC*.CRT' |
        Select-Object -First 1
    if (-not $crt) { throw "Не найдена папка Microsoft.VC*.CRT для VC++ $redistVer" }
    $VcCrtDir = $crt.FullName
}

foreach ($f in @((Join-Path $binDir 'aisana.exe'),
                 (Join-Path $binDir 'DirectML.dll'),
                 (Join-Path $VcCrtDir 'msvcp140.dll'),
                 (Join-Path $VcCrtDir 'msvcp140_1.dll'),
                 (Join-Path $VcCrtDir 'vcruntime140.dll'),
                 (Join-Path $VcCrtDir 'vcruntime140_1.dll'),
                 (Join-Path $modelsDir 'rfdetr-small.onnx'),
                 (Join-Path $modelsDir 'classes.txt'))) {
    if (-not (Test-Path $f -PathType Leaf)) { throw "Нет файла: $f" }
}

# WiX: из PATH или из папки глобальных dotnet tool.
$wix = (Get-Command wix -ErrorAction SilentlyContinue).Source
if (-not $wix) {
    $candidate = Join-Path $env:USERPROFILE '.dotnet\tools\wix.exe'
    if (Test-Path $candidate) { $wix = $candidate }
}
if (-not $wix) {
    throw 'WiX не найден. Установите: dotnet tool install --global wix --version 5.0.2'
}

# Если .NET SDK поставлен в профиль пользователя, wix.exe должен знать, где runtime.
$userDotnet = Join-Path $env:LOCALAPPDATA 'Microsoft\dotnet'
if (-not $env:DOTNET_ROOT -and (Test-Path (Join-Path $userDotnet 'dotnet.exe'))) {
    $env:DOTNET_ROOT = $userDotnet
}

New-Item -ItemType Directory -Force $distDir | Out-Null
$msi = Join-Path $distDir "OneGlass-$version-x64.msi"

& $wix build $wxs `
    -arch x64 `
    -d "ProductVersion=$version" `
    -d "BinDir=$binDir" `
    -d "ModelsDir=$modelsDir" `
    -d "VcCrtDir=$VcCrtDir" `
    -pdbtype none `
    -o $msi
if ($LASTEXITCODE -ne 0) { throw "wix build завершился с кодом $LASTEXITCODE" }

$sizeMb = [math]::Round((Get-Item $msi).Length / 1MB, 1)
Write-Host "Готово: $msi ($sizeMb МБ)"
