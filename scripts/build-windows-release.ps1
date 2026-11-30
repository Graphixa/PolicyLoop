[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][string]$TypstDirectory,
    [Parameter(Mandatory=$true)][ValidatePattern('^[a-fA-F0-9]{64}
$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT') { throw 'Windows packaging requires Windows.' }
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    if (-not (Test-Path -LiteralPath 'package-lock.json' -PathType Leaf)) { throw 'Committed npm lockfile required.' }
    if (-not (Test-Path -LiteralPath 'src-tauri/Cargo.lock' -PathType Leaf) -and -not (Test-Path -LiteralPath 'Cargo.lock' -PathType Leaf)) { throw 'Committed Cargo lockfile required.' }
    if ((node --version) -ne 'v22.16.0') { throw 'Expected Node 22.16.0.' }
    if ((npm --version) -ne '10.9.2') { throw 'Expected npm 10.9.2.' }
    if ((rustc --version) -notmatch '^rustc 1\.92\.0 ') { throw 'Expected Rust 1.92.0.' }
    $renderer = Join-Path $TypstDirectory 'typst.exe'
    $notice = Join-Path $TypstDirectory 'LICENSE'
    if (-not (Test-Path -LiteralPath $renderer -PathType Leaf) -or -not (Test-Path -LiteralPath $notice -PathType Leaf)) { throw 'Typst executable and upstream licence required.' }
    if ((Get-FileHash -LiteralPath $renderer -Algorithm SHA256).Hash -ne $TypstSha256) { throw 'Typst checksum mismatch.' }
    $version = & $renderer --version
    if ($LASTEXITCODE -ne 0 -or $version -notmatch ('^typst ' + [regex]::Escape($TypstVersion) + '( |$)')) { throw 'Typst version mismatch.' }
    $resource = Join-Path $root 'src-tauri/renderer'
    if (Test-Path -LiteralPath $resource) { throw 'Renderer staging directory already exists; inspect and remove it before retrying.' }
    New-Item -ItemType Directory -Path $resource | Out-Null
    $rendererStaged = $true
    Copy-Item -LiteralPath $renderer -Destination (Join-Path $resource 'typst.exe')
    Copy-Item -LiteralPath $notice -Destination (Join-Path $resource 'LICENSE')
    npm ci
    if ($LASTEXITCODE -ne 0) { throw 'npm ci failed.' }
    npm run tauri -- build --config src-tauri/tauri.windows-release.conf.json -- --locked
    if ($LASTEXITCODE -ne 0) { throw 'Installer build failed.' }
    $installers = @(Get-ChildItem -Path @('target','src-tauri/target') -Filter '*.msi' -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $_.Directory.Name -eq 'msi' })
    if ($installers.Count -ne 1) { throw 'Expected exactly one MSI; clean build output before retrying.' }
    $hash = Get-FileHash -LiteralPath $installers[0].FullName -Algorithm SHA256
    $line = $hash.Hash.ToLowerInvariant() + '  ' + $installers[0].Name
    Set-Content -LiteralPath ($installers[0].FullName + '.sha256') -Value $line -Encoding ascii
    Write-Output $line
} finally { if ($rendererStaged) { Remove-Item -LiteralPath $resource -Recurse -Force }; Pop-Location }
)][string]$TypstSha256,
    [Parameter(Mandatory=$true)][string]$TypstVersion
)
$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT') { throw 'Windows packaging requires Windows.' }
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    if (-not (Test-Path -LiteralPath 'package-lock.json' -PathType Leaf)) { throw 'Committed npm lockfile required.' }
    if (-not (Test-Path -LiteralPath 'src-tauri/Cargo.lock' -PathType Leaf) -and -not (Test-Path -LiteralPath 'Cargo.lock' -PathType Leaf)) { throw 'Committed Cargo lockfile required.' }
    if ((node --version) -ne 'v22.16.0') { throw 'Expected Node 22.16.0.' }
    if ((npm --version) -ne '10.9.2') { throw 'Expected npm 10.9.2.' }
    if ((rustc --version) -notmatch '^rustc 1\.92\.0 ') { throw 'Expected Rust 1.92.0.' }
    npm ci
    if ($LASTEXITCODE -ne 0) { throw 'npm ci failed.' }
    npm run tauri -- build --config src-tauri/tauri.windows-release.conf.json -- --locked
    if ($LASTEXITCODE -ne 0) { throw 'Installer build failed.' }
    $installers = @(Get-ChildItem -Path @('target','src-tauri/target') -Filter '*.msi' -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $_.Directory.Name -eq 'msi' })
    if ($installers.Count -ne 1) { throw 'Expected exactly one MSI; clean build output before retrying.' }
    $hash = Get-FileHash -LiteralPath $installers[0].FullName -Algorithm SHA256
    $line = $hash.Hash.ToLowerInvariant() + '  ' + $installers[0].Name
    Set-Content -LiteralPath ($installers[0].FullName + '.sha256') -Value $line -Encoding ascii
    Write-Output $line
} finally { Pop-Location }
