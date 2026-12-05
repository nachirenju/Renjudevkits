use renju_core::Symmetry;
use renju_record::{
    Board, BoardEditor, Cell, Coord, GameRecord, Metadata, Move, NodeAnnotations, PlayContext,
    Position, RecordAction, RecordError, RecordId, ReplayPolicy, RuleSpec, SetupDelta, Stone,
    read_sgf, write_json,
};
use renju_storage::{MatchMode, RecordStore, StorageError};
use rusqlite::{Connection, params};
use std::path::Path;

fn coord(x: usize, y: usize) -> Coord {
    Coord::new(x, y).unwrap()
}

fn position(stones: &[(Coord, Cell)], side: Stone, rule: RuleSpec) -> Position {
    let mut editor = BoardEditor::from_board(Board::empty());
    for &(point, cell) in stones {
        editor.set(point, cell);
    }
    editor.into_position(side, rule, PlayContext::FreePlay)
}

fn empty() -> Position {
    position(&[], Stone::Black, RuleSpec::Renju)
}

fn record(id: &str, initial: Position) -> GameRecord {
    GameRecord::new(RecordId(id.into()), initial)
}

#[test]
fn file_roundtrip_metadata_replacement_and_delete() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("棋譜.sqlite");
    let mut record = record("研究", empty());
    record.metadata.opening.name = Some("開局".into());
    record.metadata.extensions.insert(
        "preciseScore".into(),
        serde_json::json!(f64::from_bits(0x3fb9_9999_9999_9900)),
    );
    record.extensions.insert(
        "research".into(),
        serde_json::json!({"source": "synthetic"}),
    );
    let root = record.tree().root();
    let place = RecordAction::Move(Move {
        at: coord(3, 4),
        stone: Stone::Black,
    });
    let main = record.tree_mut().append(root, place).unwrap();
    let annotation = NodeAnnotations {
        comment: "分岐と注釈\n[盤面]".to_owned(),
        tags: vec!["研究".into()],
        ..NodeAnnotations::default()
    };
    let note = record
        .tree_mut()
        .append_annotation(main, annotation.clone())
        .unwrap();
    let side = record
        .tree_mut()
        .append(root, RecordAction::Pass(Stone::Black))
        .unwrap();
    record
        .tree_mut()
        .extensions_mut(side)
        .unwrap()
        .insert("unknown".into(), serde_json::json!(42));
    let leaf_position = record
        .replay(main, ReplayPolicy::Structural)
        .unwrap()
        .position;

    RecordStore::open(&path).unwrap().insert(&record).unwrap();
    let mut store = RecordStore::open(&path).unwrap();
    assert_eq!(store.load(&record.id).unwrap(), Some(record.clone()));
    assert_eq!(store.list(None, 1).unwrap()[0].metadata, record.metadata);
    let hits = store
        .search(&leaf_position, MatchMode::Exact, None, 3)
        .unwrap();
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[1].source.node_id, note);
    assert_eq!(hits[1].annotations, annotation);

    record.metadata.event = Some("新しい大会".into());
    record
        .metadata
        .extensions
        .insert("rating".into(), serde_json::json!(123));
    store
        .update_metadata(&record.id, record.metadata.clone())
        .unwrap();
    assert_eq!(store.list(None, 1).unwrap()[0].metadata, record.metadata);
    assert_eq!(store.load(&record.id).unwrap(), Some(record.clone()));
    assert_eq!(
        store
            .search_records(&leaf_position, MatchMode::Exact, None, 10)
            .unwrap(),
        [record.id.clone()]
    );

    let replacement = GameRecord::new(record.id.clone(), empty());
    store.replace(&replacement).unwrap();
    assert!(
        store
            .search(&leaf_position, MatchMode::Exact, None, 10)
            .unwrap()
            .is_empty()
    );
    assert!(store.delete(&record.id).unwrap());
    assert!(!store.delete(&record.id).unwrap());
    assert!(matches!(
        store.replace(&replacement),
        Err(StorageError::RecordNotFound(_))
    ));
    assert!(matches!(
        store.update_metadata(&record.id, Metadata::default()),
        Err(StorageError::RecordNotFound(_))
    ));
    assert!(store.load(&record.id).unwrap().is_none());
    assert!(
        store
            .search_records(&empty(), MatchMode::Exact, None, 10)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn modes_include_every_cell_side_and_rule() {
    let stones = [
        (coord(1, 2), Cell::Black),
        (coord(3, 2), Cell::Black),
        (coord(6, 4), Cell::White),
    ];
    let original = position(&stones, Stone::White, RuleSpec::Renju);
    let original_record = record("asymmetric", original.clone());
    let mut store = RecordStore::open_in_memory().unwrap();
    store
        .import_batch([
            &original_record,
            &record("side", position(&stones, Stone::Black, RuleSpec::Renju)),
            &record("rule", position(&stones, Stone::White, RuleSpec::ExactFive)),
            &record(
                "different",
                position(&stones[..2], Stone::White, RuleSpec::Renju),
            ),
        ])
        .unwrap();
    for (index, symmetry) in Symmetry::ALL.into_iter().enumerate() {
        let query = Position::new(
            symmetry.board(original.board()),
            Stone::White,
            RuleSpec::Renju,
            PlayContext::FreePlay,
        );
        let exact = store.search(&query, MatchMode::Exact, None, 10).unwrap();
        assert_eq!(exact.len(), usize::from(index == 0));
        let hits = store
            .search(&query, MatchMode::Symmetric, None, 10)
            .unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].source.record_id, original_record.id);
        assert_eq!(hits[0].position, original);
        assert_eq!(usize::from(hits[0].to_query), index);
    }
    let colors_swapped = position(
        &[
            (coord(1, 2), Cell::White),
            (coord(3, 2), Cell::White),
            (coord(6, 4), Cell::Black),
        ],
        Stone::White,
        RuleSpec::Renju,
    );
    assert!(
        store
            .search(&colors_swapped, MatchMode::Symmetric, None, 10)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn structural_traversal_matches_replay_and_preserves_node_cursors() {
    let mut game = record("tree", empty());
    let mut games =
        read_sgf("(;FF[4]GM[4]SZ[15]AB[hh]PL[W]C[fixture](;W[hi];B[ij])(;W[ii]C[variation]))")
            .unwrap();
    game.metadata.black = Some("黒".into());
    let root = game.tree().root();
    let setup = SetupDelta {
        white: vec![coord(7, 7)],
        next: Some(Stone::White),
        ..SetupDelta::default()
    };
    let configured = game
        .tree_mut()
        .append(root, RecordAction::Setup(setup))
        .unwrap();
    let pass = game
        .tree_mut()
        .append(configured, RecordAction::Pass(Stone::White))
        .unwrap();
    let mut last = pass;
    for _ in 0..12 {
        last = game
            .tree_mut()
            .append_annotation(last, NodeAnnotations::default())
            .unwrap();
    }
    let move_with_wrong_turn = RecordAction::Move(Move {
        at: coord(7, 7),
        stone: Stone::White,
    });
    game.tree_mut().append(pass, move_with_wrong_turn).unwrap();
    let mut count = 0;
    game.visit_positions::<RecordError>(|node, position| {
        assert_eq!(
            *position,
            game.replay(node, ReplayPolicy::Structural)?.position
        );
        count += 1;
        Ok(())
    })
    .unwrap();
    assert_eq!(count, game.tree().nodes().count());
    let query = game
        .replay(last, ReplayPolicy::Structural)
        .unwrap()
        .position;
    games.push(game.clone());
    let mut store = RecordStore::open_in_memory().unwrap();
    store.import_batch(&games).unwrap();
    assert_eq!(store.load(&games[0].id).unwrap().as_ref(), Some(&games[0]));
    let full = store.search(&query, MatchMode::Exact, None, 100).unwrap();
    assert_eq!(full.len(), 14);
    let mut ids = Vec::new();
    let mut after = None;
    loop {
        let page = store
            .search(&query, MatchMode::Exact, after.as_ref(), 3)
            .unwrap();
        if page.is_empty() {
            break;
        }
        ids.extend(page.iter().map(|hit| hit.source.node_id));
        after = page.last().map(|hit| hit.source.clone());
    }
    assert_eq!(
        ids,
        full.iter()
            .map(|hit| hit.source.node_id)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        store
            .search(&empty(), MatchMode::Symmetric, None, 1)
            .unwrap()[0]
            .to_query,
        0
    );
    assert!(matches!(
        store.list(None, 0),
        Err(StorageError::InvalidLimit(0))
    ));
}

#[test]
fn batch_rolls_back_on_conflict_or_invalid_record() {
    let mut store = RecordStore::open_in_memory().unwrap();
    let a = record("a", empty());
    let b = record("b", empty());
    let mut invalid = record("invalid", empty());
    invalid
        .metadata
        .extensions
        .insert("black".into(), serde_json::json!("duplicate field"));
    assert!(
        matches!(store.import_batch([&a, &b, &a]), Err(StorageError::DuplicateRecord(id)) if id == a.id)
    );
    assert!(matches!(
        store.import_batch([&a, &invalid]),
        Err(StorageError::InvalidRecord(_))
    ));
    assert!(store.list(None, 10).unwrap().is_empty());
    assert!(
        store
            .search_records(&empty(), MatchMode::Exact, None, 10)
            .unwrap()
            .is_empty()
    );
    store.import_batch([&a, &b]).unwrap();
    assert!(store.insert(&a).is_err());
    assert_eq!(store.list(Some(&a.id), 1).unwrap()[0].id, b.id);
    assert_eq!(
        store
            .search_records(&empty(), MatchMode::Symmetric, Some(&a.id), 1)
            .unwrap(),
        [b.id]
    );
}

fn create_v1(path: &Path, rows: &[(&str, Vec<u8>)]) {
    let connection = Connection::open(path).unwrap();
    connection
        .execute_batch(
            "PRAGMA application_id = 0x524a5354; PRAGMA user_version = 1;
        CREATE TABLE records (id TEXT PRIMARY KEY, document BLOB NOT NULL) STRICT, WITHOUT ROWID;",
        )
        .unwrap();
    for (id, bytes) in rows {
        connection
            .execute(
                "INSERT INTO records (id, document) VALUES (?1, ?2)",
                params![id, bytes],
            )
            .unwrap();
    }
}

#[test]
fn v1_migrates_and_preserves_the_document() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v1.sqlite");
    let game = record("old", empty());
    let bytes = write_json(&game).unwrap();
    create_v1(&path, &[("old", bytes.clone())]);
    let store = RecordStore::open(&path).unwrap();
    assert_eq!(store.load(&game.id).unwrap(), Some(game.clone()));
    assert_eq!(
        store
            .search_records(&empty(), MatchMode::Exact, None, 1)
            .unwrap(),
        [game.id]
    );
    let connection = Connection::open(&path).unwrap();
    let stored: Vec<u8> = connection
        .query_row("SELECT document FROM records", [], |row| row.get(0))
        .unwrap();
    assert_eq!(stored, bytes);
    let version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, 2);
}

