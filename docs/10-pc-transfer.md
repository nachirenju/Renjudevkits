# 自分の新しいPCへ移す

これはRenju SDK Demo（Phase 3）のWindows x64版です。SDK開発環境をインストールするものではありません。個人利用のために保存し、一般公開はしません。

## アプリを使う

1. `releases/pc-transfer`フォルダをUSB等へコピーします。
2. 新しいWindows 10／11の64bit（Intel／AMD）PCで`Renju SDK Demo_0.1.3_x64-setup.exe`を実行します。
3. 画面に従ってインストールし、スタートメニューのRenju SDK Demoから起動します。

Rust、Node.js、Visual Studioは不要です。WebView2のオフラインインストーラーを同梱し、不足時に導入します。VC++ランタイムは静的リンクする設定です。ARM専用版は作成していません。

自己利用用の署名なしインストーラーです。Windowsが発行元不明と表示する場合があります。自分で作成・保管したファイルであることと、SHA256SUMS.txtの一致を確認してください。

## 棋譜を移す

旧PCで編集中の棋譜はJSON、またはSDK拡張SGFで保存してください。画面を閉じる前に保存が必要です。インストーラー自体に自分の棋譜や編集中の状態は入りません。

保存した棋譜を別途新PCへコピーし、「JSON / SGFを開く」で読み込みます。候補手・評価値・開局情報を保持する場合はJSONまたはSDK拡張SGFを使います。標準SGFの保存では損失表示を確認してください。

## SDKの開発も続ける場合

インストーラーはデモ実行用です。今回の移行フォルダには`renju-sdk-source.bundle`（ソースとGit履歴）も保存します。新PCでGitを導入後、次の操作で復元できます。

```powershell
git clone renju-sdk-source.bundle renju_library
```

target、node_modules、生成distは含めず、新PCでREADMEの初回セットアップを行います。未コミットの変更や自分の棋譜はGit bundleには入らないため、別途保存してください。将来作り直す場合も、変更をコミット後に`git bundle create releases/pc-transfer/renju-sdk-source.bundle --all`でバックアップを更新します。

## 再作成

SDKルートで`npm ci`後に`npm run build:installer`を実行します。ビルドPCではRust、WASMターゲット、wasm-bindgen 0.2.128、Visual Studio C++ Build Toolsが必要です。ビルド時には公式ツールやWebView2のダウンロードにネット接続を使います。

設定は`tauri.installer.conf.json`に分離。既存の開発用設定と通常のworkspaceテストへ静的CRT設定を持ち込みません。出力はGitに含めません。

方式の根拠: [Tauri公式Windows installer](https://v2.tauri.app/distribute/windows-installer/)。ライセンス方針はdocs/licensing.mdを維持します。

### Primla VCT探索を同梱する場合

Primlaの作業フォルダで次を実行し、Windows用のリリースEXEを作成します。

```powershell
cargo rustc --release --locked -p vct-ui-core --bin primla-vct -- -C target-feature=+crt-static -C strip=symbols
```

SDKルートでEXEを指定してインストーラーを作成します。

```powershell
npm run build:installer -- -PrimlaEngine vc3solver\target\release\primla-vct.exe
```

出力先は `releases/pc-transfer-vct` です。インストーラーには探索専用EXEを同梱します。連珠の局面を開くと「VCT探索（Primla）」から手番側のVCTをオフラインで探索できます。読み筋は検証済みの結果に表示されます。

## 検証の記録

### 0.1.3 共通データ・画像出力追加版

生成した最終版0.1.3のNSISを一時フォルダへインストールし、実WebView2から既存棋譜・探索、PNG画像クリップボードの640×640読み戻し、作業保存・previousバックアップを確認しました。検証後のアンインストールも成功しています。ソースバックアップとチェックサムを最新版へ更新しました。

局面パッケージ、問題・解答の規格、編集Undo／Redo、作業状態と1世代前バックアップ、メモリ内局面検索、PNG／SVGの画像保存とPNGクリップボードを追加。画像保存とコピーは別操作です。仕様はdocs/13-portable-workspace-images.md。従来のSDK JSON／SGFは変更していません。0.1.2はreleases/archive/0.1.2へ保存。


### 0.1.2 Threat・VCF・余詰VCF追加版

Threat検出、通常VCF、独立したVCF（余詰）の選択・プレビューを追加。深さ・時間・列挙件数の上限、中止、盤面revision照合を備えます。詳細はdocs/12-tactics.md。棋譜schemaと旧棋譜は変更していません。

生成した0.1.2をSDK配下の一時フォルダへインストールし、実WebView2経由でThreat・通常VCF・余詰の別探索、手順選択、中止と既存機能を確認しました。検証後のアンインストールも成功。0.1.1はreleases/archive/0.1.1に保存しています。


### 0.1.1 連形検出追加版

五連・棒四・四・活三・二連のライン表示を追加したデモです。初回版と区別するためデモのversionを0.1.1へ更新。SDKのAPIは追加のみで、棋譜schemaは変更していません。再作成時の長い圧縮待ちを減らすため、NSISの圧縮は公式に対応するzlibへ変更しました。WebView2のオフライン同梱、private・個人利用、署名なしの方針は継続します。

生成物は218,477,451 bytes（約208.36MiB）。このインストーラーで実インストールし、展開されたrelease exeのRust IPC、従来の基本操作と五種類のライン・個別／全表示を検証して成功。続けて付属アンインストーラーによる削除も成功しました。検証PCにはWebView2が導入済みで、未導入の別PCでの実動作は未検証です。

旧0.1.0のインストーラーと当時のソースbundleは`releases/archive/0.1.0`へ保管。移行には`releases/pc-transfer`の0.1.1と更新済みソースbundleを使ってください。SHA-256は同フォルダのSHA256SUMS.txtで照合できます。

### 0.1.0 初回作成時

2026-11-17: Rustテスト33件、fmt、clippy、TypeScript型検査、TSテスト6件、WASM／frontend buildが成功。Windows releaseビルドとNSIS生成が成功しました。インストーラーは220,332,570 bytes（約210.13MiB）。

専用の`test-output/installer-smoke`へサイレントインストールし、展開されたrelease exeとLICENSEを確認。実WebView2とRust IPCで着手、Undo／Redo、自由配置、研究例、コメント、ExportLoss、JSON入力、SGF往復、複数セッションを検証し成功。その後、付属アンインストーラーでテストアプリを削除し成功しました。検証スクリプトは`scripts/verify-installer.ps1`です。

exeの依存DLLにVCRUNTIME140等がないことをdumpbinで確認しました。このPCにはWebView2が既にあるため、「WebView2未導入の新PCでの実インストール」「完全なオフライン環境」「別PC実機」は未検証です。オフライン用WebView2はセットアップへ同梱しています。署名は付けていません。

作成環境のWindows PowerShellでGet-FileHashが使えなかったため、再作成スクリプトのSHA-256生成は.NET APIへ変更し、成果物の照合ファイルを生成しました。手順書のコピー先はPowerShellの文字コード差に依存しないASCIIファイル名です。

既存アプリの書き込みは行っていません。11月13日の既存ソース指紋との比較では、YixinGUIの11月16日更新ファイル等に差分を検出したため、161件一致とは報告しません。元台帳は変更せず、この作業の変更対象はSDK内だけです。
