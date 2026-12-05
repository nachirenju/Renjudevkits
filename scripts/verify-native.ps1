param([string]$ExecutablePath, [string]$TestScript = 'scripts/verify-native.mjs', [switch]$Interactive)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
Push-Location $root
$previousArguments = $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS
try {
    # Refuse to attach to an already-running browser or another application's port.
    $portProbe = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, 9223)
    try { $portProbe.Start() } finally { $portProbe.Stop() }
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=9223'
    if (-not $ExecutablePath) { $ExecutablePath = Join-Path $root 'target/debug/renju-sdk-demo.exe' }
    if ($Interactive) { $demo = Start-Process -FilePath $ExecutablePath -WindowStyle Normal -PassThru }
    else { $demo = Start-Process -FilePath $ExecutablePath -WindowStyle Hidden -PassThru }
    node $TestScript
    if ($LASTEXITCODE -ne 0) { throw 'Native verification failed' }
} finally {
    if ($demo -and -not $demo.HasExited) { Stop-Process -Id $demo.Id }
    $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = $previousArguments
    Pop-Location
}
