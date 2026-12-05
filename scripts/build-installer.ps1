param([string]$PrimlaEngine)

$ErrorActionPreference = 'Stop'
$engine = if ($PrimlaEngine) {
    $file = Get-Item -LiteralPath $PrimlaEngine
    if ($file.PSIsContainer -or $file.Extension -ne '.exe') {
        throw 'PrimlaEngine must point to the primla-vct.exe binary'
    }
    $file.FullName
}
$root = Split-Path $PSScriptRoot -Parent
$previousTarget = $env:CARGO_TARGET_DIR
Push-Location $root
try {
    # build-wasm.ps1 uses the workspace's conventional target path.
    $env:CARGO_TARGET_DIR = $null
    npm run build:wasm
    if ($LASTEXITCODE -ne 0) { throw 'WASM build failed' }
    npm run build
    if ($LASTEXITCODE -ne 0) { throw 'Frontend build failed' }
    # Isolate Tauri's static-CRT linker settings from workspace doctests.
    $target = if ($engine) { 'target/installer-vct' } else { 'target/installer' }
    $env:CARGO_TARGET_DIR = Join-Path $root $target
    $config = 'src-tauri/tauri.installer.conf.json'
    if ($engine) {
        New-Item -ItemType Directory -Path $env:CARGO_TARGET_DIR -Force | Out-Null
        $installerConfig = Get-Content -Raw (Join-Path $root "examples/basic-viewer/$config") | ConvertFrom-Json
        $installerConfig.bundle.resources | Add-Member -NotePropertyName $engine -NotePropertyValue 'primla-vct.exe'
        $config = Join-Path $env:CARGO_TARGET_DIR 'tauri.primla.conf.json'
        $json = $installerConfig | ConvertTo-Json -Depth 12
        [System.IO.File]::WriteAllText($config, $json)
    }
    Push-Location 'examples/basic-viewer'
    try {
        & (Join-Path $root 'node_modules/.bin/tauri.cmd') build --config $config --bundles nsis -- --locked
        if ($LASTEXITCODE -ne 0) { throw 'Installer build failed' }
    } finally { Pop-Location }
    $installer = Get-ChildItem -LiteralPath (Join-Path $env:CARGO_TARGET_DIR 'release/bundle/nsis') -Filter '*-setup.exe' | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if (-not $installer) { throw 'Installer output missing' }
    $release = if ($engine) { 'releases/pc-transfer-vct' } else { 'releases/pc-transfer' }
    $output = Join-Path $root $release
    New-Item -ItemType Directory -Path $output -Force | Out-Null
    Copy-Item -LiteralPath $installer.FullName -Destination $output
    Copy-Item -LiteralPath (Join-Path $root 'docs/10-pc-transfer.md') -Destination (Join-Path $output 'PC-transfer-guide.md')
    Copy-Item -LiteralPath (Join-Path $root 'LICENSE') -Destination $output
    $copy = Join-Path $output $installer.Name
    $stream = [System.IO.File]::OpenRead($copy)
    $algorithm = [System.Security.Cryptography.SHA256]::Create()
    try { $hash = [System.BitConverter]::ToString($algorithm.ComputeHash($stream)).Replace('-', '').ToLowerInvariant() }
    finally { $stream.Dispose(); $algorithm.Dispose() }
    "$hash  $($installer.Name)" | Set-Content -LiteralPath (Join-Path $output 'SHA256SUMS.txt') -Encoding ascii
    Write-Output "Installer: $copy"
} finally {
    $env:CARGO_TARGET_DIR = $previousTarget
    Pop-Location
}
