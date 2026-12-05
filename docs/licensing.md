# ライセンス調査と分離方針

以下は調査時点の履歴です。現在のSDK自作コードのライセンスはMITで、最新の判断と第三者依存物は[ライセンス監査](LICENSE_AUDIT.md)を参照してください。

## 2026-11-17 共通データ・保存・画像出力

renju-recordのportable、sessionの作業保存・編集Undo、TSのstorageは既存core／recordのデータと再生を再利用した追加コードです。禁手・座標・8対称・棋譜ツリーの別実装はありません。画像は既存RenjuBoardをReact DOMのrenderToStaticMarkupで生成し、BrowserのCanvasでPNG化。盤面描画や探索コードを外部から新規移植していません。React DOM（MIT）は既存依存で、画像機能の入口だけ`@renju/ui/image`として分離しました。

Tauri側に公式tauri-plugin-dialog 2.8.0、tauri-plugin-clipboard-manager 2.3.2（ともにApache-2.0 OR MIT）を追加。tauriのimage-png機能とtempfile 3.27.0（MIT OR Apache-2.0）を利用します。主な推移依存はrfd（MIT）、arboard（MIT OR Apache-2.0）、image（MIT OR Apache-2.0）等。これらはnative adapterの依存で、core／record／WASMへOS処理をリンクしません。現lockの全registry依存のmanifest申告は[一覧](portable-rust-dependencies.json)に保存しました。これは完全な権利監査・notice照合を保証するものではありません。

SDKは引き続き非公開・個人利用、既存GPL表示を維持。core／viewer等の未確定事項は解消済みとせず、MIT化・GPL-freeの主張は行いません。一般公開や商用配布を決めた段階で追加依存も含めて再確認します。LIB／DB parserやconverterは追加しません。

## 2026-11-17 Threat・VCF・余詰VCF

renju-tacticsはviewerのVCF/ThreatとVCFの全変化列挙からの移植・翻案です。原本とハッシュをcrates/renju-tactics/tests/reference/{provenance,creator-provenance}.jsonへ記録。VCFはmanifestのライセンス申告がなく、全来歴・許諾は未確定。SDKでのGPL-3.0表示を維持することは、元コードの権利を確定した意味ではありません。本人の非公開・個人利用という最新方針で開発を継続し、商用・一般配布時に再確認します。VCT接続は製品コードから除き、Quintet等のVCT探索依存は追加していません。VCT.rsはSDKへ複製していません。

追加する依存はweb-time 1.1.0（MIT OR Apache-2.0）、rustc-hash 2.1.3（Apache-2.0 OR MIT）。serde等の既存依存は従来どおり。TS/React/Worker/native adapterはSDKの呼び出し・描画を追加し、独自の探索・禁手を実装しません。LIB/DB parser、Rapfi本体の追加・リンクはありません。新モジュールもGPL-freeやクローズド商用配布可能とは称しません。

## 2026-11-17 連形検出と描画

core/patterns.rsはviewerのsolver.rsの四・棒四の窓走査方針を参考に座標付き結果へ適合し、禁手は既存coreを呼ぶものです。新しい第三者コード・依存は追加していません。Reactは既存SVGへ検出結果の描画だけを追加。既存viewer由来コードの未確定事項は維持し、新moduleも現行のGPL運用に含めます。clean-roomやGPL-freeとは称しません。詳細はdocs/11-pattern-lines.mdを参照。

## 2026-11-17 個人PC移行用インストーラー

本人が新PCで使うため、Renju SDK DemoのNSISインストーラーを追加。非公開・個人利用とGPL表示を維持し、LICENSEをセットアップとインストール先へ含めます。開発依存に公式`@tauri-apps/cli` 2.12.0（Apache-2.0 OR MIT）を追加。WebView2の公式オフラインインストーラーをTauri経由で同梱し、その利用条件はMicrosoftのものです。権利未確定事項を解消済みとはせず、一般公開や第三者配布の承認には使いません。

## Phase 3の追記（現行）

利用者のPhase 3承認に基づき、非公開・個人利用、現在のGPL表示を維持して開発を継続しました。coreの来歴は未確定のままで、追加許諾を推測しません。GPL-free、MIT化、クローズド配布可能との表示は行いません。以下の古い「開発保留」「GPL由来を含めない新方針」の記述は調査時点の履歴で、利用者の最新決定に優先しません。LIB／DBを本体に追加しない方針は引き続き維持。

