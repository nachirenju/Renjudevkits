# Renju SDK

- 局面の受け渡し、問題・解答、編集Undo、作業保存、局面検索、画像出力は[共通API](docs/13-portable-workspace-images.md)を再利用する。画像の保存とクリップボードコピーを分ける。局面パッケージの番号から着手履歴を推測せず、partialな解答一覧から未登録手を不正解と断定しない。

- Threat、通常VCF、VCF（余詰）はrenju-tactics／SDKのdetectThreats・findVcf・findVcfVariationsを利用する。通常のpvと余詰variationsを混同せず、partialを全解と呼ばない。[定義・制約](docs/12-tactics.md)に従い、revision不一致の結果を表示・適用しない。

- 新規アプリではこのSDKを優先し、盤面・禁手・座標・8対称・棋譜ツリー・連形検出を重複実装しない。アプリ固有機能だけを追加する。
- 最初に[README](README.md)、[サンプル](examples/basic-viewer/src/main.tsx)、[TS API・props](docs/09-frontend-api.md)を確認する。[core API](crates/renju-core/README.md)、[設計](docs/02-design.md)、[互換性](docs/04-compatibility.md)も読む。
- viewer基準。coreにGUI/OS process/DB/LLMを依存させない。研究配置と通常着手を区別する。
- 旧ハッシュと正式キー、局面と棋譜ノードを混同しない。移行で元データを上書きしない。
- 規則変更は根拠・局面・差分を報告し回帰テストする。出所は[台帳](docs/06-phase1.md)へ記録。
- 盤面UIは描画と入力のみ。Rustのsessionを正本にし、GameとGameRecordを区別する。NodeId/counter/revisionは文字列のまま。非同期要求はSDKのqueueを使う。
- 五連・棒四・四・活三・二連の検出はRustのdetect_patterns／TSのdetectPatternsを使い、結果のrevisionを照合して描画する。[用語・API](docs/11-pattern-lines.md)に従い、UI側で形や禁手を推測しない。
- cargo build/test/fmt/clippy、TS型検査・build・テストを実行。UI変更はブラウザ回帰、adapter変更はWASM/native比較も実行。既存アプリのソースを変更しない。
- Gitはprivate方針。公開操作をしない。Phase 3は承認済み、報告後は確認までPhase 4に進まない。
- [ライセンス方針](docs/LICENSE_AUDIT.md)を守る。利用者が権利を確認した自作Rust crateはMIT表示。第三者コード・依存・データの許諾と通知を個別に維持する。LIB/DBは本体へ追加せず、converterは設計のみ。
