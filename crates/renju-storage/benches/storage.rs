use renju_core::Symmetry;
use renju_record::{
    Board, Coord, GameRecord, Move, PlayContext, Position, RecordAction, RecordId, ReplayPolicy,
    RuleSpec, Stone,
};
use renju_storage::{MatchMode, RecordStore};
use std::{hint::black_box, time::Instant};

const RECORDS: usize = 10_000;
const PLIES: usize = 20;
const SAMPLES: usize = 200;

fn make_record(index: usize, empty: &Position) -> GameRecord {
    let mut record = GameRecord::new(RecordId(format!("synthetic-{index:05}")), empty.clone());
    let mut node = record.tree().root();
    let mut occupied = [false; 225];
    let mut stone = Stone::Black;
    let first = index % 225;
    let second = (first + 1 + index / 225) % 225;
    for ply in 0..PLIES {
        let mut cell = match ply {
            0 => first,
            1 => second,
            _ => (second + ply * 17) % 225,
        };
        while occupied[cell] {
            cell = (cell + 1) % 225;
        }
        occupied[cell] = true;
        node = record
            .tree_mut()
            .append(
                node,
                RecordAction::Move(Move {
                    at: Coord::from_index(cell).unwrap(),
                    stone,
                }),
            )
            .unwrap();
        stone = stone.other();
    }
    record
}

fn measure(label: &str, mut query: impl FnMut() -> usize) {
    let hits = query();
    assert!(hits > 0);
    let mut durations = [0.0; SAMPLES];
    for duration in &mut durations {
        let start = Instant::now();
        assert_eq!(black_box(query()), hits);
        *duration = start.elapsed().as_secs_f64() * 1_000.0;
    }
    durations.sort_unstable_by(f64::total_cmp);
    println!(
        "{label} ({hits} returned): p50 {:.3} ms, p95 {:.3} ms",
        durations[SAMPLES / 2 - 1],
        durations[SAMPLES * 95 / 100 - 1]
    );
}

fn main() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("bench.sqlite");
    let empty = Position::new(
        Board::empty(),
        Stone::Black,
        RuleSpec::Freestyle,
        PlayContext::FreePlay,
    );
    let records: Vec<_> = (0..RECORDS)
        .map(|index| make_record(index, &empty))
        .collect();
    let sample = &records[RECORDS / 2];
    let last = sample.tree().nodes().last().unwrap().id();
    let target = sample
        .replay(last, ReplayPolicy::Structural)
        .unwrap()
        .position;
    let rotated = Position::new(
        Symmetry::T1.board(target.board()),
        target.side_to_move(),
        target.rules(),
        target.context(),
    );

    let mut store = RecordStore::open(&path).unwrap();
    let start = Instant::now();
    store.import_batch(&records).unwrap();
    let elapsed = start.elapsed();
    drop(store);
    println!(
        "{} records / {} positions, SQLite {}",
        RECORDS,
        RECORDS * (PLIES + 1),
        rusqlite::version()
    );
    println!(
        "batch insert and commit: {:.3} s, file: {:.1} MiB",
        elapsed.as_secs_f64(),
        std::fs::metadata(&path).unwrap().len() as f64 / (1024.0 * 1024.0)
    );

    let store = RecordStore::open(&path).unwrap();
    let first_query = Instant::now();
    let exact = store.search(&target, MatchMode::Exact, None, 50).unwrap();
    println!(
        "first exact node search after reopen: {:.3} ms",
        first_query.elapsed().as_secs_f64() * 1_000.0
    );
    assert!(exact.iter().any(|hit| hit.source.record_id == sample.id));
    assert!(
        store
            .search(&rotated, MatchMode::Symmetric, None, 50)
            .unwrap()
            .iter()
            .any(|hit| hit.source.record_id == sample.id)
    );
    measure("exact nodes", || {
        store
            .search(&target, MatchMode::Exact, None, 50)
            .unwrap()
            .len()
    });
    measure("symmetric nodes", || {
        store
            .search(&rotated, MatchMode::Symmetric, None, 50)
            .unwrap()
            .len()
    });
    measure("common position, first 50 nodes", || {
        store
            .search(&empty, MatchMode::Exact, None, 50)
            .unwrap()
            .len()
    });
    measure("common position, first 50 record IDs", || {
        store
            .search_records(&empty, MatchMode::Exact, None, 50)
            .unwrap()
            .len()
    });
}
