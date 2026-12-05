use renju_core::Symmetry;
use renju_record::*;
use serde_json::json;
fn initial() -> Position {
    Position::new(
        Board::empty(),
        Stone::Black,
        RuleSpec::Renju,
        PlayContext::FreePlay,
    )
}
fn m(x: usize, y: usize, stone: Stone) -> Move {
    Move {
        at: Coord::new(x, y).unwrap(),
        stone,
    }
}
fn puzzle() -> Puzzle {
    let mut solutions = GameRecord::new(RecordId("solutions".into()), initial());
    let root = solutions.tree().root();
    let a = solutions
        .tree_mut()
        .append(root, RecordAction::Move(m(1, 3, Stone::Black)))
        .unwrap();
    let annotation = solutions
        .tree_mut()
        .append_annotation(
            a,
            NodeAnnotations {
                comment: "keep".into(),
                ..Default::default()
            },
        )
        .unwrap();
    let b = solutions
        .tree_mut()
        .append(annotation, RecordAction::Move(m(2, 5, Stone::White)))
        .unwrap();
    Puzzle {
        format: "renju-puzzle".into(),
        schema_version: 1,
        id: "example".into(),
        initial: PositionPackage::new(initial()),
        solver: Stone::Black,
        goal: PuzzleGoal::Sequence,
        solutions,
        accepted_nodes: vec![b],
        answers_complete: true,
        evidence: SolutionEvidence {
            author: Some("test".into()),
            method: "authored".into(),
            status: "authored".into(),
            max_depth: None,
            time_limit_ms: None,
            extensions: Extensions::new(),
        },
        extensions: Extensions::new(),
    }
}
#[test]
fn portable_roundtrip_and_exact_keys() {
    let mut p = PositionPackage::new(initial());
    p.orientation = 7;
    p.extensions
        .insert("future".into(), json!({"value":"preserved"}));
    p.annotations.extensions.insert(
        "sdkBoard".into(),
        json!({"markers":[{"at":[1,3],"text":"注","color":null}],"arrows":[]}),
    );
    assert_eq!(
        read_position_package(&write_position_package(&p).unwrap()).unwrap(),
        p
    );
    let mut game = Game::from_position(initial()).unwrap();
    game.play(Coord::new(1, 3).unwrap()).unwrap();
    let exact = position_key(game.position(), false);
    assert_eq!(position_from_key(&exact).unwrap(), *game.position());
    let rotated = Position::new(
        Symmetry::T1.board(game.position().board()),
        Stone::White,
        RuleSpec::Renju,
        PlayContext::FreePlay,
    );
    assert_ne!(position_key(&rotated, false), exact);
    assert_eq!(
        position_key(&rotated, true),
        position_key(game.position(), true)
    );
    let side = Position::new(
        rotated.board().clone(),
        Stone::Black,
        RuleSpec::Renju,
        PlayContext::FreePlay,
    );
    assert_ne!(position_key(&side, true), position_key(&rotated, true));
    p.orientation = 8;
    assert!(write_position_package(&p).is_err());
    assert!(position_from_key("rpos1:unknown:b:free:0").is_err());
}
#[test]
fn authored_answers_partial_evidence_and_all_orientations() {
    let mut p = puzzle();
    p.extensions.insert(
        "opening".into(),
        json!({"name":"Taraguchi-10","candidates":[[0,1]]}),
    );
    assert_eq!(read_puzzle(&write_puzzle(&p).unwrap()).unwrap(), p);
    let line = [m(1, 3, Stone::Black), m(2, 5, Stone::White)];
    for (i, s) in Symmetry::ALL.into_iter().enumerate() {
        let shown: Vec<_> = line
            .iter()
            .map(|m| Move {
                at: s.apply(m.at),
                stone: m.stone,
            })
            .collect();
        assert_eq!(
            p.check_answer(&shown, i as u8).unwrap().status,
            AnswerStatus::Accepted
        );
    }
    assert_eq!(
        p.check_answer(&line[..1], 0).unwrap().status,
        AnswerStatus::Prefix
    );
    assert_eq!(
        p.check_answer(&[m(0, 0, Stone::Black)], 0).unwrap().status,
        AnswerStatus::Mismatch
    );
    p.evidence.method = "vcfVariations".into();
    p.evidence.status = "partial".into();
    assert!(p.validate().is_err());
    p.answers_complete = false;
    assert_eq!(
        p.check_answer(&[m(0, 0, Stone::Black)], 0).unwrap().status,
        AnswerStatus::Unknown
    );
    assert!(p.check_answer(&[m(0, 0, Stone::White)], 0).is_err());
    assert!(p.check_answer(&line, 8).is_err());
}
#[test]
fn target_accepts_different_legal_order() {
    let mut p = puzzle();
    let mut game = Game::from_position(initial()).unwrap();
    let a = m(4, 6, Stone::Black);
    let b = m(2, 5, Stone::White);
    let c = m(1, 3, Stone::Black);
    for mv in [a, b, c] {
        game.play(mv.at).unwrap();
    }
    p.goal = PuzzleGoal::ReachPosition {
        target: Box::new(game.position().clone()),
        symmetric: false,
    };
    p.accepted_nodes.clear();
    let result = p.check_answer(&[c, b, a], 0).unwrap();
    assert_eq!(result.status, AnswerStatus::Accepted);
    assert_eq!(result.basis, "targetPosition");
}
#[test]
fn index_preserves_nodes_routes_and_maps_candidates() {
    let mut r = GameRecord::new(RecordId("one".into()), initial());
    let root = r.tree().root();
    let paths = [
        [
            m(1, 3, Stone::Black),
            m(2, 5, Stone::White),
            m(4, 6, Stone::Black),
        ],
        [
            m(4, 6, Stone::Black),
            m(2, 5, Stone::White),
            m(1, 3, Stone::Black),
        ],
    ];
    let mut ends = vec![];
    for path in paths {
        let mut at = root;
        for mv in path {
            at = r.tree_mut().append(at, RecordAction::Move(mv)).unwrap();
        }
        ends.push(at);
    }
    let query = r
        .replay(ends[0], ReplayPolicy::Structural)
        .unwrap()
        .position;
    let mut index = PositionIndex::default();
    index.insert_record(&r).unwrap();
    assert_eq!(index.search(&query, false).len(), 2);
    let s = Symmetry::T1;
    let transformed = Position::new(
        s.board(query.board()),
        query.side_to_move(),
        query.rules(),
        query.context(),
    );
    let matches = index.search(&transformed, true);
    assert_eq!(matches.len(), 2);
    assert_ne!(matches[0].source.node_id, matches[1].source.node_id);
    for hit in matches {
        assert_eq!(
            Symmetry::ALL[hit.to_query as usize].board(hit.position.board()),
            *transformed.board()
        );
    }
    assert!(index.insert_record(&r).is_err());
    index.replace_record(&r).unwrap();
    assert_eq!(index.search(&query, false).len(), 2);
    assert!(index.remove_record(&r.id));
    assert!(index.search(&query, false).is_empty());
}
