# Build Calculator Rust.exe: cargo build --release + embed the icon as a PE resource.
#
# Requires Rust (MSVC toolchain) and Python 3 for tools/embed_icon.py.
# Run from the rust/ directory:  .\build.ps1

$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

cargo build --release --locked
if ($LASTEXITCODE -ne 0) {
    throw "cargo build failed with exit code $LASTEXITCODE"
}

$exe = Join-Path $PSScriptRoot 'target\release\calculator-rust.exe'
python (Join-Path $PSScriptRoot 'tools\embed_icon.py') $exe (Join-Path $PSScriptRoot 'assets\icon.ico')
if ($LASTEXITCODE -ne 0) {
    throw "embed_icon.py failed with exit code $LASTEXITCODE"
}

$dist = Join-Path $PSScriptRoot 'dist'
New-Item -ItemType Directory -Force -Path $dist | Out-Null
$out = Join-Path $dist 'Calculator Rust.exe'
Copy-Item $exe $out -Force
Write-Host "Done: $out"
