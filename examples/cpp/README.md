# C++ console example

このサンプルはRenju SDKのC++17 APIからセッションを作成し、盤面と棋譜を操作します。Xは黒、Oは白です。

リポジトリのルートで実行します。WindowsではRustのMSVCターゲット、Visual StudioのC++ビルドツール、CMakeが必要です。

```powershell
cargo build --release -p renju-ffi
cmake -S examples/cpp -B target/cpp-example
cmake --build target/cpp-example --config Release
ctest --test-dir target/cpp-example -C Release --output-on-failure
target/cpp-example/Release/renju_cpp_example.exe
```

入力欄に `h8i9j10` のような文字棋譜を入力すると、空盤から読み直して表示します。`undo`、`redo`、`sgf`、`patterns`、`quit` も利用できます。SGFと連形の結果はJSONで表示します。

`e8d8f8a1g8a2h10b1h9b2` を入力したあとに `vcf` と入力すると、現在局面の四追いを探索します。JSONの `report.status` が `found` の場合、`report.pv` が勝ち筋です。この例の初手はH8です。

`--check` は文字棋譜、着手判定、Undo／Redo、SGF入出力と、この局面の四追いを確認します。

サンプルは追加のJSONライブラリを必要としないよう、SDKが返す固定形式のセル配列だけを表示用に読み取ります。実際のアプリではJSONパーサーで応答の `ok`、`error`、`snapshot`、`data` を扱ってください。APIやライブラリの配置は[C++ APIの説明](../../docs/14-cpp-api.md)を参照してください。