| Phase 3モジュール | 出所・第三者依存 | 現在の扱い |
|---|---|---|
| renju-session | 今回のcommand／DTO／transaction、既存coreとrecordの呼出。serde／serde_json（MIT OR Apache-2.0） | GPL-3.0表示。core由来の未確定事項を継承 |
| renju-wasm | 今回の薄いadapter。wasm-bindgen 0.2.128（MIT OR Apache-2.0） | 同上、生成されたJS／wasmも配布時に確認 |
| renju-tauri／demo native | 今回のsession mapとcommand登録。Tauri 2.12／tauri-build 2.7（Apache-2.0 OR MIT）、WebView2等の推移依存 | 同上。OSランタイムや将来installerの再配布条件も配布時に確認 |
| @renju/sdk | 今回のTS呼出・境界検証・queue、第三者SDK実装のコピーなし | GPL-3.0表示、Rustと同じ未確定権利を解消済みとしない |
| @renju/ui | YixinGUI Board.tsxのSVG描画、ankirenju Board.tsxのpointer取消／scroll方針を参考に共通化。個別の全来歴は未監査。React（MIT） | GPL-3.0暫定運用。参照コードを単に書き換えたことを独立実装の根拠にしない |
| Demo／test fixture／icon | 今回の共通UIとSDK生成人工棋譜、架空評価。iconは単純な盤色と石をプログラムで生成、第三者画像なし | GPL-3.0表示。既存の実棋譜fixtureはPhase 2台帳を継承 |
| 開発ツール | TypeScript（Apache-2.0）、Vite／tsx／Prettier／型定義（MIT）、Playwright（Apache-2.0） | 本番コードのライセンスと開発ツールを区別。個別推移依存は別添参照 |

固定依存のmanifest申告を[Cargo一覧](phase3-rust-dependencies.json)と[npm一覧](phase3-npm-dependencies.json)へ記録。これはlock／ローカルmanifestのlicense宣言を抽出した一覧であり、全ソース・全noticeの監査や、依存の申告を超える権利保証ではありません。一般公開・商用配布を決めた場合はGPL本文、著作権・notice、配布物と一致する対応source、変更・ビルド・依存取得手順、各ライセンス条件を改めて整理します。

今回もLIB／DB parser、Rapfi本体、converter、エンジン本体は新しいSDKへ追加・リンクしていません。Gitはローカルprivate、push・公開なし。

## 最新の利用者決定（以前の開発保留方針に優先）

当面は本人の非公開・個人利用。現在のGPL・copyright表示を維持し、MIT等へ変更しない。下記の来歴未確定事項は残すが、それを理由に個人用Phase 2の開発を保留しない。GPL-freeやクローズド配布可能と称さず、将来一般公開・商用配布を決めた時点で権利を再確認する。

Phase 2は隔離モデルを再利用して再開。coreは既存のまま利用し、SGFは以前確認したYixin系の構文走査・escape方針を参考に拡張する。SGFをclean-room独立実装とは表示せず、来歴・GPL暫定運用を維持する。新しいpackageもGPL-3.0表示。LIB/DB parserとその依存は本体に入れず、renju-legacy-converterは設計のみ維持する。

以下の「接続実装を保留」「草稿のみ」等はこの決定前の調査時点の履歴で、現在の開発停止指示ではない。現状は [Phase 2実装報告](07-phase2.md) 参照。

2026-11-13。**現行Phase 1はGPL-3.0表示のまま。クローズドソース配布向けの許諾が確定したSDKではありません。** 新方針はSDK本体にGPL由来コードを組み込まず、legacy変換を別プログラムへ分離することです。表示の付け替えだけでこの条件を満たしたことにしません。

## 1. 確認できた来歴

