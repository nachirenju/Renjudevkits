# renju-wasm

`WasmSession::new()`／`command(request_json)`だけのwasm-bindgen adapter。各インスタンスは独立したrenju-sessionを所有します。JSでは直接生成より`createWasmSdk()`を使用してください。

[ビルド・起動](../../README.md)／[API](../../docs/09-frontend-api.md)。wasm-bindgen crate／CLIは0.2.128で一致させます。外部process／ファイルシステム依存なし。自作コードはMITです。
