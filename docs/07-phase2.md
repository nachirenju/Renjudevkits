# Phase 2 実装報告

## 実装と範囲

`renju-record` crateを追加。GameRecord/RecordId/NodeId/Metadata、MoveTree/RecordNode/RecordAction/SetupDelta、NodeAnnotations/Candidate/Evaluation、ReplayPolicy/ReplayReportを実装。安定IDの枝追加・削除・主変化切替、注釈専用ノード、cursor、盤面再現・履歴を提供する。

ファイル形式はSDK JSON v1とSGF（標準・SDK拡張付き）のみ。LIB/DB、PositionBook codec、renju-legacy-converter、検索・SQLite、UIは含まない。ファイル選択・ファイルI/Oも含めずbyte/string APIのみ。

## 隔離草稿の再利用

`drafts/phase2-record-model.rs` から型、BTreeMapアリーナ、NodeId、順序付きchildren、編集API、replay、JSON envelope、ExportLossを再利用。破棄・全面再実装はしていない。不足していたserde境界のtree検証、重複ID拒否、JSON座標検査、未知字段保持/拒否、node編集とcursor、SGF codecを追加した。

viewerの24byte圧縮ノードを直接の公開型にしない。候補・評価・未知拡張を格納する必要があるため、同じアリーナ/親子方式を可変サイズで表現する。LIB/DBコピーは復活させていない。

SGFのsequence/branch/escape方針は既に読んだYixinGUIのSGF処理を参考にし、setup/metadata/Unicode/保全処理を拡張。独立clean-roomとは主張せず、個人用GPL維持・来歴未確定というライセンス記録を継承する。

## Phase 1への追加

optional `serde` featureのみ追加。CoordはTryFromで検査するxy tuple、BoardはTryFromで検査する225配列。Position/Moveは未知字段を拒否。公開TryFrom/Fromを追加したが、既存のBoard/Game/禁手/座標/キーの意味は変えていない。既定の通常依存は依然なし、recordがfeatureを有効にするとserdeを使用する。

## データと互換性

- 同じ盤面へ至る別経路をNodeIdで区別し、石配置のkeyでtreeをマージしない。
- Structuralは不正着手を診断しつつ明示色の盤面を再現。StrictGameはcoreの検査で拒否する。開局規定や過去の初期配置の合法履歴は検証しない。
- JSONの未知metadata/annotation/evaluation等は拡張に保持。未対応schemaや意味を判断できないaction/核心字段は明示Error。
- SGF標準情報を処理し、SDK独自情報はXSDK内のJSONで完全保存。可視SGFとの矛盾はError。第三者ソフトとの互換範囲は標準部分に限定される。
- 標準SGF exportにはloss report。ノードIDや候補/評価等の無損失変換を保証しない。原本は呼出側で保持する。
- 初回の正式SDK JSON codec。旧API案の疑似JSONや既存アプリの独自JSONとは同じschemaとしない。

## テストと期待値の根拠

手作りの編集/往復fixtureはSDKで保持した全フィールドと等値比較。これは保存の検証であり規則の独立証明ではない。Strict/Structuralの禁手fixtureはcoreの三三例を使い、Phase 2側では禁手ロジックを追加していない。SGF syntax/setup/metadataは[FF[4]一次仕様](https://www.red-bean.com/sgf/properties.html)を照合。

旧形式 `GM[1]` の互換テストは人工的に作成した2手のSGFを使い、明示legacy reader、JSONとSGFの往復を検証する。大規模な全既存棋譜の網羅検証ではない。

主要検査は複数分岐、主変化、注釈、setup、同局面別順、手番・禁手・終局後、不正座標、循環/到達不能/ID重複、JS安全な大きいID、未知字段、SGF collection/escape/rectangle/pass、標準export損失、古いXSDKの衝突。

実行結果: `cargo build --offline --workspace`、`cargo test --offline --workspace`、`cargo fmt --all -- --check`、`cargo clippy --offline --workspace --all-targets -- -D warnings` がすべて成功。Phase 1統合7件（603×8を含む）、Phase 2単体2件＋統合17件、doc-testはcore 1件＋record 2件、合計29件のテスト実行が成功。`cargo run --offline -p renju-record --example edit` もJSON/SGF往復成功。

監査スクリプトにより既存ソース161ファイルのSHA-256一致を再確認。元XMLのSHA-256もコピー前後で同じ。既存アプリ、元棋譜は変更していない。

## 残存課題とPhase 3への引継ぎ

- core/recordを保持するWASM・Tauri adapter、React盤、描画用DTO、操作エラーUIは未実装。
- NodeId/counterは文字列のまま扱う。SGF raw注釈はUI描画前に型付きoverlayへ変換・検証する。
- XSDKを削除する他ソフトとの完全往復は不可。標準出力のlossesをUIで提示する設計が必要。
- 開局情報の保存と開局進行/合法性判定は別。タラグチ10の候補数や選択可否は未検査。
- 大規模データの性能、外部SGF方言、非UTF-8、途中game-info、設定可能なresource上限は今後の課題。
- private/GPL維持。商用・一般配布を決めた時点で権利関係を再確認する。

Phase 2報告後は利用者確認までPhase 3へ進まない。

ローカルGit: coreの検証付きserde追加 `4d9213c`、Phase 2本体 `313c0ee`。リモート登録・pushなし。配布ライセンスの変更なし。