#[test]
fn corrupt_migrations_roll_back_and_foreign_or_future_files_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bad-v1.sqlite");
    let game = record("a", empty());
    create_v1(
        &path,
        &[("a", write_json(&game).unwrap()), ("z", b"broken".to_vec())],
    );
    assert!(
        matches!(RecordStore::open(&path), Err(StorageError::CorruptRecord { id, .. }) if id.0 == "z")
    );
    let connection = Connection::open(&path).unwrap();
    let version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    let positions: i64 = connection
        .query_row(
            "SELECT count(*) FROM sqlite_schema WHERE name = 'positions'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!((version, positions), (1, 0));
    connection.pragma_update(None, "user_version", 9).unwrap();
    assert!(matches!(
        RecordStore::open(&path),
        Err(StorageError::UnsupportedSchema(9))
    ));

    let other = dir.path().join("other.sqlite");
    let connection = Connection::open(&other).unwrap();
    connection
        .execute_batch(
            "CREATE TABLE user_data (value TEXT); INSERT INTO user_data VALUES ('keep');",
        )
        .unwrap();
    assert!(matches!(
        RecordStore::open(&other),
        Err(StorageError::ForeignDatabase)
    ));
    let value: String = connection
        .query_row("SELECT value FROM user_data", [], |row| row.get(0))
        .unwrap();
    assert_eq!(value, "keep");
}

