use renju_core::*;
use std::collections::BTreeSet;
fn c(x: usize, y: usize) -> Coord {
    Coord::new(x, y).unwrap()
}
fn p(black: &[(usize, usize)], white: &[(usize, usize)], rules: RuleSpec) -> Position {
    let mut editor = BoardEditor::default();
    for &(x, y) in black {
        editor.set(c(x, y), Cell::Black)
    }
    for &(x, y) in white {
        editor.set(c(x, y), Cell::White)
    }
    editor.into_position(Stone::White, rules, PlayContext::FreePlay)
}
fn row(text: &str, stone: Stone, rules: RuleSpec) -> Position {
    let mut editor = BoardEditor::default();
    for (i, ch) in text.chars().enumerate() {
        match ch {
            'X' => editor.set(c(i, 7), stone.into()),
            '#' => editor.set(c(i, 7), stone.other().into()),
            _ => (),
        }
    }
    editor.into_position(stone.other(), rules, PlayContext::FreePlay)
}
fn horizontal(position: &Position, kind: PatternKind, stone: Stone) -> Vec<PatternLine> {
    position
        .detect_patterns()
        .into_iter()
        .filter(|v| v.kind == kind && v.stone == stone && v.stones.iter().all(|p| p.y() == 7))
        .collect()
}
#[test]
fn fives_are_maximal_and_obey_stone_rules() {
    for stone in [Stone::Black, Stone::White] {
        for rules in [RuleSpec::Renju, RuleSpec::ExactFive, RuleSpec::Freestyle] {
            let five = row("...XXXXX...", stone, rules);
            let lines = horizontal(&five, PatternKind::Five, stone);
            assert_eq!(lines.len(), 1);
            assert_eq!(lines[0].stones.len(), 5);
            assert!(lines[0].extensions.is_empty());
            assert!(horizontal(&five, PatternKind::Four, stone).is_empty());
            let six = row("...XXXXXX...", stone, rules);
            let expected =
                rules == RuleSpec::Freestyle || (rules == RuleSpec::Renju && stone == Stone::White);
            let lines = horizontal(&six, PatternKind::Five, stone);
            assert_eq!(lines.len(), usize::from(expected));
            if expected {
                assert_eq!(lines[0].stones.len(), 6);
                assert!(horizontal(&six, PatternKind::Four, stone).is_empty());
            }
        }
    }
}
#[test]
fn straight_four_is_one_shape_and_other_fours_retain_their_gap() {
    let same_axis = row("...X.XXX.X...", Stone::Black, RuleSpec::Renju);
    let distinct = horizontal(&same_axis, PatternKind::Four, Stone::Black);
    assert_eq!(distinct.len(), 2); // Different four-stone sets in the same direction remain separate.
    assert_ne!(distinct[0].stones, distinct[1].stones);
    for stone in [Stone::Black, Stone::White] {
        let open = row("...XXXX...", stone, RuleSpec::Renju);
        let lines = horizontal(&open, PatternKind::StraightFour, stone);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].extensions, vec![c(2, 7), c(7, 7)]);
        assert!(horizontal(&open, PatternKind::Four, stone).is_empty());
        for text in [
            "..#XXXX..",
            "...XXX.X..",
            "...XX.XX..",
            "...X.XXX..",
            "XXXX......",
        ] {
            let lines = horizontal(&row(text, stone, RuleSpec::Renju), PatternKind::Four, stone);
            assert_eq!(lines.len(), 1, "{text}");
            assert_eq!(lines[0].stones.len(), 4);
            assert_eq!(lines[0].extensions.len(), 1);
        }
        for text in ["..#XXXX#..", "..XX#XX...", "..XXX....."] {
            assert!(
                horizontal(&row(text, stone, RuleSpec::Renju), PatternKind::Four, stone).is_empty(),
                "{text}"
            );
        }
    }
}
#[test]
fn open_threes_include_broken_threes_and_exclude_blocked_and_edge_shapes() {
    for stone in [Stone::Black, Stone::White] {
        for text in ["....XXX....", "....XX.X....", "....X.XX...."] {
            let lines = horizontal(
                &row(text, stone, RuleSpec::Renju),
                PatternKind::OpenThree,
                stone,
            );
            assert_eq!(lines.len(), 1, "{text}");
            assert_eq!(lines[0].stones.len(), 3);
        }
        for text in [
            "XXX.......",
            "...#XXX....",
            "....XXX#..",
            "....X.X.X....",
            "....#XX.X....",
        ] {
            assert!(
                horizontal(
                    &row(text, stone, RuleSpec::Renju),
                    PatternKind::OpenThree,
                    stone
                )
                .is_empty(),
                "{text}"
            );
        }
    }
}
#[test]
fn two_is_a_legal_open_three_with_any_one_stone_removed() {
    for (text, expected) in [
        (".....XX.....", vec![3, 4, 7, 8]),
        (".....X.X....", vec![4, 6, 8]),
        (".....X..X...", vec![6, 7]),
    ] {
        for stone in [Stone::Black, Stone::White] {
            let shapes = horizontal(&row(text, stone, RuleSpec::Renju), PatternKind::Two, stone);
            assert_eq!(shapes.len(), 1, "{text}");
            assert_eq!(
                shapes[0].extensions,
                expected.iter().map(|&x| c(x, 7)).collect::<Vec<_>>()
            );
        }
    }
    for text in [
        ".....X...X..",
        "..#.XX.#....",
        "#XX.........",
        ".....XX#....",
    ] {
        assert!(
            horizontal(
                &row(text, Stone::Black, RuleSpec::Renju),
                PatternKind::Two,
                Stone::Black
            )
            .is_empty(),
            "{text}"
        );
    }
}
#[test]
fn pseudo_three_extensions_are_rejected_by_the_existing_forbidden_checker() {
    let horizontal_stones = vec![(5, 7), (6, 7), (7, 7)];
    for vertical in [vec![4, 5, 6, 8, 9], vec![4, 5, 6]] {
        let mut black = horizontal_stones.clone();
        for x in [4, 8] {
            for &y in &vertical {
                black.push((x, y));
            }
        }
        let position = p(&black, &[], RuleSpec::Renju);
        let expected = if vertical.len() == 5 {
            ForbiddenKind::Overline
        } else {
            ForbiddenKind::DoubleFour
        };
        assert_eq!(position.forbidden(c(4, 7)), Ok(Some(expected)));
        assert_eq!(position.forbidden(c(8, 7)), Ok(Some(expected)));
        assert!(
            horizontal(&position, PatternKind::OpenThree, Stone::Black)
                .iter()
                .all(|s| s.stones != vec![c(5, 7), c(6, 7), c(7, 7)])
        );
        let freestyle = p(&black, &[], RuleSpec::Freestyle);
        assert_eq!(
            horizontal(&freestyle, PatternKind::OpenThree, Stone::Black)
                .iter()
                .any(|s| s.stones == vec![c(5, 7), c(6, 7), c(7, 7)]),
            vertical.len() == 3
        ); // Overline already wins in freestyle; it is not a three extension.
    }
}
#[test]
fn double_three_and_simultaneous_five_do_not_make_an_active_three() {
    let black = vec![
        (5, 7),
        (6, 7),
        (7, 7),
        (4, 6),
        (4, 8),
        (3, 6),
        (5, 8),
        (8, 4),
        (8, 5),
        (8, 6),
        (8, 8),
        (8, 9),
    ];
    let position = p(&black, &[], RuleSpec::Renju);
    assert_eq!(
        position.forbidden(c(4, 7)),
        Ok(Some(ForbiddenKind::DoubleThree))
    );
    assert!(
        horizontal(&position, PatternKind::OpenThree, Stone::Black)
            .iter()
            .all(|s| s.stones != vec![c(5, 7), c(6, 7), c(7, 7)])
    );
    let mut white = vec![(5, 7), (6, 7), (7, 7)];
    for x in [4, 8] {
        for y in 3..7 {
            white.push((x, y));
        }
    }
    let position = p(&[], &white, RuleSpec::Renju);
    assert!(
        horizontal(&position, PatternKind::OpenThree, Stone::White)
            .iter()
            .all(|s| s.stones != vec![c(5, 7), c(6, 7), c(7, 7)])
    );
}
#[test]
fn both_colors_crossings_purity_and_all_symmetries() {
    let position = p(
        &[(4, 3), (5, 3), (6, 3), (7, 3), (9, 7), (9, 8), (9, 9)],
        &[(3, 10), (4, 10), (6, 10), (8, 4), (10, 6)],
        RuleSpec::Renju,
    );
    let before = exact_key(&position);
    let patterns = position.detect_patterns();
    assert_eq!(
        patterns,
        Position::new(
            position.board().clone(),
            Stone::Black,
            position.rules(),
            position.context()
        )
        .detect_patterns()
    );
    assert_eq!(exact_key(&position), before);
    assert!(
        patterns
            .iter()
            .any(|p| p.kind == PatternKind::StraightFour && p.stone == Stone::Black)
    );
    assert!(patterns.iter().any(|p| p.kind == PatternKind::OpenThree));
    assert!(
        patterns
            .iter()
            .any(|p| p.kind == PatternKind::Two && p.stone == Stone::White)
    );
    let key = |p: PatternLine| {
        let mut stones: Vec<_> = p.stones.iter().map(|p| p.index()).collect();
        stones.sort();
        let mut extensions: Vec<_> = p.extensions.iter().map(|p| p.index()).collect();
        extensions.sort();
        (
            p.kind,
            if p.stone == Stone::Black { 1 } else { 2 },
            stones,
            extensions,
        )
    };
    for symmetry in Symmetry::ALL {
        let rotated = Position::new(
            symmetry.board(position.board()),
            position.side_to_move(),
            position.rules(),
            position.context(),
        );
        let expected: BTreeSet<_> = patterns
            .iter()
            .cloned()
            .map(|mut p| {
                p.stones = p.stones.into_iter().map(|c| symmetry.apply(c)).collect();
                p.extensions = p
                    .extensions
                    .into_iter()
                    .map(|c| symmetry.apply(c))
                    .collect();
                key(p)
            })
            .collect();
        let actual: BTreeSet<_> = rotated.detect_patterns().into_iter().map(&key).collect();
        assert_eq!(actual, expected, "{symmetry:?}");
    }
}
