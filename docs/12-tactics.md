# Threat・通常VCF・VCF（余詰）

2026-11-17追加。外部エンジンを起動しない、Rust内の局所探索です。Phase 4のエンジン通信は含みません。

## 意味とAPI

| 操作 | Rust AnalysisKind | TypeScript | 結果 |
|---|---|---|---|
| 通常VCF | Vcf | sdk.findVcf(options, signal?) | pv: 1本の勝ち手順 |
| Threat | Threats | sdk.detectThreats(options, signal?) | threats: 座標列 |
| VCF（余詰） | VcfVariations | sdk.findVcfVariations(options, signal?) | variations: 複数の手順列 |

余詰はVCFの`variations_with_cancel`、`solve_all_at`、`verify_all_move`を基準にします。同じ初手でも先で分岐する手順を残します。通常VCFのpvとは別の結果欄です。全応手に勝てる攻撃だけを採用するAND/OR探索で、一つでも有効な防御が残ればその攻撃を棄却します。「すべて」は指定深さ・候補生成方式における列挙を指し、任意の連珠の勝ち方を完全列挙する意味ではありません。

Threatはviewerの定義を採用します。合法で四・五連・活三を作らない手を仮置きし、**同じ攻め側がもう一度打つ**とVCFがある点です。間の相手の着手を探索していないため、相手の介入に対する必勝証明ではありません。一般的な全脅威・VCT検出とは区別します。オレンジ色のTで描画します。

VCF手順の終端は五連、棒四、合法な防御がない四などの証明済み勝ち形です。最後の五連完成まで全部の手を含むとは限りません。余詰の一覧は短い手順から並べますが、partialの一覧を最短・全解と呼びません。

```ts
const report = await sdk.findVcfVariations({
  attacker: 'Black', maxDepth: 15, timeLimitMs: 1000, maxVariations: 128,
});
// Rust sessionが盤面の正本。探索結果を着手として自動適用しない。
// React: <RenjuBoard ... analysis={report} variationIndex={0} replayLength={3}/>
sdk.cancelAnalysis(); // またはAbortSignalを渡す
```

Rust: `renju_tactics::analyze(&position, kind, &SearchOptions::default(), Arc<AtomicBool>) -> Result<AnalysisReport, String>`。盤面、手番、着手合法性はrenju-coreを利用し、公開core APIの変更はありません。攻め側は明示指定またはPositionの手番を使い、石数から推測しません。解析で元Positionを変更しません。

SearchOptions: maxDepth=31 (1..225)、timeLimitMs=1000 (1..30000)、maxVariations=128 (1..512)、mode=fast / shortest（通常VCF向け）。Threatは次の自分の手番からのVCF深さ。余詰は全候補列挙のためmodeは使いません。Renjuのみ対応し、他ルール・既に勝ち形のある盤面・不正オプションを拒否します。開局規定の進行は探索対象外です。

status: 通常VCFはfound / notFound / incomplete / timeout / cancelled。Threatはcomplete / partial / cancelled。余詰はfound / notFound / partial / cancelled。notFoundは指定された深さ内の未発見であり、無制限の不詰証明ではありません。partialは時間、個別probeの上限、深さ、件数などで未完了。余詰は上限に達した時点で保守的にpartialにし、根の攻撃を全応手について証明できた手順だけを返します。未証明の途中手順は返しません。

## transportと描画

renju-sessionの`analyze_json`はrevision付きPositionを受け、sessionを変更せず解析します。WASMの`analyze_tactics`、Tauriの`renju_analyze` / `renju_cancel_analysis`が同じJSONを使用。NodeIdと同様、revisionは文字列です。ブラウザは専用Workerへ解析を移し、中止時にWorkerを終了します。WASM配信時は`/wasm/tactics-worker.js`も必要です（URLはcreateWasmSdkで指定可能）。ネイティブはspawn_blockingとAtomicBoolで協調中止し、sessionのMutexを探索中保持しません。同時ジョブは最大4。計算中のcore判定などは中止フラグの次回確認まで続く場合があります。

