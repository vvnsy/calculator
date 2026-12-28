# Build Calculator Python.exe (PyInstaller, one-file, windowed, no console).
#
# Requires PyInstaller:  python -m pip install pyinstaller
# Run from the python/ directory:  .\build.ps1

$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

if (-not (Get-Command pyinstaller -ErrorAction SilentlyContinue)) {
    throw 'PyInstaller not found. Install it with: python -m pip install pyinstaller'
}

pyinstaller --noconfirm --clean --onefile --windowed `
    --name 'Calculator Python' `
    --icon 'icon.ico' `
    --add-data 'icon.ico;.' `
    gui.py

if ($LASTEXITCODE -ne 0) {
    throw "PyInstaller failed with exit code $LASTEXITCODE"
}

Write-Host "Done: $PSScriptRoot\dist\Calculator Python.exe"
