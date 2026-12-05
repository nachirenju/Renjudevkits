# renju-storage

`RecordStore` は SQLite に SDK の棋譜を保存し、root・研究配置・注釈・全分岐の局面を検索します。native Rust 用です。Tauri アプリの Rust 側から利用できます。

```rust
use renju_record::{Board, GameRecord, PlayContext, Position, RecordId, RuleSpec, Stone};
use renju_storage::{MatchMode, RecordStore};

let position = Position::new(Board::empty(), Stone::Black, RuleSpec::Renju, PlayContext::FreePlay);
let id = RecordId("study-001".into());
let record = GameRecord::new(id.clone(), position.clone());
let mut store = RecordStore::open_in_memory()?;
store.insert(&record)?;
assert_eq!(store.load(&id)?, Some(record));
let matches = store.search(&position, MatchMode::Exact, None, 50)?;
assert_eq!(matches[0].source.record_id, id);
# Ok::<(), renju_storage::StorageError>(())
```

- `open(path)` で SQLite ファイルを開きます。`insert` と `import_batch` では ID の競合がエラーになり、バッチ全体を取り消します。同じ内容は別の ID で保存できます。JSON／SGF ファイルの取り込みには既存の `renju_record::read_json`／`read_sgf` を使い、得られた `GameRecord` を渡します。SGF 由来 ID が衝突する場合は呼出側が付け替えます。
- `replace` は既存の棋譜と索引の全体を置き換えます。`update_metadata` は既存の棋譜のメタデータを置き換えます。`delete` は棋譜と索引を原子的に削除します。保存元の JSON／SGF ファイルは引き続き独立しています。
- `Exact` と `Symmetric` は手番・ルールを含めた完全一致です。盤面の全セルを既存キーで照合します。`search` の `to_query` は元局面から検索局面への最小 T 番号で、注釈と座標は元の向きです。異なる経路・ノードを保持します。
- `list`、`search`、`search_records` のページは 1〜1000 件です。同じクエリに最後の ID または `SourceRef` を渡して続きを取得します。ID の順序は SQLite のバイナリ照合で、ノード ID は十進文字列の辞書順です。ページごとに現在の DB を読みます。
- DB は SDK JSON と索引を保存します。`application_id` が異なる DB、未知の版を拒否します。v1 から v2 への移行は、棋譜から局面索引を作り、トランザクション内で版を更新します。移行中に壊れた棋譜を検出したときは全体を取り消します。

`cargo bench --locked -p renju-storage --bench storage` で人工棋譜の一括保存と検索を計測できます。依存と配布条件は [ライセンス監査](../../docs/LICENSE_AUDIT.md) を参照してください。