TSはSDK queueで盤面を取得し、結果受信時のrevisionを照合します。盤面が変われば結果を拒否。Demoは盤面変更時に探索を中止し、表示を消します。RenjuBoardもrevision不一致のoverlayを描画しません。盤面UIは探索・禁手判定をせず、Rust結果を既存の8対称座標表で表示するだけです。プレビューの石は青い破線・手順番号付きで、sessionの棋譜や石には加わりません。

## 再利用・差分と根拠

viewerの`src/vcf/solver.rs`, `VCF.rs`, `VCFThreat.rs`を再利用。VCTとその外部依存の接続は製品コードへ含めません。VCFから全変化の列挙2メソッドを移植し、viewer由来の盤・候補・防御・キャッシュへ接続しました。別の盤面実装を複製しません。viewerのFastは深さを探索順の目安にしていたため、SDKではsolve_atに明示的な深さ上限を追加しました。旧独自禁手判定をcoreへのbridgeへ置換。配置済み黒石は一旦取り除いて既存Position.forbiddenへ渡します。

参照原本とSHA-256は`crates/renju-tactics/tests/reference/`に保存。viewer_solver.rsはテスト用にVCTの接続だけを除去、creator_baseline.rsはimportのscope変更とアプリ固有テストの除去だけを行った比較用実装です。原本は別ファイルで保存しており、変更済みファイルを原本と称しません。比較元の判定一致は独立した正しさの証明ではありません。

独立に説明できる人工局面の期待値:

* 黒E8,F8,G8,H8: D8/I8で五連。通常VCFは片方、余詰は両方。8対称でも2手順。
* 黒E8,F8,G8,H10,H9、白D8: H8→白I8→黒H11/H7の3手で棒四。最大深さ1では発見として返さない。
* 黒E8,F8,H10,H9、白D8: G8は四・活三を作らず、次の黒手番に上のVCFがあるThreat。

publicのvcf.sgf/threats.sgf/vcf-variations.sgfはこの人工研究配置で、実対局の着手順を捏造したものではありません。既存の棋譜形式や元ファイルの変更はありません。実戦全局面で探索の完全性を検証したとは主張しません。既存coreの603×8禁手回帰は引き続き別途実行します。

## 引き継ぎ

VCT、無制限の全解列挙、棋譜への自動追記、Gomokuへの拡張、外部エンジンは未対応。時間上限は協調的で、OSレベルの厳密な実時間保証ではありません。大きな研究配置はpartialになり得ます。履歴データには解析結果を自動保存しません。実装の来歴・ライセンス未確定事項はlicensing.mdを継続してください。

## 検証結果（0.1.2）

* `cargo build --offline --workspace`、`cargo test --offline --workspace`成功。59件とdoc-test 3件、計62件。既存の603局面×8方向禁手回帰を含みます。tactics 21件のうち16件は参照版／採用版の既存Threatテストをそれぞれ実行したものです。
* `cargo fmt --all -- --check`、`cargo clippy --offline --workspace --all-targets -- -D warnings`成功。出所原本の改行は意図的に変更せず、rustfmt対象から除外しています。
* `npm run typecheck`、`npm run build`、`npm test`成功。TS 9件。通常VCFと余詰の実WASM／native結果一致、壊れた結果、古いrevision、解析中の着手、事前中止を検証。
* `npm run test:browser` 10件成功。追加のtactics 2件は8方向のThreat／VCF overlay位置確認を加えて再実行し、成功。余詰切り替え、件数上限、Worker中止、解析中の編集、プレビューで石を変更しないことを確認しました。
* `npm run build:installer`成功。0.1.2のNSISを`verify-installer.ps1`で一時インストールし、実WebView2からRust IPC、Threat、通常VCF、余詰切り替え、中止を確認。その後アンインストール成功。スクリーンショット`test-output/native-{vcf-variations,threats}.png`も目視確認。
* `node scripts/verify-tactics-sources.mjs`成功。今回採用した参照元6ファイルと保存原本のSHA-256一致。元のviewer／VCFソースへ書き込む処理はありません。

環境のファイルシステムによりRust incremental cacheのhardlinkが使えずcopyへfallbackする警告がありました。ビルド・テスト・clippyは成功しています。クリーンな別PCの未導入WebView2導入経路やWindows以外のインストールは今回の実機試験範囲外です。
