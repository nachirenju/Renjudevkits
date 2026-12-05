# renju-session

GUI／OSから独立したcommand/resultと描画DTO。`Session::execute_json()`がRustのcoreとrecordを正本として状態を更新します。WASM／Tauriで同じ実装を使用。

```rust
let mut session = renju_session::Session::default();
let response = session.execute_json(r#"{"revision":null,"operation":{"command":"play","at":[7,7]}}"#);
assert!(response.contains("\"ok\":true"));
```

[公開API・wire](../../docs/09-frontend-api.md)／[設計理由](../../docs/08-phase3.md)。失敗はtransactionを取り消し、revisionの古い要求を拒否。通常対局と研究棋譜を明示的に分けます。自作コードはMITです。
