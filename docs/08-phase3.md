# Phase 3 実装報告

2026-11-13。Phase 2承認後、React盤面・TypeScript facade・WASM／Tauri接続と共通デモを実装。Phase 4へは進みません。使い方は[README](../README.md)、公開仕様は[API文書](09-frontend-api.md)。

## 調査・再利用

| 参照 | 確認結果と採用 |
|---|---|
| renju_viewer | coreの座標・D4番号・禁手判定を引き続き使用。GUIの盤面所有や旧hashは取り込まない |
| `YixinGUI\src\Board.tsx` | SVG、15路の線・星・石・番号・最後の印・座標・注釈。invokeや対局phase、統計が同居するため、描画方針を再利用してprops入力へ分離 |
| `ankirenju\src\Board.tsx` | pointer移動でタップ取消、縦スクロール、タッチ／マウス兼用の方針を再利用。y上向きの式は採用せずviewer基準へ適合 |
| Phase 1 core | 座標、Game、BoardEditor、inspect、forbidden_points、Symmetryの正本。TSへ移植しない |
| Phase 2 record | 既存の安定IDツリー、replay、JSON、SGF、ExportLossをそのまま呼ぶ。独自parser／ツリーを追加しない |

既存Reactコンポーネントの全体コピーではなく、再利用可能なSVG表現と入力取消方針を共通化しました。旧アプリ固有状態、エンジンinvoke、暗記カードの採点処理は持ち込みません。新UIも現行GPL暫定運用で、clean-roomやGPL-freeとは表示しません。

## 構成・依存

```text
React demo ── @renju/ui（描画・入力）
           └─ @renju/sdk（queue・検証・共通API）
                  ├─ renju-wasm ─────┐
                  └─ renju-tauri ────┤
                             renju-session（command/DTO）
                                  ├─ renju-record ─┐
                                  └─ renju-core ───┘
```

sessionはGUI／OS非依存。TauriのMutexとセッションmapはadapterだけにあります。WASMは外部exe・ファイルAPIに依存しません。React盤面はTauriをimportせず、両デモは同じmain.tsxです。npm packageはprivate、ローカルsource exportです。

sessionの操作はclone上で実行し、replayと描画DTO検証を終えてからcommit。失敗しても盤面／カーソル／revisionを変更しません。TSはセッション内を直列化し、Rustもrevision前提を検証します。購読・解放、同時WASM初期化の共有、独立セッションを実装。巨大NodeIdは文字列を維持します。

## 既存Rust APIへの最小追加

- core `MoveEffect`にoptional serde derive。既存のルール・判定結果は変更なし。
- core `Game::can_redo()`を追加。DTOのredo可否をcoreの履歴から取得するため。
- record `ReplayReport::game_status: Option<MoveEffect>`を追加。最後の合法Game状態を表示し、UIの勝敗再判定を避けるため。構造体リテラルを外部で生成するコードには字段追加が必要だが、通常のreplay呼出はそのまま。
- record `decode_sgf_point()`を既存内部decoderの薄い公開関数として追加。raw注釈をsessionへ投影するときの座標処理を重複させないため。

JSON schemaVersion、座標、NodeId/counter、局面キー、SGF XSDKの意味は変更していません。新しいsdkBoard注釈はPhase 2のextensions内へ保存するので、未知情報保持の仕組みを利用できます。

## デモ

通常着手、勝敗、禁手、番号、戻る／進む、回転／反転、表示サイズ・色、readonly／play／setup／annotate、自由配置・削除、ラベル・矢印追加、分岐選択・追加・削除・主変化変更、注釈ノード、コメント編集に対応。

対局からsetup／annotateへ切替時は、RustのconvertToRecordで着手履歴・現在位置・Redo先を保った研究棋譜へ変換します。この追加APIは、JSON再読込でカーソルがrootへ戻る問題を解消するために設けました。新規対局と新規研究棋譜は明示ボタンです。候補手・評価値は保存データを表示するもので、解析結果を生成しません。

標準SGFとSDK拡張SGFを別ボタンにし、ExportLoss一覧と出力内容を確認後、新規ダウンロード。元ファイルを上書きしません。Structuralは診断を表示し、StrictGame失敗時は選択を維持。初期化失敗はエラーと再試行を表示します。

## テストと根拠