#[test]
fn corrupt_index_and_document_are_detected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("corrupt.sqlite");
    let mut store = RecordStore::open(&path).unwrap();
    let game = record("record", empty());
    store.insert(&game).unwrap();
    let external = Connection::open(&path).unwrap();
    external
        .execute("UPDATE positions SET exact_key = 'damaged'", [])
        .unwrap();
    assert!(matches!(
        store.search(&empty(), MatchMode::Symmetric, None, 3),
        Err(StorageError::CorruptRecord { .. })
    ));
    external
        .execute("UPDATE records SET document = ?1", [b"broken".as_slice()])
        .unwrap();
    assert!(matches!(
        store.load(&game.id),
        Err(StorageError::CorruptRecord { .. })
    ));
    assert!(matches!(
        store.list(None, 10),
        Err(StorageError::CorruptRecord { .. })
    ));
}

#[test]
fn large_import_and_search_are_paged() {
    let mut store = RecordStore::open_in_memory().unwrap();
    let shared = position(&[(coord(1, 2), Cell::Black)], Stone::White, RuleSpec::Renju);
    let other = position(&[(coord(3, 8), Cell::Black)], Stone::White, RuleSpec::Renju);
    let records: Vec<_> = (0..2_000)
        .map(|i| {
            let pos = if i % 20 == 0 { &shared } else { &other };
            record(&format!("record-{i:04}"), pos.clone())
        })
        .collect();
    store.import_batch(&records).unwrap();
    let first = store
        .search_records(&shared, MatchMode::Exact, None, 80)
        .unwrap();
    let following = store
        .search_records(&shared, MatchMode::Exact, first.last(), 80)
        .unwrap();
    assert_eq!(first.len(), 80);
    assert_eq!(following.len(), 20);
    assert_eq!(following[0], records[1_600].id);
}
