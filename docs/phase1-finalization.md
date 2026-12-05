# Phase 1確定記録

確定実装commit: `6c61f09`、原版とfixture: `b994542`。
旧viewerとSDKの判定が異なった2局面では、三の延長時に別方向の五連が成立するため「五連を同時完成させず達四にできる」という三の条件から除外する。[RIF §3・9.1–9.3](https://www.renju.net/rifrules/)

603例の直接の出所は `YixinGUI\src-tauri\src\board\reference_cases.json`、修正履歴の説明は `FIVE_RULE_FIX.md`。それ以前の各例の作者・生成方法・外部認証は確認できていない。公式テスト集とは呼ばない。公開用から603例を除外したため、再実行時は `RENJU_PRIVATE_REFERENCE_CASES` にローカルの原本を指定する。未指定時は比較を実行しない。

- 既存実装との比較: `crates/renju-core/tests/regression.rs` の `corpus_all_symmetries_and_legacy_differences`。603×8を再実行可能。viewer原版との差を225/245に限定してassert。
- 独立した規則確認: 同じファイルの `same_line_double_four`、`wins_fouls_and_history`。手作り局面の連数・完成点・五連優先をRIF定義と照合。603件すべてを独立に証明したという意味ではない。
- API・正常/異常例・制約: [core README](../crates/renju-core/README.md)。キーcodec、開局規定、詳細禁手分析は未対応。

再実行: `cargo test -p renju-core --offline`。既存アプリのソース・元棋譜は変更しない。
