use super::*;
use renju_core::{Board, PlayContext, Symmetry};
fn position(black: &[(usize, usize)], white: &[(usize, usize)]) -> Position {
    let mut cells = [0; 225];
    for &(x, y) in black {
        cells[y * 15 + x] = 1
    }
    for &(x, y) in white {
        cells[y * 15 + x] = 2
    }
    Position::new(
        Board::try_from_cells(&cells).unwrap(),
        Stone::Black,
        RuleSpec::Renju,
        PlayContext::FreePlay,
    )
}
fn run(p: &Position, k: AnalysisKind) -> AnalysisReport {
    analyze(
        p,
        k,
        &SearchOptions {
            max_depth: 9,
            time_limit_ms: 10_000,
            ..Default::default()
        },
        Arc::default(),
    )
    .unwrap()
}
#[test]
fn separate_single_pv_and_all_variations_and_upstream_agreement() {
    let p = position(&[(4, 7), (5, 7), (6, 7), (7, 7)], &[]);
    let single = run(&p, AnalysisKind::Vcf);
    assert_eq!(single.status, AnalysisStatus::Found);
    assert_eq!(single.pv.len(), 1);
    assert!(single.variations.is_empty());
    let all = run(&p, AnalysisKind::VcfVariations);
    assert_eq!(all.status, AnalysisStatus::Found);
    assert_eq!(all.variations.len(), 2);
    assert!(all.pv.is_empty());
    let old = reference::solver::Solver::solve(
        *p.board().cells(),
        1,
        9,
        Duration::from_secs(10),
        reference::solver::SearchMode::Fast,
    );
    assert!(
        matches!(old,reference::solver::SolveOutcome::Found(path) if path.len()==single.pv.len() && path[0].x==single.pv[0].at.x() as usize)
    );
    let old = creator::Solver::variations_with_cancel(
        *p.board().cells(),
        1,
        9,
        Duration::from_secs(10),
        Arc::default(),
        creator::SearchMode::Fast,
    );
    assert!(
        matches!(old,creator::VariationOutcome::Found(paths) if paths.len()==2 && paths.iter().all(|p|p.len()==1))
    );
    for s in Symmetry::ALL {
        let transformed = Position::new(
            s.board(p.board()),
            Stone::Black,
            RuleSpec::Renju,
            PlayContext::FreePlay,
        );
        let r = run(&transformed, AnalysisKind::VcfVariations);
        assert_eq!(r.variations.len(), 2);
        for path in &all.variations {
            assert!(r.variations.iter().any(|v| v[0].at == s.apply(path[0].at)));
        }
    }
}
#[test]
fn variation_cap_is_partial_and_cancellation_explicit() {
    let p = position(&[(4, 7), (5, 7), (6, 7), (7, 7)], &[]);
    let r = analyze(
        &p,
        AnalysisKind::VcfVariations,
        &SearchOptions {
            max_variations: 1,
            ..Default::default()
        },
        Arc::default(),
    )
    .unwrap();
    assert_eq!(r.status, AnalysisStatus::Partial);
    assert_eq!(r.variations.len(), 1);
    for k in [
        AnalysisKind::Vcf,
        AnalysisKind::Threats,
        AnalysisKind::VcfVariations,
    ] {
        assert_eq!(
            analyze(
                &p,
                k,
                &SearchOptions::default(),
                Arc::new(AtomicBool::new(true))
            )
            .unwrap()
            .status,
            AnalysisStatus::Cancelled
        );
    }
}
#[test]
fn multi_ply_and_depth_bound() {
    let p = position(&[(4, 7), (5, 7), (6, 7), (7, 5), (7, 6)], &[(3, 7)]);
    let r = run(&p, AnalysisKind::Vcf);
    assert_eq!(r.status, AnalysisStatus::Found);
    assert_eq!(r.pv.len(), 3);
    let r = analyze(
        &p,
        AnalysisKind::Vcf,
        &SearchOptions {
            max_depth: 1,
            ..Default::default()
        },
        Arc::default(),
    )
    .unwrap();
    assert_ne!(r.status, AnalysisStatus::Found);
    let all = run(&p, AnalysisKind::VcfVariations);
    assert_eq!(all.status, AnalysisStatus::Found);
    assert!(all.variations.len() >= 2);
    assert!(all.variations.iter().all(|p| p.len() == 3));
}
#[test]
fn quiet_threat_and_empty_position() {
    let p = position(&[(4, 7), (5, 7), (7, 5), (7, 6)], &[(3, 7)]);
    let before = p.clone();
    let r = run(&p, AnalysisKind::Threats);
    assert!(r.threats.contains(&Coord::new(6, 7).unwrap()), "{r:?}");
    assert_eq!(p, before);
    let r = run(&position(&[], &[]), AnalysisKind::Vcf);
    assert_eq!(r.status, AnalysisStatus::NotFound);
}
#[test]
fn checked_options_and_rules() {
    let p = position(&[], &[]);
    for options in [
        SearchOptions {
            max_depth: 0,
            ..Default::default()
        },
        SearchOptions {
            time_limit_ms: 30001,
            ..Default::default()
        },
        SearchOptions {
            max_variations: 513,
            ..Default::default()
        },
    ] {
        assert!(analyze(&p, AnalysisKind::Vcf, &options, Arc::default()).is_err());
    }
    let p = Position::new(
        p.board().clone(),
        Stone::Black,
        RuleSpec::Freestyle,
        PlayContext::FreePlay,
    );
    assert!(
        analyze(
            &p,
            AnalysisKind::Vcf,
            &SearchOptions::default(),
            Arc::default()
        )
        .is_err()
    );
    assert!(serde_json::from_str::<SearchOptions>(r#"{"mode":"long"}"#).is_err());
}
