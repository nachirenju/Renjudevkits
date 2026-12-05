use renju_record::*;
use serde_json::{Value, json};
fn c(s: &str) -> Coord {
    Coord::parse_label(s).unwrap()
}
fn record() -> GameRecord {
    GameRecord::new(
        RecordId("fixture".into()),
        Position::new(
            Board::empty(),
            Stone::Black,
            RuleSpec::Renju,
            PlayContext::FreePlay,
        ),
    )
}
fn play(r: &mut GameRecord, p: NodeId, s: &str, color: Stone) -> NodeId {
    r.tree_mut()
        .append(
            p,
            RecordAction::Move(Move {
                at: c(s),
                stone: color,
            }),
        )
        .unwrap()
}
fn rich() -> (GameRecord, NodeId) {
    let mut r = record();
    r.metadata.black = Some("黒 & [A] \\ 白".into());
    r.metadata.event = Some("大会".into());
    r.metadata.date = Some("2026-11-13".into());
    r.metadata.result = Some("B+R".into());
    r.metadata.opening.name = Some("Taraguchi-10".into());
    r.metadata.opening.ten_candidates = vec![c("A1"), c("O15")];
    r.metadata.opening.selected = Some(c("A1"));
    r.metadata
        .opening
        .swaps
        .push(json!({"player":"p2","color":"Black"}));
    r.metadata
        .extensions
        .insert("future".into(), json!({"unknown":[1,2]}));
    r.extensions.insert("note".into(), json!(["未知"]));
    let root = r.tree().root();
    let a = play(&mut r, root, "H8", Stone::Black);
    let b = play(&mut r, a, "I9", Stone::White);
    let other = play(&mut r, a, "J10", Stone::White);
    r.tree_mut().promote_mainline(other).unwrap();
    let eval = Evaluation {
        engine: "Rapfi".into(),
        perspective: Some(Stone::Black),
        unit: "engine-score".into(),
        value: json!(512),
        raw: Some("+512".into()),
        depth: Some(20),
        nodes: Some(1000),
        time_ms: Some(42),
        pv: vec![Move {
            at: c("G8"),
            stone: Stone::Black,
        }],
        ..Default::default()
    };
    let ann = NodeAnnotations {
        comment: "三三? ] \\ 日本語\ncomment".into(),
        candidates: vec![Candidate {
            at: c("G8"),
            label: Some("A".into()),
            evaluations: vec![eval.clone()],
            extensions: Extensions::from([("custom".into(), json!(true))]),
        }],
        evaluations: vec![eval],
        tags: vec!["研究".into()],
        sgf: std::collections::BTreeMap::from([
            ("AR".into(), vec!["aa:oo".into()]),
            ("ZZ".into(), vec!["未知".into()]),
        ]),
        extensions: Extensions::from([("future".into(), json!({"a":1}))]),
    };
    let n = r.tree_mut().append_annotation(b, ann).unwrap();
    r.tree_mut()
        .extensions_mut(n)
        .unwrap()
        .insert("node-extra".into(), json!(1));
    (r, n)
}
#[test]
fn json_and_extended_sgf_preserve_every_field() {
    let (r, n) = rich();
    let data = write_json(&r).unwrap();
    assert_eq!(read_json(&data).unwrap(), r);
    let sgf = write_sgf(&r).unwrap();
    assert!(sgf.losses.is_empty());
    let imported = read_sgf(std::str::from_utf8(&sgf.bytes).unwrap()).unwrap();
    assert_eq!(imported, vec![r.clone()]);
    let view = imported[0].replay(n, ReplayPolicy::StrictGame).unwrap();
    assert_eq!(view.history.len(), 2);
    assert_eq!(view.position.board().get(c("I9")), Cell::White);
}
#[test]
fn standard_sgf_reports_losses_and_retains_native_fields() {
    let (r, _) = rich();
    let e = write_sgf_standard(&r).unwrap();
    assert!(e.losses.iter().any(|l| l.field == "evaluations"));
    assert!(e.losses.iter().any(|l| l.field == "opening"));
    let imported = read_sgf(std::str::from_utf8(&e.bytes).unwrap()).unwrap();
    let s = &imported[0];
    assert_eq!(s.metadata.black, r.metadata.black);
    assert!(
        s.tree()
            .nodes()
            .any(|n| n.annotations().comment.contains("日本語"))
    );
    assert!(
        s.tree()
            .nodes()
            .any(|n| n.annotations().sgf.contains_key("ZZ"))
    );
    assert_eq!(
        s.tree().nodes().filter(|n| n.children().len() == 2).count(),
        1
    );
}
#[test]
fn tree_edit_cursor_and_stable_ids() {
    let mut r = record();
    let root = r.tree().root();
    let a = play(&mut r, root, "H8", Stone::Black);
    let b = play(&mut r, root, "G8", Stone::Black);
    let n = r
        .tree_mut()
        .append_annotation(a, NodeAnnotations::default())
        .unwrap();
    assert_eq!(r.tree().siblings(a).unwrap(), vec![b]);
    assert_eq!(r.tree().node(n).unwrap().parent(), Some(a));
    r.tree_mut().promote_mainline(b).unwrap();
    assert_eq!(r.tree().node(root).unwrap().children(), &[b, a]);
    let mut cursor = TreeCursor::new(r.tree());
    cursor.seek(r.tree(), n).unwrap();
    assert_eq!(cursor.current(), n);
    r.tree_mut().remove_subtree(a).unwrap();
    assert!(r.tree().node(n).is_err());
    assert!(cursor.seek(r.tree(), n).is_err());
    let new = play(&mut r, root, "F8", Stone::Black);
    assert_ne!(new, a);
    assert_ne!(new, n);
    r.tree_mut()
        .edit_annotations(new, |a| {
            a.comment = "changed".into();
            a.tags.push("tag".into())
        })
        .unwrap();
    assert_eq!(r.tree().node(new).unwrap().annotations().comment, "changed");
    assert!(r.tree_mut().remove_subtree(root).is_err());
    assert!(
        r.tree_mut()
            .append_annotation(n, NodeAnnotations::default())
            .is_err()
    );
}
#[test]
fn transpositions_keep_nodes_and_histories() {
    let mut r = record();
    let root = r.tree().root();
    let a = play(&mut r, root, "H8", Stone::Black);
    let a = play(&mut r, a, "A1", Stone::White);
    let a = play(&mut r, a, "G8", Stone::Black);
    let b = play(&mut r, root, "G8", Stone::Black);
    let b = play(&mut r, b, "A1", Stone::White);
    let b = play(&mut r, b, "H8", Stone::Black);
    assert_ne!(a, b);
    assert_ne!(r.tree().history(a).unwrap(), r.tree().history(b).unwrap());
    assert_eq!(
        r.replay(a, ReplayPolicy::StrictGame).unwrap().position,
        r.replay(b, ReplayPolicy::StrictGame).unwrap().position
    );
}
#[test]
fn setup_annotation_and_wrong_turn_are_separate() {
    let mut r = record();
    let root = r.tree().root();
    let n = r
        .tree_mut()
        .append(
            root,
            RecordAction::Setup(SetupDelta {
                black: vec![c("A1"), c("B2")],
                next: Some(Stone::White),
                ..Default::default()
            }),
        )
        .unwrap();
    let a = r
        .tree_mut()
        .append_annotation(n, NodeAnnotations::default())
        .unwrap();
    let n = play(&mut r, a, "O15", Stone::White);
    let v = r.replay(n, ReplayPolicy::Structural).unwrap();
    assert_eq!(v.history.len(), 1);
    assert_eq!(v.position.board().get(c("A1")), Cell::Black);
    assert!(r.replay(n, ReplayPolicy::StrictGame).is_err());
    let n = play(&mut r, n, "A1", Stone::White);
    let v = r.replay(n, ReplayPolicy::Structural).unwrap();
    assert!(!v.issues.is_empty());
    assert_eq!(v.position.board().get(c("A1")), Cell::White);
    let sgf = write_sgf(&r).unwrap();
    assert_eq!(
        read_sgf(std::str::from_utf8(&sgf.bytes).unwrap()).unwrap(),
        vec![r]
    );
}
#[test]
fn forbidden_research_is_diagnosed_not_dropped() {
    let mut r = record();
    let mut e = BoardEditor::default();
    for s in ["G8", "I8", "H7", "H9"] {
        e.set(c(s), Cell::Black)
    }
    r.initial = e.into_position(Stone::Black, RuleSpec::Renju, PlayContext::FreePlay);
    let root = r.tree().root();
    let n = play(&mut r, root, "H8", Stone::Black);
    assert!(r.replay(n, ReplayPolicy::StrictGame).is_err());
    let v = r.replay(n, ReplayPolicy::Structural).unwrap();
    assert!(v.issues.iter().any(|i| i.message.contains("DoubleThree")));
    assert_eq!(v.position.board().get(c("H8")), Cell::Black);
}
#[test]
fn malformed_json_is_rejected_without_constructing_invalid_tree() {
    let (r, _) = rich();
    let base: Value = serde_json::from_slice(&write_json(&r).unwrap()).unwrap();
    let mut bad = base.clone();
    bad["schemaVersion"] = json!(2);
    assert!(read_json(&serde_json::to_vec(&bad).unwrap()).is_err());
    let mut bad = base.clone();
    bad["record"]["tree"]["nodes"]["0"]["children"] = json!(["0"]);
    assert!(read_json(&serde_json::to_vec(&bad).unwrap()).is_err());
    let mut bad = base.clone();
    bad["record"]["tree"]["next"] = json!(0);
    assert!(read_json(&serde_json::to_vec(&bad).unwrap()).is_err());
    let mut bad = base.clone();
    bad["record"]["tree"]["nodes"]["1"]["action"]["value"]["at"] = json!([15, 0]);
    assert!(read_json(&serde_json::to_vec(&bad).unwrap()).is_err());
    let mut bad = base.clone();
    bad["record"]["initial"]["board"] = json!([0, 3]);
    assert!(read_json(&serde_json::to_vec(&bad).unwrap()).is_err());
    let mut bad = base;
    bad["futureEnvelope"] = json!(1);
    assert!(read_json(&serde_json::to_vec(&bad).unwrap()).is_err());
    assert!(read_json(b"not-json").is_err());
}
#[test]
fn sdk_unknown_fields_survive_json() {
    let r = record();
    let mut v: Value = serde_json::from_slice(&write_json(&r).unwrap()).unwrap();
    v["record"]["metadata"]["future"] = json!([1, 2]);
    v["record"]["tree"]["future"] = json!({"field":"unknown"});
    v["record"]["tree"]["nodes"]["0"]["future"] = json!(true);
    let a = read_json(&serde_json::to_vec(&v).unwrap()).unwrap();
    let out: Value = serde_json::from_slice(&write_json(&a).unwrap()).unwrap();
    assert_eq!(out, v);
}
#[test]
fn sgf_native_collection_setup_escape_and_pass() {
    let s = r"(;GM[4]FF[4]SZ[15]PB[黒]PW[白]RU[Taraguchi-10]AB[aa:bb]AW[oo]PL[W]C[a\]b\\c]ZZ[x];W[hh](;B[gg])(;B[ii];W[]))(;GM[4]SZ[15];B[hh])";
    let games = read_sgf(s).unwrap();
    assert_eq!(games.len(), 2);
    let r = &games[0];
    assert_eq!(r.initial.side_to_move(), Stone::White);
    assert_eq!(r.initial.board().get(c("A15")), Cell::Black);
    assert_eq!(r.metadata.opening.name.as_deref(), Some("Taraguchi-10"));
    assert_eq!(
        r.tree()
            .node(r.tree().root())
            .unwrap()
            .annotations()
            .comment,
        "a]b\\c"
    );
    let pass = r
        .tree()
        .nodes()
        .find(|n| matches!(n.action(), Some(RecordAction::Pass(_))))
        .unwrap()
        .id();
    assert!(r.replay(pass, ReplayPolicy::StrictGame).is_err());
    assert!(
        !r.replay(pass, ReplayPolicy::Structural)
            .unwrap()
            .issues
            .is_empty()
    );
    let exported = write_sgf(r).unwrap();
    assert_eq!(
        read_sgf(std::str::from_utf8(&exported.bytes).unwrap()).unwrap(),
        vec![r.clone()]
    );
}
#[test]
fn invalid_sgf_and_stale_payload_are_errors() {
    for s in [
        "",
        "(;GM[1];B[hh])",
        "(;GM[4]SZ[19])",
        "(;GM[4];B[pp])",
        "(;GM[4];B[hh]W[ii])",
        "(;GM[4]AB[aa]AW[aa])",
        "(;GM[4]CA[Shift_JIS])",
        "(;GM[4]C[unterminated)",
        "(;GM[4];B[hh])garbage",
        "(;GM[4];B[hh]AB[aa])",
        "(;GM[4]GM[4])",
    ] {
        assert!(read_sgf(s).is_err(), "{s}")
    }
    assert!(read_legacy_viewer_sgf("(;GM[1]SZ[15];B[hh])").is_ok());
    let (r, _) = rich();
    let s = String::from_utf8(write_sgf(&r).unwrap().bytes).unwrap();
    let changed = s.replacen("PB[", "PB[x", 1);
    assert!(read_sgf(&changed).is_err());
}
#[test]
fn root_initial_and_terminal_diagnostics() {
    let mut r = record();
    let mut e = BoardEditor::default();
    for s in ["A1", "B1", "C1", "D1", "E1"] {
        e.set(c(s), Cell::Black)
    }
    r.initial = e.into_position(Stone::White, RuleSpec::Renju, PlayContext::FreePlay);
    assert!(r.replay(r.tree().root(), ReplayPolicy::StrictGame).is_err());
    assert!(
        !r.replay(r.tree().root(), ReplayPolicy::Structural)
            .unwrap()
            .issues
            .is_empty()
    );
}
#[test]
fn duplicate_node_keys_and_setup_atomicity() {
    let mut r = record();
    let root = r.tree().root();
    let before = r.clone();
    assert!(
        r.tree_mut()
            .append(
                root,
                RecordAction::Setup(SetupDelta {
                    black: vec![c("A1")],
                    clear: vec![c("A1")],
                    ..Default::default()
                })
            )
            .is_err()
    );
    assert_eq!(r, before);
    let s = String::from_utf8(write_json(&r).unwrap()).unwrap();
    let v: Value = serde_json::from_str(&s).unwrap();
    let node = serde_json::to_string(&v["record"]["tree"]["nodes"]["0"]).unwrap();
    let mut v = v;
    v["record"]["tree"]["nodes"] = json!("replace-map");
    let s = serde_json::to_string(&v)
        .unwrap()
        .replace("\"replace-map\"", &format!("{{\"0\":{node},\"0\":{node}}}"));
    assert!(read_json(s.as_bytes()).is_err());
}
#[test]
fn legacy_viewer_sgf_compatibility() {
    let source = "(;GM[1]SZ[15];B[gh];W[gg])";
    assert!(read_sgf(source).is_err());
    let mut games = read_legacy_viewer_sgf(source).unwrap();
    let r = games.remove(0);
    let leaf = r
        .tree()
        .nodes()
        .find(|n| n.children().is_empty())
        .unwrap()
        .id();
    let v = r.replay(leaf, ReplayPolicy::StrictGame).unwrap();
    assert_eq!(
        v.history,
        vec![
            Move {
                at: c("G8"),
                stone: Stone::Black
            },
            Move {
                at: c("G9"),
                stone: Stone::White
            }
        ]
    );
    assert_eq!(read_json(&write_json(&r).unwrap()).unwrap(), r);
    let sgf = write_sgf(&r).unwrap();
    assert_eq!(
        read_sgf(std::str::from_utf8(&sgf.bytes).unwrap()).unwrap(),
        vec![r]
    );
}
#[test]
fn sgf_limits_and_unrepresentable_annotations() {
    let deep = format!("(;GM[4]{}{})", ";C[x]".repeat(513), "");
    assert!(read_sgf(&deep).is_err());
    let mut r = record();
    let root = r.tree().root();
    r.tree_mut()
        .edit_annotations(root, |a| {
            a.sgf.insert("B".into(), vec!["hh".into()]);
        })
        .unwrap();
    assert!(write_sgf(&r).is_err());
}
#[test]
fn strict_terminal_and_unknown_move_fields() {
    let mut r = record();
    let root = r.tree().root();
    let mut e = BoardEditor::default();
    for s in ["D8", "E8", "F8", "G8"] {
        e.set(c(s), Cell::Black)
    }
    r.initial = e.into_position(Stone::Black, RuleSpec::Renju, PlayContext::FreePlay);
    let win = play(&mut r, root, "H8", Stone::Black);
    let after = play(&mut r, win, "A1", Stone::White);
    assert!(r.replay(after, ReplayPolicy::StrictGame).is_err());
    assert!(
        r.replay(after, ReplayPolicy::Structural)
            .unwrap()
            .issues
            .iter()
            .any(|i| i.message.contains("GameOver"))
    );
    let mut v: Value = serde_json::from_slice(&write_json(&r).unwrap()).unwrap();
    v["record"]["tree"]["nodes"]["1"]["action"]["value"]["new_move_field"] = json!(1);
    assert!(read_json(&serde_json::to_vec(&v).unwrap()).is_err());
}
#[test]
fn large_allocator_is_preserved_as_decimal_string() {
    let r = record();
    let mut v: Value = serde_json::from_slice(&write_json(&r).unwrap()).unwrap();
    v["record"]["tree"]["next"] = json!("9007199254740993");
    let mut r = read_json(&serde_json::to_vec(&v).unwrap()).unwrap();
    let root = r.tree().root();
    let n = r
        .tree_mut()
        .append_annotation(root, NodeAnnotations::default())
        .unwrap();
    assert_eq!(String::from(n), "9007199254740993");
    let v: Value = serde_json::from_slice(&write_json(&r).unwrap()).unwrap();
    assert_eq!(v["record"]["tree"]["next"], json!("9007199254740994"));
}
#[test]
fn format_selection_and_invalid_utf8() {
    assert!(RecordFormat::try_from("lib").is_err());
    assert!(read_records(&[0xff], RecordFormat::Sgf).is_err());
    assert!(read_records(b"binary", RecordFormat::SdkJson).is_err());
    let r = record();
    assert_eq!(
        read_records(&write_json(&r).unwrap(), RecordFormat::SdkJson).unwrap(),
        vec![r]
    );
}