| モジュール | 直接の出所・証拠 | 現在の扱い／未確認事項 |
|---|---|---|
| core/forbidden.rs | viewer `src/vcf/blackforbiddenmove.rs` のコピー＋記録済み規則修正。viewer履歴では `1d06690c55bfac5811d2eae59883ea892e4c9760`、2026-06-26、author nachirenjuで追加 | viewer全体のGPL-3.0表示を継承。さらに以前の参照実装・第三者権利は未確定 |
| core/Coord・Board/Game | viewer board/exportkifuの座標・setup/履歴方針を参考に新しい公開型と検証を実装 | 自分で書いた行があるだけで由来全体を独立実装とはしない。権利確認前にMIT等へ変更しない |
| core/symmetry.rs | viewer `core/zobrist.rs` のD4式・LCG値を再利用。正式キーのpack正規化はSDKで追加 | 数式・定数の存在と、具体的コードの由来は区別。viewerの起源はinitial commit `7a6e87aaf609429f73b37f54d73330fba1eeb42d` まで遡ったが、その前は不明 |
| LIB parser/writer | viewer `src/io/{parser,writer}.rs`。旧WebビューアREADMEはLIB/DB解析・treeの基本ロジックにRapfi参照を明記。利用者もRapfi参考と申告 | コピー／翻案の疑いありとして本体採用禁止。行単位のRapfiとの対応と参照された正確な版は未確定 |
| DB parser/writer | 同上。key長、黒白石、UTF-8 metadata、BTXT、record字段を扱う | GPL由来候補。局面集合から履歴木を再構成する部分はSDKへ持ち込まない |
| SGF既存viewer | viewer exportkifu。親プロジェクトはGPL-3.0 | 既存の単純抽出は汎用SGFとしても不適切。本体へコピーしない |
| SGF既存YixinGUI | `game/record.rs`、`record-viewer-core/src/lib.rs`。YixinGUI rootの明確なLICENSEは未検出 | 「利用者のコードらしい」だけで許諾確定としない。参照元 `.reference-rapfigui/LICENSE` はGPL v3本文。SGF処理単体の追加許諾は未確認 |
| Phase 2モデル草稿 | この作業で新規作成。既存API案と要件に沿うtree/JSONの草稿 | `drafts/` に退避、workspace未登録、未検証。coreへの予定依存を含むためGPL-free完成物と呼ばない |
| auditとcoreテスト原版 | viewer判定原版、Yixin603例 | 製品にリンクしない検証資産。fixture各例の作者・権利も未確認。公開SDK配布物へ無条件に含めない |

利用者回答「多分lib、db読み込み以外は平気」は、本人の見立てとして記録しています。第三者由来がないことの確定や、特定ライセンスによる追加許諾の明示とは区別します。コミットauthorも全権利の証明にはなりません。

viewer参照HEADは `34f93292c10842892e03f273166fe8f4f1d2d36d`。履歴はローカル `.git` をread-onlyで確認。起源まで調べた3ファイル以外の全履歴を監査済みとはしていません。

## 2. Rapfiの参照候補と版の扱い

