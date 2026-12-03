#![no_std]

use carrom_core::{
    isqrt_u128, BoardState, FixedVec2, PieceStatus, ShotInput, BASELINE_HALF_LEN, COIN_MASS,
    COIN_RADIUS, HALF_BOARD, MAX_TICKS_PER_SHOT, NUM_COINS, POCKET_CENTERS, POCKET_RADIUS,
    SIM_HZ, STRIKER_INDEX, STRIKER_MASS, STRIKER_RADIUS, V_MAX, V_MIN, V_STOP,
};

const TOTAL_BODIES: usize = NUM_COINS + 1; // 19 coins + 1 striker
const SUBSTEPS: i64 = 2;
const SUBSTEP_DIV: i64 = (SIM_HZ as i64) * SUBSTEPS; // 240

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotValidationError {
    SequenceMismatch,
    MatchAlreadyCompleted,
    StrikerOutOfBounds,
    StrikerOverlapsCoin,
    PowerTooLow,
    PowerTooHigh,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhysicsBody {
    pub pos: FixedVec2,
    pub vel: FixedVec2,
    pub radius: i64,
    pub mass: i64,
    pub active: bool,
}

#[derive(Clone, Debug)]
pub struct SimulationWorld {
    pub bodies: [PhysicsBody; TOTAL_BODIES],
    pub pocketed_coins: [bool; NUM_COINS],
    pub striker_pocketed: bool,
    pub tick_count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShotSimOutput {
    pub final_positions: [FixedVec2; NUM_COINS],
    pub pocketed_coins: [bool; NUM_COINS],
    pub striker_pocketed: bool,
    pub ticks_taken: u32,
}

/// Validates that a `ShotInput` is legal for the given `BoardState`.
pub fn validate_shot_input(state: &BoardState, input: &ShotInput) -> Result<(), ShotValidationError> {
    if state.status != carrom_core::MatchStatus::Active {
        return Err(ShotValidationError::MatchAlreadyCompleted);
    }
    if input.expected_seq != state.action_seq {
        return Err(ShotValidationError::SequenceMismatch);
    }
    let sx = input.striker_x as i64;
    if sx < -BASELINE_HALF_LEN || sx > BASELINE_HALF_LEN {
        return Err(ShotValidationError::StrikerOutOfBounds);
    }

    let sy = state.current_turn.baseline_y();
    let min_dist = STRIKER_RADIUS + COIN_RADIUS;
    let min_dist_sq = (min_dist as i128) * (min_dist as i128);

    for coin in &state.coins {
        if coin.status == PieceStatus::OnBoard {
            let dx = (sx - coin.x as i64) as i128;
            let dy = (sy - coin.y as i64) as i128;
            if dx * dx + dy * dy < min_dist_sq {
                return Err(ShotValidationError::StrikerOverlapsCoin);
            }
        }
    }

    let vx = input.vx as i128;
    let vy = input.vy as i128;
    let speed_sq = vx * vx + vy * vy;
    let min_sq = (V_MIN as i128) * (V_MIN as i128);
    let max_sq = (V_MAX as i128) * (V_MAX as i128);

    if speed_sq < min_sq {
        return Err(ShotValidationError::PowerTooLow);
    }
    if speed_sq > max_sq {
        return Err(ShotValidationError::PowerTooHigh);
    }

    Ok(())
}

impl SimulationWorld {
    /// Initializes a deterministic simulation world from `BoardState` and `ShotInput`.
    pub fn from_board_and_shot(state: &BoardState, input: &ShotInput) -> Self {
        let mut bodies = [PhysicsBody {
            pos: FixedVec2::ZERO,
            vel: FixedVec2::ZERO,
            radius: COIN_RADIUS,
            mass: COIN_MASS,
            active: false,
        }; TOTAL_BODIES];

        for (i, coin) in state.coins.iter().enumerate() {
            bodies[i] = PhysicsBody {
                pos: coin.pos(),
                vel: FixedVec2::ZERO,
                radius: COIN_RADIUS,
                mass: COIN_MASS,
                active: coin.status == PieceStatus::OnBoard,
            };
        }

        bodies[STRIKER_INDEX] = PhysicsBody {
            pos: FixedVec2::new(input.striker_x as i64, state.current_turn.baseline_y()),
            vel: FixedVec2::new(input.vx as i64, input.vy as i64),
            radius: STRIKER_RADIUS,
            mass: STRIKER_MASS,
            active: true,
        };

        Self {
            bodies,
            pocketed_coins: [false; NUM_COINS],
            striker_pocketed: false,
            tick_count: 0,
        }
    }

    /// Returns `true` if all active bodies have come to rest.
    pub fn is_at_rest(&self) -> bool {
        self.bodies
            .iter()
            .filter(|b| b.active)
            .all(|b| b.vel.x == 0 && b.vel.y == 0)
    }

    /// Advances the simulation by one 120 Hz tick (2 substeps).
    pub fn step_tick(&mut self) {
        self.tick_count = self.tick_count.saturating_add(1);

        for _ in 0..SUBSTEPS {
            // 1. Integrate positions
            for body in &mut self.bodies {
                if !body.active {
                    continue;
                }
                body.pos.x += body.vel.x / SUBSTEP_DIV;
                body.pos.y += body.vel.y / SUBSTEP_DIV;
            }

            // 2. Pocket detection
            for i in 0..TOTAL_BODIES {
                if !self.bodies[i].active {
                    continue;
                }
                let r = self.bodies[i].radius;
                let capture_r = POCKET_RADIUS - (r * 150 / 1_000);
                let capture_r_sq = (capture_r as i128) * (capture_r as i128);
                let px_body = self.bodies[i].pos.x;
                let py_body = self.bodies[i].pos.y;

                for &(px, py) in &POCKET_CENTERS {
                    let dx = (px_body - px) as i128;
                    let dy = (py_body - py) as i128;
                    if dx * dx + dy * dy <= capture_r_sq {
                        self.bodies[i].active = false;
                        self.bodies[i].vel = FixedVec2::ZERO;
                        if i == STRIKER_INDEX {
                            self.striker_pocketed = true;
                        } else {
                            self.pocketed_coins[i] = true;
                        }
                        break;
                    }
                }
            }

            // 3. Wall collisions
            for body in &mut self.bodies {
                if !body.active {
                    continue;
                }
                let limit = HALF_BOARD - body.radius;
                if body.pos.x < -limit {
                    body.pos.x = -limit;
                    if body.vel.x < 0 {
                        body.vel.x = -(body.vel.x * 800) / 1_000;
                    }
                } else if body.pos.x > limit {
                    body.pos.x = limit;
                    if body.vel.x > 0 {
                        body.vel.x = -(body.vel.x * 800) / 1_000;
                    }
                }
                if body.pos.y < -limit {
                    body.pos.y = -limit;
                    if body.vel.y < 0 {
                        body.vel.y = -(body.vel.y * 800) / 1_000;
                    }
                } else if body.pos.y > limit {
                    body.pos.y = limit;
                    if body.vel.y > 0 {
                        body.vel.y = -(body.vel.y * 800) / 1_000;
                    }
                }
            }

            // 4. Deterministic pairwise circle-circle collisions (ascending i < j)
            for i in 0..TOTAL_BODIES {
                if !self.bodies[i].active {
                    continue;
                }
                for j in (i + 1)..TOTAL_BODIES {
                    if !self.bodies[j].active {
                        continue;
                    }
                    self.resolve_pair(i, j);
                }
            }
        }

        // 5. Apply surface friction once per 120 Hz tick
        for body in &mut self.bodies {
            if !body.active || (body.vel.x == 0 && body.vel.y == 0) {
                continue;
            }
            // Exponential damping (0.992x) for smooth powdered-wood glide
            let vx = (body.vel.x * 992) / 1_000;
            let vy = (body.vel.y * 992) / 1_000;
            let v = FixedVec2::new(vx, vy);
            let speed = v.norm();
            if speed <= V_STOP {
                body.vel = FixedVec2::ZERO;
            } else {
                // Constant Coulomb rolling drag (~1.1 units/sec per tick)
                const DRAG: i64 = 1_100;
                if speed <= DRAG + V_STOP {
                    body.vel = FixedVec2::ZERO;
                } else {
                    let new_speed = speed - DRAG;
                    body.vel.x = ((vx as i128 * new_speed as i128) / speed as i128) as i64;
                    body.vel.y = ((vy as i128 * new_speed as i128) / speed as i128) as i64;
                }
            }
        }
    }

    fn resolve_pair(&mut self, i: usize, j: usize) {
        let bi = self.bodies[i];
        let bj = self.bodies[j];
        let dx = (bj.pos.x - bi.pos.x) as i128;
        let dy = (bj.pos.y - bi.pos.y) as i128;
        let min_dist = (bi.radius + bj.radius) as i128;
        let dist_sq = dx * dx + dy * dy;

        if dist_sq >= min_dist * min_dist {
            return;
        }

        let (nx, ny, dist) = if dist_sq == 0 {
            (1_000i128, 0i128, 1i128)
        } else {
            let d = isqrt_u128(dist_sq as u128) as i128;
            let d_safe = if d == 0 { 1 } else { d };
            (dx, dy, d_safe)
        };

        // Positional correction (prevent overlap/sinking)
        let overlap = min_dist - dist;
        if overlap > 0 {
            let total_mass = (bi.mass + bj.mass) as i128;
            let corr_i = (overlap * bj.mass as i128) / total_mass;
            let corr_j = overlap - corr_i;
            self.bodies[i].pos.x -= ((corr_i * nx) / dist) as i64;
            self.bodies[i].pos.y -= ((corr_i * ny) / dist) as i64;
            self.bodies[j].pos.x += ((corr_j * nx) / dist) as i64;
            self.bodies[j].pos.y += ((corr_j * ny) / dist) as i64;
        }

        // Relative velocity along normal
        let rvx = (bj.vel.x - bi.vel.x) as i128;
        let rvy = (bj.vel.y - bi.vel.y) as i128;
        let vn_num = rvx * nx + rvy * ny; // scaled by `dist`

        if vn_num >= 0 {
            return; // Separating
        }

        let e_num: i128 = if i == STRIKER_INDEX || j == STRIKER_INDEX {
            880
        } else {
            850
        };
        let total_mass = (bi.mass + bj.mass) as i128;
        // Positive impulse magnitude along n (from i -> j):
        // j_imp = -(1 + e) * vn
        // dv_i = -(j_imp / m_i) * n, dv_j = +(j_imp / m_j) * n
        let factor = -(1_000 + e_num) * vn_num; // positive when approaching (vn_num < 0)
        let denom = 1_000 * total_mass * dist * dist;

        let dvx_i = (factor * (bj.mass as i128) * nx) / denom;
        let dvy_i = (factor * (bj.mass as i128) * ny) / denom;
        let dvx_j = (factor * (bi.mass as i128) * nx) / denom;
        let dvy_j = (factor * (bi.mass as i128) * ny) / denom;

        self.bodies[i].vel.x -= dvx_i as i64;
        self.bodies[i].vel.y -= dvy_i as i64;
        self.bodies[j].vel.x += dvx_j as i64;
        self.bodies[j].vel.y += dvy_j as i64;
    }
}

/// Runs a full deterministic shot simulation until all pieces rest or `MAX_TICKS_PER_SHOT`.
pub fn simulate_shot(
    state: &BoardState,
    input: &ShotInput,
) -> Result<ShotSimOutput, ShotValidationError> {
    validate_shot_input(state, input)?;
    let mut world = SimulationWorld::from_board_and_shot(state, input);

    while world.tick_count < MAX_TICKS_PER_SHOT && !world.is_at_rest() {
        world.step_tick();
    }

    let mut final_positions = [FixedVec2::ZERO; NUM_COINS];
    for (i, pos) in final_positions.iter_mut().enumerate() {
        *pos = world.bodies[i].pos;
    }

    Ok(ShotSimOutput {
        final_positions,
        pocketed_coins: world.pocketed_coins,
        striker_pocketed: world.striker_pocketed,
        ticks_taken: world.tick_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_break_shot_is_deterministic_and_terminates() {
        let board = BoardState::initial();
        let shot = ShotInput {
            expected_seq: 0,
            striker_x: 0,
            vx: 0,
            vy: 1_250_000,
        };
        let out1 = simulate_shot(&board, &shot).expect("valid break shot");
        let out2 = simulate_shot(&board, &shot).expect("valid break shot");
        assert_eq!(out1, out2);
        assert!(out1.ticks_taken > 10);
        assert!(out1.ticks_taken < MAX_TICKS_PER_SHOT);
    }

    #[test]
    fn test_invalid_shot_bounds_rejected() {
        let board = BoardState::initial();
        let bad_x = ShotInput {
            expected_seq: 0,
            striker_x: 300_000,
            vx: 0,
            vy: 500_000,
        };
        assert_eq!(
            validate_shot_input(&board, &bad_x),
            Err(ShotValidationError::StrikerOutOfBounds)
        );

        let low_p = ShotInput {
            expected_seq: 0,
            striker_x: 0,
            vx: 10_000,
            vy: 10_000,
        };
        assert_eq!(
            validate_shot_input(&board, &low_p),
            Err(ShotValidationError::PowerTooLow)
        );
    }

    #[test]
    fn test_head_on_collision_transfers_forward_momentum() {
        let mut board = BoardState::initial();
        for c in &mut board.coins {
            c.status = PieceStatus::Pocketed;
        }
        // Single coin at (0, 0)
        board.coins[0].x = 0;
        board.coins[0].y = 0;
        board.coins[0].status = PieceStatus::OnBoard;

        let shot = ShotInput {
            expected_seq: 0,
            striker_x: 0,
            vx: 0,
            vy: 600_000,
        };
        let out = simulate_shot(&board, &shot).expect("valid shot");
        // Coin 0 must be knocked forward (+y), never backward (-y)!
        assert!(out.final_positions[0].y > 50_000, "coin y={}", out.final_positions[0].y);
    }
}
