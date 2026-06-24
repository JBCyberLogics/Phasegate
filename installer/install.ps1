$ErrorActionPreference = "Stop"
$prefix = if ($env:PREFIX) { $env:PREFIX } else { Join-Path $HOME ".phasegate-bin" }

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
  Write-Error "cargo is required for this source installer"
}

cargo install --path "$PSScriptRoot\..\cli" --root $prefix
Write-Host "Installed phasegate to $prefix\bin\phasegate.exe"
