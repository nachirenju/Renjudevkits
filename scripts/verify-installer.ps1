param([string]$InstallerPath)
$ErrorActionPreference = 'Stop'
$root = [System.IO.Path]::GetFullPath((Split-Path $PSScriptRoot -Parent))
if (-not $InstallerPath) {
    $InstallerPath = (Get-ChildItem -LiteralPath (Join-Path $root 'releases/pc-transfer') -Filter '*-setup.exe' | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName
}
if (-not $InstallerPath -or -not (Test-Path -LiteralPath $InstallerPath)) { throw 'Installer missing' }
# A separate test install must never replace a user's existing installation.
$existing = @(Get-ItemProperty 'HKCU:/Software/Microsoft/Windows/CurrentVersion/Uninstall/*' -ErrorAction SilentlyContinue | Where-Object DisplayName -eq 'Renju SDK Demo')
if ($existing.Count -gt 0) { throw 'Existing Renju SDK Demo installation found; test skipped to preserve it' }
if (Get-Process -Name 'renju-sdk-demo' -ErrorAction SilentlyContinue) { throw 'Renju SDK Demo is already running; preserving the existing session' }
$installRoot = [System.IO.Path]::GetFullPath((Join-Path $root 'test-output/installer-smoke'))
if (-not $installRoot.StartsWith($root + [System.IO.Path]::DirectorySeparatorChar, [System.StringComparison]::OrdinalIgnoreCase)) { throw 'Test target outside workspace' }
$exe = Join-Path $installRoot 'renju-sdk-demo.exe'
if (Test-Path -LiteralPath $exe) { throw 'Previous test files exist; inspect them before retrying' }
$installed = $false
try {
    $process = Start-Process -FilePath $InstallerPath -ArgumentList "/S /D=$installRoot" -WindowStyle Hidden -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "Installer failed: $($process.ExitCode)" }
    $installed = $true
    if (-not (Test-Path -LiteralPath $exe)) { throw 'Installed executable missing' }
    if (-not (Test-Path -LiteralPath (Join-Path $installRoot 'licenses/LICENSE'))) { throw 'Installed license missing' }
    & (Join-Path $PSScriptRoot 'verify-native.ps1') -ExecutablePath $exe
    if ($LASTEXITCODE -ne 0) { throw 'Installed app verification failed' }
    Write-Output 'Installed release application passed native smoke test.'
} finally {
    if ($installed) {
        $uninstaller = Join-Path $installRoot 'uninstall.exe'
        if (-not (Test-Path -LiteralPath $uninstaller)) { throw 'Uninstaller missing; inspect test installation' }
        $process = Start-Process -FilePath $uninstaller -ArgumentList "/S _?=$installRoot" -WindowStyle Hidden -Wait -PassThru
        if ($process.ExitCode -ne 0 -or (Test-Path -LiteralPath $exe)) { throw 'Test uninstall failed' }
        Write-Output 'Test application uninstalled; saved user records were not touched.'
    }
}
