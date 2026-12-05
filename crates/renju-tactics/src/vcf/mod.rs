pub mod model {
    pub const BOARD_SIZE: usize = 15;
    pub const BOARD_CELLS: usize = 225;
}
// Reuse the SDK's corrected rule implementation, not another copy of viewer rules.
mod blackforbiddenmove {
    pub use renju_core::ForbiddenKind as BlackForbiddenKind;
    use renju_core::{Board, BoardEditor, Cell, Coord, PlayContext, Position, RuleSpec, Stone};
    pub fn is_forbidden(board: [u8; 225], idx: usize) -> Option<BlackForbiddenKind> {
        let at = Coord::from_index(idx).ok()?;
        let board = Board::try_from_cells(&board).ok()?;
        Position::new(board, Stone::Black, RuleSpec::Renju, PlayContext::FreePlay)
            .forbidden(at)
            .ok()
            .flatten()
    }
    pub fn placed_forbidden(
        board: [u8; 225],
        idx: usize,
        check_three: bool,
    ) -> Option<BlackForbiddenKind> {
        assert!(
            check_three,
            "retained VCF calls require full black legality"
        );
        let Ok(at) = Coord::from_index(idx) else {
            return None;
        };
        let Ok(board) = Board::try_from_cells(&board) else {
            return None;
        };
        if board.get(at) != Cell::Black {
            return None;
        }
        let mut editor = BoardEditor::from_board(board);
        editor.remove(at);
        editor
            .into_position(Stone::Black, RuleSpec::Renju, PlayContext::FreePlay)
            .forbidden(at)
            .ok()
            .flatten()
    }
    pub fn forbidden_points(board: [u8; 225]) -> Vec<usize> {
        (0..225)
            .filter(|&i| is_forbidden(board, i).is_some())
            .collect()
    }
}
// Retain upstream private helpers for comparisons and future focused extraction.
#[allow(dead_code, clippy::all)]
pub mod solver;
#[path = "VCFThreat.rs"]
#[allow(dead_code, clippy::all)]
pub mod vcf_threat;
