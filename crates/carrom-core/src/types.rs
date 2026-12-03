use sha2::{Digest, Sha256};

use crate::constants::*;
use crate::math::FixedVec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PlayerSide {
    PlayerA = 0, // White coins, bottom baseline (-BASELINE_Y)
    PlayerB = 1, // Black coins, top baseline (+BASELINE_Y)
}

impl PlayerSide {
    #[inline]
    pub const fn opponent(self) -> Self {
        match self {
            PlayerSide::PlayerA => PlayerSide::PlayerB,
            PlayerSide::PlayerB => PlayerSide::PlayerA,
        }
    }

    #[inline]
    pub const fn baseline_y(self) -> i64 {
        match self {
            PlayerSide::PlayerA => -BASELINE_Y,
            PlayerSide::PlayerB => BASELINE_Y,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PieceKind {
    White,
    Black,
    Queen,
    Striker,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PieceStatus {
    OnBoard,
    Pocketed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum QueenState {
    OnBoard,
    PendingCover(PlayerSide),
    Covered(PlayerSide),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CoinState {
    pub x: i32,
    pub y: i32,
    pub status: PieceStatus,
}

impl CoinState {
    #[inline]
    pub const fn pos(&self) -> FixedVec2 {
        FixedVec2::new(self.x as i64, self.y as i64)
    }

    #[inline]
    pub const fn kind_for_index(idx: usize) -> PieceKind {
        if idx < 9 {
            PieceKind::White
        } else if idx < 18 {
            PieceKind::Black
        } else {
            PieceKind::Queen
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MatchStatus {
    Active,
    Completed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ShotInput {
    pub expected_seq: u32,
    pub striker_x: i32,
    pub vx: i32,
    pub vy: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BoardState {
    pub coins: [CoinState; NUM_COINS],
    pub queen_state: QueenState,
    pub current_turn: PlayerSide,
    pub action_seq: u32,
    pub score_a: u8,
    pub score_b: u8,
    pub status: MatchStatus,
    pub winner: Option<PlayerSide>,
}

impl BoardState {
    /// Creates the standard hexagonal 19-coin carrom rack centered at `(0, 0)`.
    ///
    /// Coin layout:
    /// - `18` = Queen at `(0, 0)`
    /// - Inner ring (6 coins at distance `31.6` units, `60°` apart): alternating White/Black
    /// - Outer ring (12 coins at `30°` / `60°` hexagonal packing): remaining 6 White + 6 Black
    pub fn initial() -> Self {
        // Exact precomputed integer coordinates (in sub-units, SCALE = 1_000)
        // Guarantees zero initial overlap (min center-to-center >= 31.6 units > 2 * 15.5 = 31.0).
        const INNER_R: i32 = 31_600;
        const COS60_INNER: i32 = 15_800; // 31_600 * 0.5
        const SIN60_INNER: i32 = 27_366; // 31_600 * sqrt(3)/2

        const OUTER_R: i32 = 63_200;
        const COS60_OUTER: i32 = 31_600;
        const SIN60_OUTER: i32 = 54_733;
        const DIAG_X: i32 = 47_400; // 31_600 * 1.5
        const DIAG_Y: i32 = 27_366; // 31_600 * sqrt(3)/2

        // Inner ring: 3 White (0, 1, 2), 3 Black (9, 10, 11)
        // Outer ring: 6 White (3..9), 6 Black (12..18)
        let mut coins = [CoinState {
            x: 0,
            y: 0,
            status: PieceStatus::OnBoard,
        }; NUM_COINS];

        // White inner (0°, 120°, 240° -> rotated 90° so Y-axis symmetry: 90°, 210°, 330°)
        coins[0] = CoinState { x: 0, y: INNER_R, status: PieceStatus::OnBoard };
        coins[1] = CoinState { x: -SIN60_INNER, y: -COS60_INNER, status: PieceStatus::OnBoard };
        coins[2] = CoinState { x: SIN60_INNER, y: -COS60_INNER, status: PieceStatus::OnBoard };

        // Black inner (30°, 150°, 270°)
        coins[9] = CoinState { x: SIN60_INNER, y: COS60_INNER, status: PieceStatus::OnBoard };
        coins[10] = CoinState { x: -SIN60_INNER, y: COS60_INNER, status: PieceStatus::OnBoard };
        coins[11] = CoinState { x: 0, y: -INNER_R, status: PieceStatus::OnBoard };

        // Outer ring: 6 corners at 30°, 90°, 150°, 210°, 270°, 330° (White)
        coins[3] = CoinState { x: 0, y: OUTER_R, status: PieceStatus::OnBoard };
        coins[4] = CoinState { x: SIN60_OUTER, y: COS60_OUTER, status: PieceStatus::OnBoard };
        coins[5] = CoinState { x: SIN60_OUTER, y: -COS60_OUTER, status: PieceStatus::OnBoard };
        coins[6] = CoinState { x: 0, y: -OUTER_R, status: PieceStatus::OnBoard };
        coins[7] = CoinState { x: -SIN60_OUTER, y: -COS60_OUTER, status: PieceStatus::OnBoard };
        coins[8] = CoinState { x: -SIN60_OUTER, y: COS60_OUTER, status: PieceStatus::OnBoard };

        // Outer ring: 6 edge midpoints (Black)
        coins[12] = CoinState { x: DIAG_Y, y: DIAG_X, status: PieceStatus::OnBoard };
        coins[13] = CoinState { x: 2 * DIAG_Y, y: 0, status: PieceStatus::OnBoard };
        coins[14] = CoinState { x: DIAG_Y, y: -DIAG_X, status: PieceStatus::OnBoard };
        coins[15] = CoinState { x: -DIAG_Y, y: -DIAG_X, status: PieceStatus::OnBoard };
        coins[16] = CoinState { x: -2 * DIAG_Y, y: 0, status: PieceStatus::OnBoard };
        coins[17] = CoinState { x: -DIAG_Y, y: DIAG_X, status: PieceStatus::OnBoard };

        // Queen at exact center (0, 0)
        coins[QUEEN_INDEX] = CoinState { x: 0, y: 0, status: PieceStatus::OnBoard };

        Self {
            coins,
            queen_state: QueenState::OnBoard,
            current_turn: PlayerSide::PlayerA,
            action_seq: 0,
            score_a: 0,
            score_b: 0,
            status: MatchStatus::Active,
            winner: None,
        }
    }

    pub fn count_on_board(&self, kind: PieceKind) -> u8 {
        let range = match kind {
            PieceKind::White => WHITE_RANGE,
            PieceKind::Black => BLACK_RANGE,
            PieceKind::Queen => QUEEN_INDEX..(QUEEN_INDEX + 1),
            PieceKind::Striker => return 0,
        };
        range
            .filter(|&i| self.coins[i].status == PieceStatus::OnBoard)
            .count() as u8
    }

    pub fn count_pocketed(&self, kind: PieceKind) -> u8 {
        let total = match kind {
            PieceKind::White | PieceKind::Black => 9,
            PieceKind::Queen => 1,
            PieceKind::Striker => return 0,
        };
        total - self.count_on_board(kind)
    }
}

/// Deterministic SHA-256 state hash for cross-client & on-chain verification.
pub fn compute_state_hash(state: &BoardState) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(state.action_seq.to_le_bytes());
    hasher.update([state.current_turn as u8, state.score_a, state.score_b]);
    let queen_tag = match state.queen_state {
        QueenState::OnBoard => [0u8, 0u8],
        QueenState::PendingCover(p) => [1u8, p as u8],
        QueenState::Covered(p) => [2u8, p as u8],
    };
    hasher.update(queen_tag);
    for c in &state.coins {
        hasher.update(c.x.to_le_bytes());
        hasher.update(c.y.to_le_bytes());
        hasher.update([c.status as u8]);
    }
    let out = hasher.finalize();
    let mut hash = [0u8; 32];
    hash.copy_from_slice(&out);
    hash
}
