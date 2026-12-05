# @renju/sdk

Rustの共通sessionへ接続するTypeScript facade。WASMとTauriで同じ操作APIを提供します。

[API・DTO・導入](../../docs/09-frontend-api.md)／[実用サンプル](../../examples/basic-viewer/src/main.tsx)／[起動と検証](../../README.md)。

`createWasmSdk()`または`createTauriSdk()`→`subscribe(setSnapshot)`→入力を`play()`等へ送信→終了時`dispose()`。盤面、禁手、勝敗、8対称、棋譜を再実装しません。

自作コードはMITです。[来歴と制約](../../docs/LICENSE_AUDIT.md)。
