# Builds the installer without any path of this PC inside the program.
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot\..\app\src-tauri"
$cargo = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
$rustup = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { "$env:USERPROFILE\.rustup" }
$src = (Get-Location).Path
$sep = [char]0x1f
$env:CARGO_ENCODED_RUSTFLAGS = @("--remap-path-prefix=$cargo=cargo", "--remap-path-prefix=$rustup=rustup", "--remap-path-prefix=$src=keyledge", '-Clink-arg=/PDBALTPATH:%_PDB%') -join $sep
npx --yes '@tauri-apps/cli@2.13.1' build
if ($LASTEXITCODE) { exit $LASTEXITCODE }
Get-ChildItem 'target\release\bundle\nsis\*.exe' | ForEach-Object { "$($_.Name)  $([math]::Round($_.Length / 1MB, 1)) MB  $((Get-FileHash $_ -Algorithm SHA256).Hash)" }
