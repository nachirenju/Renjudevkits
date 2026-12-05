Rust、C、C++、TypeScriptに対応しています。

## 主な依存物

- Rustの盤面・ルール（renju-core）: 既定では外部依存なし。シリアライズを有効にすると Serde が必要です。
- 棋譜・四追い・C/C++ API: Serde、serde_json、rustc-hash、web-time。C/C++のサンプルをビルドするには Rust、CMake、C++17対応コンパイラが必要です。
- TypeScript: ブラウザ版は wasm-bindgen で生成した WASM を使用します。盤面UIとデモには React 19 と React DOM 19 が必要です。デモの開発には Node.js、npm、Vite を使用します。
- オプション: 保存・検索には rusqlite（同梱ビルドの SQLite）、デスクトップ版には Tauri 2 を使用します。

License: MIT © 2026 nachirenju
