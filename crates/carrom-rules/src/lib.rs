#![no_std]

use carrom_core::{
    BoardState, CoinState, MatchStatus, PieceKind, PieceStatus, PlayerSide, QueenState,
    ShotInput, BLACK_RANGE, COIN_RADIUS, NUM_COINS, QUEEN_INDEX, WHITE_RANGE,
};
use carrom_physics::{simulate_shot, ShotSimOutput, ShotValidationError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnOutcome {
    pub next_state: BoardState,
    pub own_pocketed: u8,
    pub opp_pocketed: u8,
    pub queen_pocketed: bool,
    pub foul: bool,
    pub turn_retained: bool,
}

/// Applies a validated `ShotInput` to `BoardState` by running deterministic physics and rules.
pub fn execute_shot(
    state: &BoardState,
    input: &ShotInput,
) -> Result<TurnOutcome, ShotValidationError> {
    let sim = simulate_shot(state, input)?;
    Ok(apply_shot_outcome(state, &sim))
}

/// Applies a `ShotSimOutput` to `BoardState` using CarromX ICF-aligned rules.
pub fn apply_shot_outcome(state: &BoardState, sim: &ShotSimOutput) -> TurnOutcome {
    let mut next = state.clone();
    let active = state.current_turn;
    let own_kind = match active {
        PlayerSide::PlayerA => PieceKind::White,
        PlayerSide::PlayerB => PieceKind::Black,
    };

    let mut own_pocketed = 0u8;
    let mut opp_pocketed = 0u8;
    let mut queen_pocketed = false;
    let mut last_own_pocketed_idx: Option<usize> = None;

    for i in 0..NUM_COINS {
        if next.coins[i].status == PieceStatus::OnBoard {
            next.coins[i].x = sim.final_positions[i].x as i32;
            next.coins[i].y = sim.final_positions[i].y as i32;

            if sim.pocketed_coins[i] {
                next.coins[i].status = PieceStatus::Pocketed;
                let kind = CoinState::kind_for_index(i);
                if kind == own_kind {
                    own_pocketed += 1;
                    last_own_pocketed_idx = Some(i);
                } else if kind == PieceKind::Queen {
                    queen_pocketed = true;
                } else {
                    opp_pocketed += 1;
                }
            }
        }
    }

    let foul = sim.striker_pocketed;
    let mut turn_retained = false;

    if foul {
        // Return Queen if pocketed on foul or pending cover
        if queen_pocketed || next.queen_state == QueenState::PendingCover(active) {
            return_coin_to_center(&mut next.coins, QUEEN_INDEX);
            next.queen_state = QueenState::OnBoard;
        }
        // Return 1 already-pocketed own coin as penalty (if any)
        if let Some(idx) = find_first_pocketed_own_coin(&next.coins, active) {
            return_coin_to_center(&mut next.coins, idx);
        }
        next.current_turn = active.opponent();
    } else {
        // Non-foul shot: evaluate Queen state
        let mut queen_pending_this_turn = false;
        if queen_pocketed {
            if own_pocketed > 0 {
                next.queen_state = QueenState::Covered(active);
            } else {
                next.queen_state = QueenState::PendingCover(active);
                queen_pending_this_turn = true;
            }
        } else if next.queen_state == QueenState::PendingCover(active) {
            if own_pocketed > 0 {
                next.queen_state = QueenState::Covered(active);
            } else {
                // Failed to cover Queen -> return Queen to center
                return_coin_to_center(&mut next.coins, QUEEN_INDEX);
                next.queen_state = QueenState::OnBoard;
            }
        }

        // Edge case: sank final own coin while Queen is still OnBoard -> return that coin & end turn
        if next.count_on_board(own_kind) == 0 && next.queen_state == QueenState::OnBoard {
            if let Some(idx) = last_own_pocketed_idx {
                return_coin_to_center(&mut next.coins, idx);
            }
            next.current_turn = active.opponent();
        } else if own_pocketed > 0 || queen_pending_this_turn {
            turn_retained = true;
        } else {
            next.current_turn = active.opponent();
        }
    }

    // Check board completion (all 9 of either color pocketed & Queen covered)
    let white_left = next.count_on_board(PieceKind::White);
    let black_left = next.count_on_board(PieceKind::Black);

    if matches!(next.queen_state, QueenState::Covered(_)) {
        if white_left == 0 {
            let queen_bonus = if next.queen_state == QueenState::Covered(PlayerSide::PlayerA) {
                3
            } else {
                0
            };
            next.score_a = black_left + queen_bonus;
            next.status = MatchStatus::Completed;
            next.winner = Some(PlayerSide::PlayerA);
            turn_retained = false;
        } else if black_left == 0 {
            let queen_bonus = if next.queen_state == QueenState::Covered(PlayerSide::PlayerB) {
                3
            } else {
                0
            };
            next.score_b = white_left + queen_bonus;
            next.status = MatchStatus::Completed;
            next.winner = Some(PlayerSide::PlayerB);
            turn_retained = false;
        }
    }

    next.action_seq = next.action_seq.saturating_add(1);

    TurnOutcome {
        next_state: next,
        own_pocketed,
        opp_pocketed,
        queen_pocketed,
        foul,
        turn_retained,
    }
}

fn find_first_pocketed_own_coin(coins: &[CoinState; NUM_COINS], side: PlayerSide) -> Option<usize> {
    let range = match side {
        PlayerSide::PlayerA => WHITE_RANGE,
        PlayerSide::PlayerB => BLACK_RANGE,
    };
    range.into_iter().find(|&i| coins[i].status == PieceStatus::Pocketed)
}

/// Deterministically places a returned coin at `(0, 0)` or the nearest non-overlapping spot.
fn return_coin_to_center(coins: &mut [CoinState; NUM_COINS], idx: usize) {
    let min_dist = (COIN_RADIUS * 2 + 500) as i128;
    let min_dist_sq = min_dist * min_dist;

    // Try (0, 0) first, then concentric rings at 8 directions
    let dirs: [(i64, i64); 8] = [
        (1, 0), (0, 1), (-1, 0), (0, -1),
        (707, 707), (-707, 707), (-707, -707), (707, -707),
    ];

    let mut chosen = (0i32, 0i32);
    'search: for step in 0..20i64 {
        if step == 0 {
            if !overlaps_any(coins, idx, 0, 0, min_dist_sq) {
                chosen = (0, 0);
                break 'search;
            }
            continue;
        }
        let r = step * (COIN_RADIUS + 2_000);
        for &(dx, dy) in &dirs {
            let (cx, cy) = if dx.abs() <= 1 && dy.abs() <= 1 {
                (dx * r, dy * r)
            } else {
                ((dx * r) / 1_000, (dy * r) / 1_000)
            };
            if !overlaps_any(coins, idx, cx, cy, min_dist_sq) {
                chosen = (cx as i32, cy as i32);
                break 'search;
            }
        }
    }

    coins[idx].x = chosen.0;
    coins[idx].y = chosen.1;
    coins[idx].status = PieceStatus::OnBoard;
}

