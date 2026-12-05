# C++／CからRenju SDKを利用する

`renju-ffi` は、Rustの対局・研究セッションと戦術探索をネイティブライブラリとして提供します。C++17の `renju.hpp` はメモリ解放を自動化し、Cの `renju.h` は同じABIを公開します。SDKをアプリに組み込むだけなら、ビルド済みライブラリとヘッダーを利用できます。

リポジトリのルートで実行します。WindowsではRustのMSVCターゲットとVisual StudioのC++ビルドツールを使います。

```powershell
cargo build --release -p renju-ffi
cmake -S examples/cpp -B target/cpp-example
cmake --build target/cpp-example --config Release
ctest --test-dir target/cpp-example -C Release --output-on-failure
```

Windows MSVCの成果物は `target/release/renju_ffi.dll` と `renju_ffi.dll.lib` です。コンパイラには `crates/renju-ffi/include`、リンカーにはインポートライブラリを指定し、実行時にはDLLを自分の実行ファイルと同じフォルダに置きます。CMakeサンプルはDLLを自動コピーします。ビルド成果物の置き場所を変えた場合は `-DRENJU_LIBRARY_DIR=<ディレクトリ>`、ヘッダーを移動した場合は `-DRENJU_INCLUDE_DIR=<ディレクトリ>` を指定します。呼び出し側とライブラリのCPUアーキテクチャを揃えてください。Linux/macOSは対応するRustターゲットの共有ライブラリを使う構成です。

```cpp
#include "renju.hpp"
#include <iostream>

int main() {
    renju::Session game;
    std::cout << game.command(
        R"({"revision":null,"operation":{"command":"loadNotation","text":"h8i9j10"}})");
}
```

- `Session::command` はUTF-8 JSONの要求を送り、JSON応答を返します。`ok` と `error` を確認し、成功時の `snapshot` と `data` をアプリ側で使います。対局、禁手、連形、自由配置、8対称の座標テーブル、棋譜ツリー、SGF、作業保存のコマンドは共通セッションの仕様に従います。[コマンドと応答](09-frontend-api.md)
- `session.find_vcf()` は現在局面の四追いを既定の探索条件（手番側、最大深さ31、制限1000ms）で実行します。Cでは `renju_session_find_vcf` を呼び出し、戻り文字列を `renju_string_free` で解放します。この関数を利用するにはヘッダーとDLLを一緒に更新してください。
- 探索条件を指定する場合、`renju::analyze` はスナップショットの `revision` と `position` を使い、`{"revision":"…","position":{…},"kind":"vcf","options":{}}` の形式で呼び出します。`kind` は `vcf`、`threats`、`vcfVariations` です。どちらも同期呼び出しです。UIアプリではワーカースレッドで実行し、表示前に `report.revision` を照合してください。[探索仕様](12-tactics.md)
- `revision` と `NodeId` は文字列のまま扱います。`revision:null` は照合を省く指定です。同じセッションへの操作は呼び出し側で直列化できます。別のセッションは独立しています。
- C APIでは `renju_abi_version()` でABI 1を確認できます。入力長は末尾NULを含まないバイト数です。戻り文字列は `renju_string_free`、セッションは `renju_session_free` で解放します。不正UTF-8等のABIエラーはNULL、コマンドエラーは `ok:false` で返ります。C++ラッパーはABIエラーを例外にします。

C++側の画面描画、画像生成、クリップボード、SQLite永続化、外部VCTの接続、探索の途中キャンセルは、このABIの対象外です。C++アプリはセッションのスナップショットから描画できます。アダプターの自作コードはMITで、依存ライブラリはそれぞれのライセンスに従います。[MIT本文](../crates/renju-ffi/LICENSE-MIT) [ライセンス監査](LICENSE_AUDIT.md)