公式repository: [dotb1ue/rapfi（旧dhbloo/rapfi）](https://github.com/dotb1ue/rapfi)。以下はローカル `rapfi-master\rapfi-master` の実ソースでも確認しました。

| 候補ファイル | 対応する内容 | 版・ライセンス |
|---|---|---|
| [Rapfi/database/dbutils.cpp](https://github.com/dotb1ue/rapfi/blob/master/Rapfi/database/dbutils.cpp) | RenlibReader、20byte header、flags、tree traversal | headerはGPL v3 **or later**。木走査について別作者mc_14、2016-11由来のコメントあり。元実装の所在・個別許諾は未追跡 |
| [Rapfi/database/yxdbstorage.cpp](https://github.com/dotb1ue/rapfi/blob/master/Rapfi/database/yxdbstorage.cpp) | Yixin DB storage、key/record lengths、charset metadata | Copyright Rapfi developers、GPL v3 or later |
| [Rapfi/database/dbtypes.cpp](https://github.com/dotb1ue/rapfi/blob/master/Rapfi/database/dbtypes.cpp) | BTXT、DBRecordの文字列等 | 同repositoryの許諾を要確認・継承する候補 |
| [Rapfi/database/dbtypes.h](https://github.com/dotb1ue/rapfi/blob/master/Rapfi/database/dbtypes.h) | DB key、stone、record字段定義 | 同上 |

**viewer作成時に参照したRapfiのcommitは特定できていません。** ローカルはarchive展開で `.git` がなく、ファイル名のmasterは版の証明になりません。現在の公式masterのhashを取得しても、過去に参照した版のhashにはしません。上記URLの本文取得は今回一部失敗し、該当ローカルファイルを根拠にしています。

調査対象を固定するSHA-256:

- dbutils.cpp: `d1e980a3d2326dc5bf92002a5abd88dae8f029cfd1b8cc7e23bfcdb2c031d79e`
- yxdbstorage.cpp: `dd079342d752c213a220df36031865dbf7c6b3e3720e3e070e60807bf5558aad`

同じflag値やバイナリ配置だけではコピーの証明になりません。一方、既存READMEのRapfi参照説明と利用者申告があるため、「公開仕様だけから独立作成した」とも認定しません。正確な線引きには、当時の参照checkout/URL/会話記録または作者による来歴説明が必要です。

## 3. 依存ライセンス

現行workspaceの実解決結果は [audit/license-dependencies.json](../audit/license-dependencies.json)。これはCargo metadataの宣言値の記録で、全依存ファイルの法的監査完了を意味しません。

| 依存 | 確認した版／宣言 | 使用範囲・配布時の扱い |
|---|---|---|
| serde / serde_json | 1.0.229 / 1.0.151、MIT OR Apache-2.0 | coreではoptional serde featureとdev用、recordでは通常依存。選択した許諾・copyright/noticeを保存 |
| serde_derive等proc macro依存 | Cargo metadata記録参照 | build用でもsource配布一覧から漏らさず記録 |
| byteorder | 1.5.0、Unlicense OR MIT | legacy converter候補。SDKにはまだ導入しない |
| encoding_rs | 0.8.35、(Apache-2.0 OR MIT) AND BSD-3-Clause | converter候補。AND側のBSD条件も保持する |
| lz4_flex | 0.11.6、MIT | converterのLZ4候補。推移依存も解決後に台帳へ |
| rustc-hash | 2.1.3、Apache-2.0 OR MIT | converter候補 |
| rayon | 1.12.0、MIT OR Apache-2.0 | converter候補、推移依存を含めて別台帳化 |
| Quintet、egui、フォント、engine/重み | 本体への導入なし | Phase 1/2の必要依存に含めない |

依存がMITでも、その上に載るviewer/Rapfi由来コードの許諾が変わることはありません。

## 4. SDK本体の方針と現在の実態

目標はクローズドソース商用アプリにも組込み可能な本体です。候補はMITまたはMIT/Apache-2.0等ですが、**現時点では選択・適用していません**。ルートLICENSEとPhase 1のGPL表示をそのまま保持しました。

本体で禁止するもの: GPL converter crateへのpath/git dependency、static/dynamic link、FFI/plugin、build.rs経由の組込み、GPL parserのAI翻訳・表層的書換えによる置換。

先行して確認すべき点:

1. viewer由来core各部分が利用者単独の権利か、第三者の追加許諾を要するか。
2. 確認済みの本人著作コードに、どのライセンスを追加適用するか。
3. 未確認部分は追加許諾を得るか、明確に許諾された代替を採用するか。

権利者が複数ライセンスで許諾できる場合があることと、第三者のコードを一方的に変更できることは別です。[GNU FAQ](https://www.gnu.org/licenses/gpl-faq.en.html#ReleaseUnderGPLAndNF)

coreを解決せず、Phase 2だけMIT表示にしてGPL coreへリンクする構成は、この利用者要件を満たしません。このため接続実装を保留し、未完のモデル草稿はビルド対象から外しました。

## 5. renju-legacy-converterの分離設計

**別repository・別Cargo workspace・独立CLI**。今回そのrepositoryや配布物は作成していません。SDKへGPL処理を追加せず、来歴確認後にconverter側だけで既存処理を再利用します。

```text
renju-legacy-converter（GPL、単独CLI）
  input.lib -> GameRecordのJSON + diagnostics
  input.db  -> PositionBookのJSON + diagnostics
                       ↓ 利用者が独立して変換・ファイル保存
Renju SDK本体 -> JSON読込（converterへのリンクなし）
```

CLI案:

```text
renju-legacy-converter input.lib --output converted.json --report report.json
renju-legacy-converter input.db --position-book --output positions.json
renju-legacy-converter --version
```

GUI/SDKなしでbuild・実行できる。schemaは公開文書とテストベクトルにより共有し、Rustの内部構造体やGPL crateを共有しない。出力は自動で既存ファイルに上書きしない。初期版はSDK側がexe起動も行わず、利用者が別途変換したファイルを選ぶ形を推奨します。

PositionBook schema案: schemaVersion、source format/hash/encoding、entries（原key、明示色の石集合、明示手番またはunknown、rule、label/value/depthbound/raw bytes、comment、board text、extensions）、diagnostics。対局者・手順・枝をDBから作らない。rule/手番が解読不能ならunknown/rawを残す。GameRecordへ変換できないこと自体は履歴の捏造で埋めない。

SGF出力は選択肢で、局面はsetupとして書く。履歴がなければB/W通常着手列にしない。SGFに収まらない情報はExportLossと元raw情報に記録する。

別processやJSONを使えば必ず独立著作物になる、とは保証しません。実際の結合方法も判断対象です。通常の出力ファイルとプログラムのコードの許諾も区別します。[GNU FAQ: aggregation](https://www.gnu.org/licenses/gpl-faq.en.html#MereAggregation)、[出力](https://www.gnu.org/licenses/gpl-faq.html#WhatCaseIsOutputGPL)

配布前にconverterで用意するもの:

- GPL本文（再利用元のv3-or-later/個別noticeを確認してSPDX表記を確定）、copyright、変更箇所・日付、THIRD_PARTY_NOTICES。
- 配布binaryと一致する全対応source、修正、build設定・script、依存版・取得手順。対応ソース提供の方法と対象binary hashをリリースに結び付ける。
- GPLが求めるsource提供・必要な場合のinstallation information等を、配布形態に合わせて確認。単なる上流masterへのリンクを「修正版binaryの対応source」としない。
- 元データの権利はconverterのライセンスとは別。第三者の棋譜・コメント等を自由に再配布できるとはしない。

最終的な配布物の義務は [GPLv3本文](https://www.gnu.org/licenses/gpl) で確認します。この設計だけをクローズド配布可能性の確定判断には用いません。

## 6. 代替の調査結果

| 候補 | 確認事項 | 採否 |
|---|---|---|
| SGF FF[4]公開仕様 | [公式property仕様](https://www.red-bean.com/sgf/properties.html)。GM、setup、annotation、metadata等を定義 | 仕様に基づく実装または許諾確認済みparserの採用を優先。YixinのGPL参照コードを単に書換えない |
| RenLib作者サイト | [配布ページ](https://renju.se/renlib/)、[要望ページ](https://www.renju.se/renlib/RenLibSuggestions.htm)ではformat記述公開の要望が見つかった | 現行全variantの許諾確認済み形式仕様を取得したとは言えない |
| gomoku/RenLib | [公開source](https://github.com/gomoku/RenLib)、ローカルLibraryFile.cppで実装を確認。READMEにFrank Arkboの記述 | 調査した範囲で明確な利用許諾を確認できず、非GPLなら自由にコピーできるとはしない |
| renjukit-ts | ローカルLICENSEはCopyright 2021 Renju Note / MIT。board/forbidden等を含む | core代替候補にはなるがLIB/DB codecは確認できず。アルゴリズム・個別由来と既存603例との差は未検証。未採用 |
| Yixin DBの独立仕様/許諾済み非GPL codec | 今回の検索・ローカル調査では採用を決められるものを確認できず | 存在しないと断定しない。converter分離を第一案 |

独立実装へ進める条件は、利用可能な仕様・独立した観測資料・権利が確認できたfixtureを揃え、設計と実装の由来を記録できること。GPLコードの制御構造・データ処理をRustへ移すことやAIで言い換えることを独立実装と呼びません。

## 7. 今回の状態

- Phase 1の追加証拠をcommit `00eeef0` に確定。元アプリ・元棋譜は変更していない。
- Phase 2用にコピーしたLIB/DB関連5ファイルとmodule定義をSDK作業ツリーから削除。GPL parserは新SDK packageへ登録・リンクしていない。
- Phase 2の未完モデルを `drafts/` に退避。coreへの未確定serde接続も戻した。SGF codec・converterはまだ実装していない。
- 承認済みcoreはそのまま残し、GPL表示も保持。**Phase 2完了・GPL-free SDK完成とは報告しない。**
- 次の判断はcoreの来歴・追加許諾／代替方針。その確定後、JSON/treeとSGFを再開し、converterは別途実装する。

境界整理後にPhase 1を再実行し、cargo build/test/fmt/clippyが成功。統合7件（603×8を含む）とdoc-test 1件が成功し、既存ソース161ファイルの指紋も一致。Phase 2草稿はこれらの検査対象ではありません。
