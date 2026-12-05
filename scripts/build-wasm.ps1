$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot -Parent
Push-Location $root
try {
  cargo build --locked --target wasm32-unknown-unknown -p renju-wasm --release
  if($LASTEXITCODE -ne 0){throw 'WASM build failed'}
  wasm-bindgen --target web --out-dir examples/basic-viewer/public/wasm target/wasm32-unknown-unknown/release/renju_wasm.wasm
  if($LASTEXITCODE -ne 0){throw 'wasm-bindgen failed; CLI must match locked wasm-bindgen 0.2.128'}
  Copy-Item -LiteralPath crates/renju-wasm/tactics-worker.js -Destination examples/basic-viewer/public/wasm/tactics-worker.js
} finally {Pop-Location}
