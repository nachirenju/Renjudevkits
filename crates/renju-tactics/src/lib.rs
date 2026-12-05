//! Bounded viewer-derived VCF and quiet Threat analysis. No GUI/process/DB dependencies.
mod vcf;
#[cfg(test)]
#[allow(dead_code, clippy::all)]
#[rustfmt::skip]
#[path = "../tests/reference/viewer.rs"]
mod reference;
#[cfg(test)]
#[allow(dead_code, clippy::all)]
#[rustfmt::skip]
#[path = "../tests/reference/creator_baseline.rs"]
mod creator;
#[cfg(test)]
mod model {
    pub const BOARD_SIZE: usize = 15;
    pub const BOARD_CELLS: usize = 225;
}
#[cfg(test)]
mod tests;
use renju_core::{Coord, Game, Move, Position, RuleSpec, Stone};
use serde::{Deserialize, Serialize};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;
use vcf::{
    solver::{SearchMode, SolveOutcome, Solver},
    vcf_threat::ThreatSearchOutcome,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AnalysisKind {
    Vcf,
    Threats,
    VcfVariations,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VcfMode {
    #[default]
    Fast,
    Shortest,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct SearchOptions {
    pub attacker: Option<Stone>,
    pub max_depth: usize,
    pub time_limit_ms: u64,
    pub mode: VcfMode,
    pub max_variations: usize,
}
impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            attacker: None,
            max_depth: 31,
            time_limit_ms: 1000,
            mode: VcfMode::Fast,
            max_variations: 128,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AnalysisStatus {
    Found,
    NotFound,
    Incomplete,
    Timeout,
    Cancelled,
    Complete,
    Partial,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisReport {
    pub kind: AnalysisKind,
    pub attacker: Stone,
    pub status: AnalysisStatus,
    pub pv: Vec<Move>,
    pub threats: Vec<Coord>,
    pub variations: Vec<Vec<Move>>,
}

pub fn analyze(
    position: &Position,
    kind: AnalysisKind,
    options: &SearchOptions,
    cancel: Arc<AtomicBool>,
) -> Result<AnalysisReport, String> {
    if position.rules() != RuleSpec::Renju {
        return Err("VCF/Threat currently supports Renju rules only".into());
    }
    if options.max_depth == 0
        || options.max_depth > 225
        || options.time_limit_ms == 0
        || options.time_limit_ms > 30_000
    {
        return Err("maxDepth must be 1..225 and timeLimitMs 1..30000".into());
    }
    if options.max_variations == 0 || options.max_variations > 512 {
        return Err("maxVariations must be 1..512".into());
    }
    Game::from_position(position.clone())
        .map_err(|e| format!("analysis requires a nonterminal position: {e}"))?;
    let attacker = options.attacker.unwrap_or(position.side_to_move());
    let mut report = AnalysisReport {
        kind,
        attacker,
        status: AnalysisStatus::Cancelled,
        pv: vec![],
        threats: vec![],
        variations: vec![],
    };
    if cancel.load(Ordering::Relaxed) {
        return Ok(report);
    }
    let mode = match options.mode {
        VcfMode::Fast => SearchMode::Fast,
        VcfMode::Shortest => SearchMode::Shortest,
    };
    let board = *position.board().cells();
    let turn = if attacker == Stone::Black { 1 } else { 2 };
    let limit = Duration::from_millis(options.time_limit_ms);
    match kind {
        AnalysisKind::Vcf => {
            let result = Solver::solve_with_cancel(
                board,
                turn,
                options.max_depth,
                limit,
                cancel.clone(),
                mode,
            );
            report.status = match result {
                SolveOutcome::Found(path) => {
                    report.pv = path
                        .into_iter()
                        .map(|m| {
                            Ok(Move {
                                at: Coord::new(m.x, m.y).map_err(|e| e.to_string())?,
                                stone: match m.color {
                                    1 => Stone::Black,
                                    2 => Stone::White,
                                    _ => return Err("invalid solver color".into()),
                                },
                            })
                        })
                        .collect::<Result<_, String>>()?;
                    AnalysisStatus::Found
                }
                SolveOutcome::NotFound => AnalysisStatus::NotFound,
                SolveOutcome::Incomplete => AnalysisStatus::Incomplete,
                SolveOutcome::Timeout => AnalysisStatus::Timeout,
                SolveOutcome::Cancelled => AnalysisStatus::Cancelled,
                SolveOutcome::TacticalFound(_) => return Err("unexpected VCT-only outcome".into()),
            };
        }
        AnalysisKind::Threats => {
            let result = Solver::find_vcf_threats_reusing_cache(
                board,
                turn,
                options.max_depth,
                limit,
                mode,
                Some(cancel.clone()),
            );
            let (status, points) = match result {
                ThreatSearchOutcome::Complete(p) => (AnalysisStatus::Complete, p),
                ThreatSearchOutcome::Partial(p) => (AnalysisStatus::Partial, p),
                ThreatSearchOutcome::Cancelled => (AnalysisStatus::Cancelled, vec![]),
            };
            report.status = status;
            report.threats = points
                .into_iter()
                .map(|m| Coord::new(m.x, m.y).map_err(|e| e.to_string()))
                .collect::<Result<_, _>>()?;
        }
        AnalysisKind::VcfVariations => {
            use vcf::solver::variations::VariationOutcome;
            let result = Solver::variations_with_cancel(
                board,
                turn,
                options.max_depth,
                limit,
                cancel.clone(),
                options.max_variations,
            );
            let (status, paths) = match result {
                VariationOutcome::Found(p) => (AnalysisStatus::Found, p),
                VariationOutcome::NotFound => (AnalysisStatus::NotFound, vec![]),
                VariationOutcome::Partial(p) => (AnalysisStatus::Partial, p),
                VariationOutcome::Cancelled => (AnalysisStatus::Cancelled, vec![]),
            };
            report.status = status;
            report.variations = paths
                .into_iter()
                .map(|path| {
                    path.into_iter()
                        .map(|m| {
                            Ok(Move {
                                at: Coord::new(m.x, m.y).map_err(|e| e.to_string())?,
                                stone: match m.color {
                                    1 => Stone::Black,
                                    2 => Stone::White,
                                    _ => return Err("invalid variation color".into()),
                                },
                            })
                        })
                        .collect::<Result<Vec<_>, String>>()
                })
                .collect::<Result<_, _>>()?;
            report.variations.sort_by_key(|p| {
                (
                    p.len(),
                    p.iter()
                        .map(|m| (m.at.index(), if m.stone == Stone::Black { 1 } else { 2 }))
                        .collect::<Vec<_>>(),
                )
            });
            report.variations.dedup();
        }
    }
    if cancel.load(Ordering::Relaxed) {
        report.status = AnalysisStatus::Cancelled;
        report.pv.clear();
        report.threats.clear();
        report.variations.clear();
        return Ok(report);
    }
    // Defense in depth: never expose a PV with illegal colors/turns or placements.
    for path in std::iter::once(&report.pv).chain(report.variations.iter()) {
        let replay = Position::new(
            position.board().clone(),
            attacker,
            position.rules(),
            position.context(),
        );
        let mut game = Game::from_position(replay).map_err(|e| e.to_string())?;
        for mv in path {
            if mv.stone != game.position().side_to_move() {
                return Err("solver PV turn mismatch".into());
            }
            game.play(mv.at)
                .map_err(|e| format!("invalid solver PV: {e}"))?;
        }
    }
    Ok(report)
}
