use carrom_core::{
    BoardState, PieceKind, PieceStatus, PlayerSide, QueenState, ShotInput, BASELINE_HALF_LEN,
    COIN_RADIUS, NUM_COINS, POCKET_CENTERS, QUEEN_INDEX, SCALE, STRIKER_RADIUS, V_MAX, V_MIN,
};
use carrom_physics::validate_shot_input;

/// Chooses a tactical, legal `ShotInput` for the AI opponent (`PlayerB` / Black).
/// Uses ghost-ball geometry toward the 4 corner pockets, preferring:
/// 1. Covering a `PendingCover` Queen, or pocketing Queen if eligible
/// 2. Direct Black coin pocket shots with cleanest alignment
/// 3. Fallback center-cluster break/scatter shot
pub fn choose_ai_shot(board: &BoardState) -> ShotInput {
    let side = board.current_turn;
    let sy = side.baseline_y() as f32 / (SCALE as f32);

    let mut best_score = f32::NEG_INFINITY;
    let mut best_shot: Option<ShotInput> = None;

    // Candidate target indices: Black coins (or White if AI ever plays A) + Queen
    let mut targets: Vec<(usize, f32)> = Vec::new();
    for i in 0..NUM_COINS {
        if board.coins[i].status != PieceStatus::OnBoard {
            continue;
        }
        let kind = carrom_core::CoinState::kind_for_index(i);
        let is_own = (side == PlayerSide::PlayerB && kind == PieceKind::Black)
            || (side == PlayerSide::PlayerA && kind == PieceKind::White);

        if is_own {
            let weight = if matches!(board.queen_state, QueenState::PendingCover(s) if s == side) {
                120.0
            } else {
                80.0
            };
            targets.push((i, weight));
        } else if i == QUEEN_INDEX && board.queen_state == QueenState::OnBoard {
            targets.push((i, 95.0));
        }
    }

    let r_sum = (COIN_RADIUS + STRIKER_RADIUS) as f32 / (SCALE as f32);

    // Sample baseline X positions
    for step in -9..=9 {
        let sx_world = (step as f32) * 24.0;
        let sx_fixed = (sx_world * (SCALE as f32)) as i32;

        for &(idx, weight) in &targets {
            let cx = board.coins[idx].x as f32 / (SCALE as f32);
            let cy = board.coins[idx].y as f32 / (SCALE as f32);

            for &(px_i, py_i) in &POCKET_CENTERS {
                let px = px_i as f32 / (SCALE as f32);
                let py = py_i as f32 / (SCALE as f32);

                let to_pocket = bevy::math::Vec2::new(px - cx, py - cy);
                let dist_to_pocket = to_pocket.length();
                if dist_to_pocket < 1.0 {
                    continue;
                }
                let pocket_dir = to_pocket / dist_to_pocket;

                // Ghost ball position behind coin along pocket line
                let ghost = bevy::math::Vec2::new(cx, cy) - pocket_dir * r_sum;
                let striker_pos = bevy::math::Vec2::new(sx_world, sy);
                let to_ghost = ghost - striker_pos;
                let dist_to_ghost = to_ghost.length();
                if dist_to_ghost < 1.0 {
                    continue;
                }
                let shot_dir = to_ghost / dist_to_ghost;

                // Cut angle alignment: dot(shot_dir, pocket_dir) should be > 0.35 for a clean cut
                let alignment = shot_dir.dot(pocket_dir);
                if alignment < 0.35 {
                    continue;
                }

                let score = weight * alignment - dist_to_pocket * 0.08 - dist_to_ghost * 0.04;
                if score > best_score {
                    let speed = (460.0 + dist_to_pocket * 0.9 + dist_to_ghost * 0.6)
                        .clamp((V_MIN / SCALE) as f32 + 40.0, (V_MAX / SCALE) as f32 - 120.0);
                    let candidate = ShotInput {
                        expected_seq: board.action_seq,
                        striker_x: sx_fixed.clamp(-(BASELINE_HALF_LEN as i32), BASELINE_HALF_LEN as i32),
                        vx: (shot_dir.x * speed * (SCALE as f32)) as i32,
                        vy: (shot_dir.y * speed * (SCALE as f32)) as i32,
                    };
                    if validate_shot_input(board, &candidate).is_ok() {
                        best_score = score;
                        best_shot = Some(candidate);
                    }
                }
            }
        }
    }

    if let Some(shot) = best_shot {
        return shot;
    }

    // Fallback: valid shot toward center/first on-board coin
    let fallback_vy = if side == PlayerSide::PlayerB { -980_000 } else { 980_000 };
    for step in 0..=10 {
        for sign in [1, -1] {
            let sx = (step * sign * 20_000).clamp(-(BASELINE_HALF_LEN as i32), BASELINE_HALF_LEN as i32);
            let candidate = ShotInput {
                expected_seq: board.action_seq,
                striker_x: sx,
                vx: -sx * 2,
                vy: fallback_vy,
            };
            if validate_shot_input(board, &candidate).is_ok() {
                return candidate;
            }
        }
    }

    ShotInput {
        expected_seq: board.action_seq,
        striker_x: 0,
        vx: 0,
        vy: fallback_vy,
    }
}
