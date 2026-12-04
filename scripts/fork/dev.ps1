# Run Vector (VectorCraft) from source, as fast as possible to rebuild (fork tooling, see FORK.md).
# Usage: .\scripts\fork\dev.ps1 [extra vectorcraft arguments]
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
# Own settings folder: never shares state with (or forwards to) an installed Vector.
$env:VECTORCRAFT_CONFIG_DIR = Join-Path $PWD "target\dev-config"
cargo run -p vectorcraft -- --new-instance @args
