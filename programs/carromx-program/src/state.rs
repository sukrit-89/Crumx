use anchor_lang::prelude::*;
use carrom_core::{BoardState, NUM_COINS};

pub const TURN_TIMEOUT_SECS: i64 = 60;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace)]
pub enum OnChainMatchStatus {
    WaitingForOpponent,
    Ready,
    Active,
    Completed,
    Disputed,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace)]
pub enum OnChainQueenState {
    OnBoard,
    PendingCoverA,
    PendingCoverB,
    CoveredA,
    CoveredB,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace, Default)]
pub struct OnChainCoin {
    pub x: i32,
    pub y: i32,
    pub pocketed: bool,
}

#[account]
#[derive(InitSpace)]
pub struct MatchAccount {
    pub match_id: u64,
    pub player_a: Pubkey,
    pub player_b: Pubkey,
    pub session_a: Pubkey,
    pub session_a_exp: i64,
    pub session_b: Pubkey,
    pub session_b_exp: i64,
    pub status: OnChainMatchStatus,
    pub current_turn: u8, // 0 = Player A, 1 = Player B
    pub action_seq: u32,
    pub last_action_ts: i64,
    pub queen_state: OnChainQueenState,
    pub coins: [OnChainCoin; NUM_COINS],
    pub score_a: u8,
    pub score_b: u8,
    pub winner: Option<Pubkey>,
    pub state_hash: [u8; 32],
    pub profile_settled: bool,
    pub bump: u8,
}

impl MatchAccount {
    pub fn init_from_board(&mut self, board: &BoardState) {
        for (i, c) in board.coins.iter().enumerate() {
            self.coins[i] = OnChainCoin {
                x: c.x,
                y: c.y,
                pocketed: c.status != carrom_core::PieceStatus::OnBoard,
            };
        }
        self.queen_state = OnChainQueenState::OnBoard;
        self.current_turn = 0;
        self.action_seq = 0;
        self.score_a = 0;
        self.score_b = 0;
        self.state_hash = carrom_core::compute_state_hash(board);
    }
}

#[account]
#[derive(InitSpace)]
pub struct PlayerProfile {
    pub wallet: Pubkey,
    pub matches_played: u32,
    pub wins: u32,
    pub losses: u32,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy)]
pub struct ShotInputArg {
    pub expected_seq: u32,
    pub striker_x: i32,
    pub vx: i32,
    pub vy: i32,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct ShotOutcomeArg {
    pub next_coins: [OnChainCoin; NUM_COINS],
    pub next_queen_state: OnChainQueenState,
    pub next_turn: u8,
    pub score_a: u8,
    pub score_b: u8,
    pub completed: bool,
    pub winner_side: Option<u8>, // Some(0) = A, Some(1) = B
    pub next_state_hash: [u8; 32],
}
