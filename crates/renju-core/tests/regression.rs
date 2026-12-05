use renju_core::*;
#[allow(dead_code, clippy::all)]
mod model {
    pub const BOARD_SIZE: usize = 15;
    pub const BOARD_CELLS: usize = 225;
}
#[allow(dead_code, clippy::all)]
mod viewer_baseline;
fn c(x: usize, y: usize) -> Coord {
    Coord::new(x, y).unwrap()
}
fn position(
    black: &[(usize, usize)],
    white: &[(usize, usize)],
    side: Stone,
    r: RuleSpec,
) -> Position {
    let mut e = BoardEditor::default();
    for &(x, y) in black {
        e.set(c(x, y), Cell::Black)
    }
    for &(x, y) in white {
        e.set(c(x, y), Cell::White)
    }
    e.into_position(side, r, PlayContext::FreePlay)
}
#[test]
fn all_coordinates() {
    for i in 0..225 {
        let p = Coord::from_index(i).unwrap();
        assert_eq!(p.index(), i);
        assert_eq!(Coord::parse_label(&p.label()), Ok(p));
    }
    for (x, y) in [(15, 0), (0, 15), (usize::MAX, 0)] {
        assert!(Coord::new(x, y).is_err())
    }
    for s in [
        "",
        "あ1",
        "A0",
        "P1",
        "A16",
        "a-1",
        "A9999999999999999999999999",
    ] {
        assert!(Coord::parse_label(s).is_err())
    }
    assert!(Coord::from_index(225).is_err());
    assert!(Board::try_from_cells(&[0; 224]).is_err());
    assert!(Board::try_from_cells(&[3; 225]).is_err());
}
#[test]
fn d4_exhaustive() {
    for s in Symmetry::ALL {
        let mut seen = [false; 225];
        for i in 0..225 {
            let p = Coord::from_index(i).unwrap();
            let q = s.apply(p);
            assert!(!seen[q.index()]);
            seen[q.index()] = true;
            assert_eq!(s.inverse().apply(q), p);
            for t in Symmetry::ALL {
                assert_eq!(s.then(t).apply(p), t.apply(q));
            }
        }
    }
}
#[test]
fn keys_and_candidates() {
    let p = position(&[(1, 2), (7, 8)], &[(11, 4)], Stone::White, RuleSpec::Renju);
    let base = canonicalize(&p);
    for s in Symmetry::ALL {
        let rotated = Position::new(s.board(p.board()), p.side_to_move(), p.rules(), p.context());
        let canon = canonicalize(&rotated);
        assert_eq!(canon.key, base.key);
        let next = c(4, 5);
        assert_eq!(
            canon
                .to_canonical
                .inverse()
                .apply(canon.to_canonical.apply(next)),
            next
        );
    }
    assert_ne!(
        exact_key(&p),
        exact_key(&Position::new(
            p.board().clone(),
            Stone::Black,
            p.rules(),
            p.context()
        ))
    );
    assert_ne!(
        canonicalize(&p).key,
        canonicalize(&Position::new(
            p.board().clone(),
            p.side_to_move(),
            RuleSpec::Freestyle,
            p.context()
        ))
        .key
    );
    let center = position(&[(7, 7)], &[], Stone::White, RuleSpec::Renju);
    assert_eq!(canonicalize(&center).to_canonical, Symmetry::T0);
    assert_eq!(
        legacy_viewer_hash(position(&[(0, 0)], &[], Stone::White, RuleSpec::Renju).board()).0,
        0x01ea9646dd4cfdad
    );
}
#[derive(serde::Deserialize)]
struct Case {
    black: Vec<[usize; 2]>,
    white: Vec<[usize; 2]>,
    candidate: [usize; 2],
    #[serde(rename = "type")]
    kind: Option<String>,
}
#[test]
fn corpus_all_symmetries_and_legacy_differences() {
    let Ok(path) = std::env::var("RENJU_PRIVATE_REFERENCE_CASES") else {
        eprintln!("Set RENJU_PRIVATE_REFERENCE_CASES to run the private 603-position regression");
        return;
    };
    let input = std::fs::read_to_string(path).expect("cannot read private reference cases");
    let cases: Vec<Case> = serde_json::from_str(&input).expect("invalid private reference cases");
    assert_eq!(cases.len(), 603);
    let mut differences = vec![];
    for (i, case) in cases.iter().enumerate() {
        let b: Vec<_> = case.black.iter().map(|&[x, y]| (x, y)).collect();
        let w: Vec<_> = case.white.iter().map(|&[x, y]| (x, y)).collect();
        let p = position(&b, &w, Stone::Black, RuleSpec::Renju);
        let at = c(case.candidate[0], case.candidate[1]);
        let expected = match case.kind.as_deref() {
            Some("長連") => Some(ForbiddenKind::Overline),
            Some("四四") => Some(ForbiddenKind::DoubleFour),
            Some("三三") => Some(ForbiddenKind::DoubleThree),
            None => None,
            _ => panic!(),
        };
        let actual = p.forbidden(at).unwrap();
        assert_eq!(actual, expected, "case {i}");
        if actual.map(|k| k.as_str())
            != viewer_baseline::is_forbidden(*p.board().cells(), at.index()).map(|k| k.as_str())
        {
            differences.push(i)
        }
        for s in Symmetry::ALL {
            let q = Position::new(s.board(p.board()), Stone::Black, p.rules(), p.context());
            assert_eq!(
                q.forbidden(s.apply(at)).unwrap(),
                expected,
                "case {i}, {s:?}"
            );
        }
    }
    assert_eq!(differences, vec![225, 245]);
}
#[test]
fn same_line_double_four() {
    let p = position(
        &[(3, 7), (5, 7), (6, 7), (9, 7)],
        &[],
        Stone::Black,
        RuleSpec::Renju,
    );
    assert_eq!(p.forbidden(c(7, 7)), Ok(Some(ForbiddenKind::DoubleFour)));
}
#[test]
fn wins_fouls_and_history() {
    for r in [RuleSpec::Renju, RuleSpec::ExactFive, RuleSpec::Freestyle] {
        for side in [Stone::Black, Stone::White] {
            let stones = [(3, 7), (4, 7), (5, 7), (6, 7)];
            let p = if side == Stone::Black {
                position(&stones, &[], side, r)
            } else {
                position(&[], &stones, side, r)
            };
            let mut g = Game::from_position(p.clone()).unwrap();
            assert_eq!(g.play(c(7, 7)), Ok(MoveEffect::Win { winner: side }));
            assert_eq!(g.play(c(0, 0)), Err(Error::GameOver));
            let end = g.position().clone();
            g.undo();
            assert_eq!(g.position(), &p);
            assert_eq!(g.status(), MoveEffect::Continue);
            g.redo();
            assert_eq!(g.position(), &end);
            assert_eq!(g.status(), MoveEffect::Win { winner: side });
        }
    }
    let stones = [(3, 7), (4, 7), (5, 7), (7, 7), (8, 7)];
    for side in [Stone::Black, Stone::White] {
        let p = if side == Stone::Black {
            position(&stones, &[], side, RuleSpec::Renju)
        } else {
            position(&[], &stones, side, RuleSpec::Renju)
        };
        assert_eq!(
            p.inspect(c(6, 7)),
            if side == Stone::Black {
                Err(Error::Forbidden(ForbiddenKind::Overline))
            } else {
                Ok(MoveEffect::Win { winner: side })
            }
        );
    }
    let p = position(
        &[
            (3, 7),
            (4, 7),
            (5, 7),
            (6, 7),
            (7, 4),
            (7, 5),
            (7, 6),
            (7, 8),
            (7, 9),
        ],
        &[],
        Stone::Black,
        RuleSpec::Renju,
    );
    assert_eq!(
        p.inspect(c(7, 7)),
        Ok(MoveEffect::Win {
            winner: Stone::Black
        })
    );
}
#[test]
fn setup_and_redo_branch() {
    let p = position(&[(1, 1), (2, 2)], &[], Stone::White, RuleSpec::Renju);
    let mut g = Game::from_position(p.clone()).unwrap();
    g.play(c(3, 3)).unwrap();
    g.play(c(4, 4)).unwrap();
    g.undo();
    g.undo();
    assert_eq!(g.position(), &p);
    g.redo();
    g.play(c(5, 5)).unwrap();
    assert!(g.redo().is_none());
    let old = g.position().clone();
    assert_eq!(g.play(c(1, 1)), Err(Error::Occupied));
    assert_eq!(g.position(), &old);
}
