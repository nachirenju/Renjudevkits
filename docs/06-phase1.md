# Phase 1 実装記録

この文書はPhase 1当時の記録です。現在のSDK自作コードのライセンスはMITです。[現在の監査](LICENSE_AUDIT.md)

## 再利用の根拠と出所

- viewer `src/vcf/blackforbiddenmove.rs` → `crates/renju-core/src/forbidden.rs`。再帰的な三判定が独立しておりGUI依存なし。全体を再利用し、RIFに基づき配置済み入口の五連優先と三延長時の五連除外だけを修正。深さ上限による三三断定を内部不変条件assertに変更（再帰ごとに空点が一つ減る）。
- viewer `core/zobrist.rs` → symmetry.rsのLCG定数・D4式を維持し安全なCoordで包む。正式正規化は利用者の追加要件に従いpack辞書順へ独立。
- viewer `board.rs` → setupと通常履歴分離、Undo/Redo方針を引継ぎ、厳密GameとBoardEditorに分割。内部表現は判定と共有するu8配列。
- YixinGUI `reference_cases.json` → testsの603例。公式認証集ではなくローカル回帰資産。viewer判定原版もtestsに保持し差をassertする。

viewer HEAD参照・原ファイル指紋は既存audit資料を参照。移植元のGPL-3.0表示を維持しLICENSEをコピー。core通常依存なし。テストのみserde/serde_json。Quintet、eframe、フォント、engineは抽出していない。自動リライセンスは行わない。

## 設計案の更新点

実装済み仕様の正本は[core README](../crates/renju-core/README.md)。従来の03-api-draft.mdは将来案を含む履歴資料。ExactKey/CanonicalKey/LegacyViewerHashを別型とし、正式キーの正規化は旧hashから独立。保存codecと詳細禁手解析は未提供。

## 検証

603例×8方向を検査。SDKは全期待値に一致。viewer原版との差はzero-based 225/245のみ。三の延長時に別方向の五連が成立するため、三として数えない修正。五連同時成立の優先は[RIF §3/9.1–9.3](https://www.renju.net/rifrules/)による。

225点の座標往復、範囲外、全8変換・逆変換・64合成、手番/rule別キー、旧hash golden、同方向四四、白長連、黒禁手、五連同時成立、setup・Undo/Redo・終局復元を検査した。

実行結果: cargo build成功、cargo testは統合7件＋doc-test 1件すべて成功（603局面×8方向を含む）、cargo fmt --all -- --check成功、cargo clippy --offline --all-targets -- -D warnings成功、basic example実行成功。core本体に通常依存なし。再利用した判定moduleと原版fixtureに限定してclippy lintを抑制し、他の新規コードは警告をエラーとして確認。環境のincremental hard-link警告はCARGO_INCREMENTAL=0で解消。

初回テストではテスト用原版が独立integration targetとして誤検出され、別enum型の比較もcompile errorとなったためtest targetと比較を修正。同方向四四の最初のfixtureは延長が長連となる形だったため、完成点が二つある `D8,F8,G8,J8` に黒、H8着手へ訂正し成功。期待値を実装に合わせた変更ではなく、各完成点でexact fiveになる条件を確認した。

既存ソース161件のSHA-256を再照合し一致を確認。旧ファイル・既存アプリに変更なし。正式キーはまだ外部へ保存されておらず、旧viewerハッシュは別APIで維持。旧設計のmin-hash正規化は追加要件に従い独立方式へ変更したことを明示する。

## 残存課題

全ての理論局面の正当性証明ではない。四/三の形状詳細・全理由列挙、独立専門局面の拡充、性能測定が残る。現在のassert上限は理論的に到達不能で、資源制限付きAPIは提供していない。開局中の合法性、パス、実着手反則裁定、棋譜、UI、WASM/Tauri、engine、永続化は未実装。

Phase 2は注釈専用ノードAPI、root/setupを含むtree、version付きSDK JSONの無損失往復を最初に実装し、その後LIB codecを抽出。DBは原履歴を復元できない点とExportLossを先に定義する。確認まで着手しない。

## 2026-11-17 連形表示用APIの追加

`patterns.rs`にPosition::detect_patternsとPatternLine／PatternKindを追加。viewerの`vcf/solver.rs`のfour_patterns（5マス窓）とvalid_straight_four（6マス窓と両端完成点）の方針を参照し、座標付き結果へ適合しました。禁手は既存Position::inspectを使用。Board::winsの既存条件を方向別private helperへ抽出して再利用し、条件式の意味は変更していません。五連と長連の扱い、黒の五連優先、再帰禁手の回帰は維持。具体的な人工盤面と期待値は`crates/renju-core/tests/patterns.rs`、仕様と来歴は[連形表示](11-pattern-lines.md)へ記録しています。新しい外部依存はありません。

## 2026-11-17 tactics追加時の記録

core公開API・禁手規則の変更なし。viewerのVCF/ThreatおよびVCFの余詰探索は別crateからcore既存の禁手・着手判定を呼びます。原本hashと探索変更理由は[12-tactics.md](12-tactics.md)、未確定の来歴は[licensing.md](licensing.md)を参照。
