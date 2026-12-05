# Renju SDK Demo

[ルートの起動手順](../../README.md)でWASMを生成し、`npm run dev`でブラウザ版を起動します。`npm run build`→`cargo run --locked -p renju-sdk-demo`でWindows版。同じReact画面を使用し、右上に接続先を表示します。

「研究例を開く」のfixtureはSDKで作った人工棋譜です。表示サンプルの評価値は実解析ではありません。JSON／SGF保存は確認後の新規ダウンロードで、元ファイルを上書きしません。

`test.html`／`src/board-probe.tsx`は開発時の入力検証専用で、production入口には含めません。`public/demo.json`の再生成:

```powershell
cargo run --locked -p renju-session --example demo_fixture | Set-Content -Encoding utf8 examples/basic-viewer/public/demo.json
```

[機能と制約](../../docs/08-phase3.md)／[APIとprops](../../docs/09-frontend-api.md)。
