# One-time setup of Magnus's Vector (his VectorCraft) with its update button (fork tooling, see FORK.md).
#
#   irm https://raw.githubusercontent.com/highresno/vector/experimental/scripts/fork/setup.ps1 | iex
#
# Puts everything in %LOCALAPPDATA%\VectorCraftHR (no admin): a checkout of the repository, the build
# cache, the installed build and the launcher. Builds once (about 10 minutes the first time), then
# adds "Vector" to the Start menu and the desktop. Safe to run again: it rebuilds and
# refreshes the launcher, and keeps your channel and settings.
# Needs git and Rust (cargo). Works in Windows PowerShell 5.1.

$ErrorActionPreference = 'Stop'
$HrHome = Join-Path $env:LOCALAPPDATA 'VectorCraftHR'
$Src = Join-Path $HrHome 'src'
$Repo = 'https://github.com/highresno/vector'
$Target = Join-Path $HrHome 'target'
$StatePath = Join-Path $HrHome 'state.json'

foreach ($tool in @('git', 'cargo')) {
  if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) { throw "$tool is missing" }
}
New-Item -ItemType Directory -Force -Path $HrHome | Out-Null

# The channel to build: the installed one when set up before, else Experimental.
$Channel = 'experimental'
if (Test-Path $StatePath) {
  $old = Get-Content $StatePath -Raw | ConvertFrom-Json
  if ($old.installed.channel) { $Channel = $old.installed.channel }
}
$Branch = if ($Channel -eq 'stable') { 'main' } else { 'experimental' }

Write-Host "==> Getting the code ($Branch)"
if (-not (Test-Path (Join-Path $Src '.git'))) {
  # Commits and trees only up front; file contents come as a checkout needs them (much smaller).
  git clone --quiet --filter=blob:none --no-checkout $Repo $Src
  if ($LASTEXITCODE -ne 0) { throw 'git clone failed' }
}
git -C $Src fetch --quiet origin $Branch
if ($LASTEXITCODE -ne 0) { throw 'git fetch failed' }
git -C $Src checkout --quiet --force "origin/$Branch"
if ($LASTEXITCODE -ne 0) { throw 'git checkout failed' }
$Sha = (git -C $Src rev-parse HEAD).Trim()

Write-Host "==> Building $($Sha.Substring(0,7)) (the first build takes about 10 minutes)"
$env:CARGO_TARGET_DIR = $Target
$env:VECTORCRAFT_BUILD_SHA = $Sha
Push-Location $Src
try {
  cargo build --profile hr -p vectorcraft -p vectorcraft-hr
  if ($LASTEXITCODE -ne 0) { throw 'the build failed' }
} finally { Pop-Location }

Write-Host '==> Installing'
$Built = Join-Path $Target 'hr'
$Current = Join-Path $HrHome 'app\current'
New-Item -ItemType Directory -Force -Path $Current | Out-Null
Copy-Item (Join-Path $Built 'vectorcraft.exe') $Current -Force
Copy-Item (Join-Path $Built 'vectorcraft-hr.exe') $HrHome -Force

if (Test-Path $StatePath) {
  $state = Get-Content $StatePath -Raw | ConvertFrom-Json
  $state.installed = [pscustomobject]@{ channel = $Channel; commit = $Sha }
} else {
  $state = [pscustomobject]@{
    installed = [pscustomobject]@{ channel = $Channel; commit = $Sha }
    previous = $null
    selected = $Channel
    auto_update = $false
    flagged = @()
    event = $null
  }
}
$json = $state | ConvertTo-Json -Depth 5
[System.IO.File]::WriteAllText($StatePath, $json, (New-Object System.Text.UTF8Encoding $false))

Write-Host '==> Adding shortcuts'
$shell = New-Object -ComObject WScript.Shell
$places = @([Environment]::GetFolderPath('Programs'), [Environment]::GetFolderPath('Desktop'))
foreach ($dir in $places) {
  $lnk = $shell.CreateShortcut((Join-Path $dir 'Vector.lnk'))
  $lnk.TargetPath = Join-Path $HrHome 'vectorcraft-hr.exe'
  $lnk.WorkingDirectory = $HrHome
  $lnk.IconLocation = (Join-Path $Current 'vectorcraft.exe') + ',0'
  $lnk.Description = 'Vector, with its own update channels'
  $lnk.Save()
}

Write-Host ''
Write-Host "Ferdig. Start 'Vector' fra startmenyen eller skrivebordet." -ForegroundColor Green
