// Adapted from VCF/src/solver.rs solve_all_at / verify_all_move.
// Normal VCF remains in VCF.rs; this module enumerates separate variation results.
use super::*;
pub(crate) enum VariationOutcome {
    Found(Vec<Vec<Move>>),
    NotFound,
    Partial(Vec<Vec<Move>>),
    Cancelled,
}
enum SearchAll {
    Found(Vec<Vec<Move>>),
    NotFound,
    Incomplete,
    Timeout,
    Cancelled,
}
impl Solver {
    pub(crate) fn variations_with_cancel(
        board: [u8; BOARD_CELLS],
        turn: u8,
        max_depth: usize,
        time_limit: Duration,
        cancel: Arc<AtomicBool>,
        max_variations: usize,
    ) -> VariationOutcome {
        let mut solver = Self::new_with_cancel(board, time_limit, cancel, SearchMode::Fast);
        solver.variation_limit = max_variations;
        match solver.solve_all_at(turn, 0, max_depth) {
            SearchAll::Found(mut paths) => {
                paths.sort_by_key(|p| p.len());
                VariationOutcome::Found(paths)
            }
            SearchAll::NotFound => VariationOutcome::NotFound,
            SearchAll::Incomplete | SearchAll::Timeout => {
                VariationOutcome::Partial(solver.variation_result)
            }
            SearchAll::Cancelled => VariationOutcome::Cancelled,
        }
    }
    fn placed_black_move_is_legal(&mut self, x: usize, y: usize) -> bool {
        self.check_win(x, y, BLACK) || self.forbidden(x, y, true).is_none()
    }
    fn solve_all_at(&mut self, turn: u8, depth: usize, max_depth: usize) -> SearchAll {
        if self.timed_out() {
            return SearchAll::Timeout;
        }
        if self.cancelled() {
            return SearchAll::Cancelled;
        }
        if depth >= max_depth {
            return SearchAll::NotFound;
        }

        let rest = max_depth - depth;
        let opponent_wins = self.winning_moves(other(turn));
        let key = if self.mode == SearchMode::Long {
            if self
                .legacy_tt
                .get(&self.hash)
                .is_some_and(|&cached| cached >= rest)
            {
                return SearchAll::NotFound;
            }
            None
        } else {
            let key = self.tt_key(turn, &opponent_wins);
            if self.tt.get(&key).is_some_and(|&cached| cached >= rest) {
                return SearchAll::NotFound;
            }
            Some(key)
        };
        let attacks = if self.mode == SearchMode::Long {
            self.vcf_attacks_legacy(turn, &opponent_wins)
        } else {
            self.vcf_attacks(turn, &opponent_wins)
                .into_iter()
                .map(|a| a.mv)
                .collect()
        };
        let mut paths = Vec::new();

        for attack in attacks {
            match self.verify_all_move(attack, turn, depth, max_depth) {
                SearchAll::Found(branches) => {
                    for mut branch in branches {
                        branch.insert(
                            0,
                            Move {
                                x: attack % BOARD_SIZE,
                                y: attack / BOARD_SIZE,
                                color: turn,
                            },
                        );
                        paths.push(branch);
                        if depth == 0 {
                            self.variation_result = paths.clone();
                        }
                        if paths.len() >= self.variation_limit {
                            return SearchAll::Incomplete;
                        }
                    }
                }
                SearchAll::NotFound => {}
                SearchAll::Incomplete => return SearchAll::Incomplete,
                SearchAll::Timeout => return SearchAll::Timeout,
                SearchAll::Cancelled => return SearchAll::Cancelled,
            }
        }

        if paths.is_empty() {
            if self.mode == SearchMode::Long {
                self.legacy_tt.insert(self.hash, rest);
            } else if let Some(key) = key {
                self.tt.insert(key, rest);
            }
            SearchAll::NotFound
        } else {
            SearchAll::Found(paths)
        }
    }
    fn verify_all_move(
        &mut self,
        attack: usize,
        turn: u8,
        depth: usize,
        max_depth: usize,
    ) -> SearchAll {
        if self.timed_out() {
            return SearchAll::Timeout;
        }
        if self.cancelled() {
            return SearchAll::Cancelled;
        }
        let (ax, ay) = xy(attack);
        self.put(attack, turn);
        if turn == BLACK && !self.placed_black_move_is_legal(ax, ay) {
            self.remove(attack, turn);
            return SearchAll::NotFound;
        }
        if self.check_win(ax, ay, turn) || self.valid_straight_four(ax, ay, turn) {
            self.remove(attack, turn);
            return SearchAll::Found(vec![Vec::new()]);
        }
        if depth + 2 > max_depth {
            self.remove(attack, turn);
            return SearchAll::NotFound;
        }

        let opponent = other(turn);
        let mut defenses = self.vcf_defenses(turn, attack);
        if defenses.is_empty() {
            self.remove(attack, turn);
            return SearchAll::Found(vec![Vec::new()]);
        }
        if opponent == BLACK {
            defenses.retain(|&idx| {
                let (x, y) = xy(idx);
                self.board.set(idx, BLACK);
                let valid = self.placed_black_move_is_legal(x, y);
                self.board.clear(idx);
                valid
            });
            if defenses.is_empty() {
                self.remove(attack, turn);
                return SearchAll::Found(vec![Vec::new()]);
            }
        }

        let mut paths = Vec::new();
        for defense in defenses {
            let (dx, dy) = xy(defense);
            self.put(defense, opponent);
            let result = if opponent == BLACK && !self.placed_black_move_is_legal(dx, dy) {
                // A forbidden black defense is unavailable and therefore cannot
                // refute this attacking line.
                SearchAll::Found(Vec::new())
            } else if self.check_win(dx, dy, opponent) {
                SearchAll::NotFound
            } else {
                self.solve_all_at(turn, depth + 2, max_depth)
            };
            self.remove(defense, opponent);

            match result {
                SearchAll::Found(branches) => {
                    if branches.is_empty() {
                        continue;
                    }
                    for mut branch in branches {
                        branch.insert(
                            0,
                            Move {
                                x: dx,
                                y: dy,
                                color: opponent,
                            },
                        );
                        paths.push(branch);
                        if paths.len() >= self.variation_limit {
                            self.remove(attack, turn);
                            return SearchAll::Incomplete;
                        }
                    }
                }
                // One defense that survives refutes this attacking move.
                SearchAll::NotFound => {
                    self.remove(attack, turn);
                    return SearchAll::NotFound;
                }
                SearchAll::Incomplete => {
                    self.remove(attack, turn);
                    return SearchAll::Incomplete;
                }
                SearchAll::Timeout => {
                    self.remove(attack, turn);
                    return SearchAll::Timeout;
                }
                SearchAll::Cancelled => {
                    self.remove(attack, turn);
                    return SearchAll::Cancelled;
                }
            }
        }
        self.remove(attack, turn);
        SearchAll::Found(paths)
    }
}
