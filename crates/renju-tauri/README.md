# renju-tauri

Tauri 2の`renju_command`／`renju_close_session`と`SessionStore`。セッションIDごとの独立状態を管理します。core／recordへTauri依存を持ち込みません。

[登録・導入](../../docs/09-frontend-api.md)／[Windowsサンプル](../../examples/basic-viewer/src-tauri/src/main.rs)。`createTauriSdk()`から呼び、不要になったらdisposeします。上限128。`examples/wire.rs`はWASM/native比較用JSON-lines probeです。

自作コードはMITです。第三者依存物の条件は[ライセンス監査](../../docs/LICENSE_AUDIT.md)を参照してください。
