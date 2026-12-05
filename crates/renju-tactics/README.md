# renju-tactics

GUI・OS・外部エンジンから独立した、viewer基準のThreat / VCFとVCFプロジェクト基準の余詰列挙。

公開API: `analyze`, `AnalysisKind`, `SearchOptions`, `VcfMode`, `AnalysisReport`, `AnalysisStatus`。
renju-coreのPositionを入力し、盤面は変更しません。通常VCFのpv、Threatのthreats、余詰のvariationsを別々に返します。

```rust
use renju_tactics::{analyze, AnalysisKind, SearchOptions};
use renju_core::Position;
fn search(position: &Position) {
    let result = analyze(position, AnalysisKind::VcfVariations,
        &SearchOptions::default(), std::sync::Arc::default());
    println!("{result:?}");
}
```

定義、結果の限界、テスト根拠、transportは[docs/12-tactics.md](../../docs/12-tactics.md)。自作コードはMIT、検証用原本と第三者依存の扱いは[監査](../../docs/LICENSE_AUDIT.md)を参照してください。