- Rust: Phase 1の7件（既存603局面×8方向含む）、Phase 2単体2＋統合17、Phase 3 session統合4、doc-test3、合計33件。既存期待値の由来はPhase 1・2報告を継承。
- TS: 実WASMとnativeのSessionStoreに同じ操作列を与え、snapshot・ツリー・JSON／SGF・エラーを含む全Responseを等値比較。これはadapter整合性の試験で、ルールの独立証明ではありません。
- TS: 非同期queue、独立セッション、同時の初回WASM初期化、解放、初期化失敗、古い結果、座標／DTO、2^53超のNodeIdとallocatorを検証。
- Edge実機: 全225交点×8方向のSVG位置と入力逆変換、石・番号・最終手・候補・禁手・ラベル・矢印の追従、readonlyのマウス／右クリック／touch pointer／keyboard抑止、drag／cancel、2盤面の独立性。
- Edge実機: デモ着手・Undo／Redo・setup削除、分岐・主変化・コメント、JSON入力、不正ファイル、XSDK SGFの実ダウンロードと再読込、標準SGFのExportLoss、Structural／StrictGame、390px画面の実touch入力と勝敗表示。
- Windows実機: ビルドしたexeを起動し、WebView2の実画面とTauri IPCで着手・Undo／Redo・setup、研究例・コメント・ExportLoss・JSON入力、SGF往復、2セッションの独立性を検証。通常ブラウザだけをTauri版と見なしていません。

テスト資料は`crates/renju-session/tests/session.rs`、`tests/sdk.test.ts`、`tests/browser`、`scripts/verify-native.*`。デモfixtureは`demo_fixture.rs`からSDK自身で生成した人工棋譜。架空評価値と開局データは保存／描画検証用で、実エンジンや開局合法性の期待値ではありません。SGF禁手例はcoreの三三例をそのまま使用。Phase 2の実Yixin SGF fixtureの互換性テストも再実行します。

最終結果: `cargo build --locked --workspace`、`cargo test --locked --workspace`（33件）、`cargo fmt --all -- --check`、`cargo clippy --locked --workspace --all-targets -- -D warnings`、wasm32 release build＋wasm-bindgen、TS型検査、Vite production build、TSテスト6件、Edgeテスト6件、Windowsネイティブ検証が成功。hard-link不能時にcopyへ切り替わる環境由来のCargoキャッシュ警告はあり、clippyコード警告はありません。元XMLのSHA-256と既存ソース161件の指紋も再確認しました。

実行手順はREADME。ブラウザテストはEdgeを実際に起動。ネイティブ試験はスクリプト内だけWebView2のdebug portを有効にし、終了後processを停止します。スクリーンショットはignoredなtest-outputへ出力し、画面も確認しました。

## ビルド上の調整

Tauri 2.12／tauri-build 2.7の既定static VC runtimeがworkspaceのdoc-test検索パスへダミーmsvcrt.libを追加し、core doc-testのlinkを妨げました。サンプルのbuild.windows.staticVCRuntimeをfalseに設定し、通常の動的ランタイムで統一。SDK本体や第三者ソースを変更せず解消しました。配布用のランタイム同梱・installerは将来別途検証します。

Viteのpublic内の生成済みJSに対するtransformを避けるため、開発サーバーで既知のWASM資産2ファイルだけを配信する小さなmiddlewareを追加。productionは通常のpublicコピーです。

## 制約・Phase 4への引継ぎ

- Windows＋Edge／WebView2を検証。Android、iOS、macOS／Linuxのネイティブ起動、他ブラウザ、実タッチ端末、スクリーンリーダー製品は未検証。touchはEdgeのタッチ対応contextで試験。
- Windows版はJSON入力とexport内容を検証。OS保存ダイアログや配布installerの検証は未実施。ブラウザでの実ダウンロードは検証済み。
- SDKはJSON／SGFのみ。SGF方言や未知情報の扱いはPhase 2の制約を継承。複数局collectionはTSのindexで選べるが、デモのファイル入力は先頭局。
- raw SGFの全注釈・圧縮範囲の視覚化は未実装。元rawは保持。sdkBoardは現在の型に合わない座標等を拒否。
- UIは注釈の追加を実装し、削除・一括編集はupdateAnnotationで可能。候補手・評価値の専用編集画面は未実装。
- 大規模棋譜の描画virtualization、snapshot差分、全禁手の計算cache、session transactionの最適化は未実施。現在は正確性と共有境界を優先。
- session上限128、64MiB request、ゲームexportの仮RecordIdはgame-export。保存アプリは独自RecordId運用を決める。
- Engine由来の候補手／Evaluationは既存Annotationsと同じ型へ入れられる。Phase 4ではOS process・cancel・timeoutをcore外へ追加し、async解析結果にはsessionIdとrevisionを関連付ける。UIへの直接盤面変更や、Tauri mutexを長時間保持する探索は避ける。
- LIB／DB、converter、SQLite、開局進行・合法性、LLM実行依存は追加していません。ライセンス未確定事項は維持し、個人開発の停止理由にはしていません。

既存ソース161ファイルの指紋一致を確認。変更はSDK作業フォルダ内のみ、元棋譜・既存アプリ・ライセンス表示は維持。Gitはローカルcommitのみ、remote登録・pushなし。