fn overlaps_any(
    coins: &[CoinState; NUM_COINS],
    skip_idx: usize,
    cx: i64,
    cy: i64,
    min_dist_sq: i128,
) -> bool {
    for (i, c) in coins.iter().enumerate() {
        if i == skip_idx || c.status != PieceStatus::OnBoard {
            continue;
        }
        let dx = (cx - c.x as i64) as i128;
        let dy = (cy - c.y as i64) as i128;
        if dx * dx + dy * dy < min_dist_sq {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use carrom_core::FixedVec2;

    fn empty_board_with_positions() -> BoardState {
        let mut b = BoardState::initial();
        for c in &mut b.coins {
            c.status = PieceStatus::Pocketed;
        }
        b
    }

    #[test]
    fn test_queen_cover_same_shot_and_win() {
        let mut b = empty_board_with_positions();
        b.coins[0] = CoinState { x: 100_000, y: 0, status: PieceStatus::OnBoard };
        b.coins[9] = CoinState { x: -100_000, y: 0, status: PieceStatus::OnBoard };
        b.coins[QUEEN_INDEX] = CoinState { x: 0, y: 0, status: PieceStatus::OnBoard };

        let mut pocketed = [false; NUM_COINS];
        pocketed[0] = true;
        pocketed[QUEEN_INDEX] = true;

        let sim = ShotSimOutput {
            final_positions: [FixedVec2::ZERO; NUM_COINS],
            pocketed_coins: pocketed,
            striker_pocketed: false,
            ticks_taken: 100,
        };

        let out = apply_shot_outcome(&b, &sim);
        assert_eq!(out.next_state.queen_state, QueenState::Covered(PlayerSide::PlayerA));
        assert_eq!(out.next_state.status, MatchStatus::Completed);
        assert_eq!(out.next_state.winner, Some(PlayerSide::PlayerA));
        assert_eq!(out.next_state.score_a, 4); // 1 black left + 3 queen bonus
    }

    #[test]
    fn test_queen_failed_cover_returns_queen() {
        let mut b = empty_board_with_positions();
        b.coins[0] = CoinState { x: 100_000, y: 0, status: PieceStatus::OnBoard };
        b.coins[9] = CoinState { x: -100_000, y: 0, status: PieceStatus::OnBoard };
        b.coins[QUEEN_INDEX] = CoinState { x: 0, y: 0, status: PieceStatus::OnBoard };

        // Shot 1: pocket Queen alone -> PendingCover, retain turn
        let mut p1 = [false; NUM_COINS];
        p1[QUEEN_INDEX] = true;
        let out1 = apply_shot_outcome(
            &b,
            &ShotSimOutput {
                final_positions: [FixedVec2::ZERO; NUM_COINS],
                pocketed_coins: p1,
                striker_pocketed: false,
                ticks_taken: 50,
            },
        );
        assert_eq!(out1.next_state.queen_state, QueenState::PendingCover(PlayerSide::PlayerA));
        assert_eq!(out1.next_state.current_turn, PlayerSide::PlayerA);

        // Shot 2: miss own coin -> Queen returns to board, turn switches to PlayerB
        let out2 = apply_shot_outcome(
            &out1.next_state,
            &ShotSimOutput {
                final_positions: [FixedVec2::new(100_000, 0); NUM_COINS],
                pocketed_coins: [false; NUM_COINS],
                striker_pocketed: false,
                ticks_taken: 50,
            },
        );
        assert_eq!(out2.next_state.queen_state, QueenState::OnBoard);
        assert_eq!(out2.next_state.coins[QUEEN_INDEX].status, PieceStatus::OnBoard);
        assert_eq!(out2.next_state.current_turn, PlayerSide::PlayerB);
    }

    #[test]
    fn test_striker_foul_returns_penalty_coin() {
        let mut b = empty_board_with_positions();
        b.coins[0] = CoinState { x: 100_000, y: 0, status: PieceStatus::OnBoard };
        b.coins[1] = CoinState { x: 0, y: 0, status: PieceStatus::Pocketed }; // already pocketed
        b.coins[9] = CoinState { x: -100_000, y: 0, status: PieceStatus::OnBoard };

        let out = apply_shot_outcome(
            &b,
            &ShotSimOutput {
                final_positions: [FixedVec2::new(100_000, 0); NUM_COINS],
                pocketed_coins: [false; NUM_COINS],
                striker_pocketed: true,
                ticks_taken: 40,
            },
        );
        assert!(out.foul);
        assert_eq!(out.next_state.coins[1].status, PieceStatus::OnBoard);
        assert_eq!(out.next_state.current_turn, PlayerSide::PlayerB);
    }
}
