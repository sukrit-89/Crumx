//! Multiplayer synchronization, turn timer, and deterministic opponent verification.

use carrom_core::{compute_state_hash, BoardState, PlayerSide, ShotInput};
use carrom_rules::execute_shot;
use carrom_shared::DelegationInfo;

pub const CLIENT_TURN_TIMEOUT_SECS: i64 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionStatus {
    Offline,
    ConnectingL1,
    DiscoveringEr,
    ConnectedEr,
    Reconnecting,
    SettledL1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SyncResult {
    IgnoredStale,
    VerifiedAndApplied(BoardState),
    DisputeDetected { seq: u32, local_hash: [u8; 32], remote_hash: [u8; 32] },
    InvalidRemoteShot,
}

#[derive(Clone, Debug)]
pub struct MultiplayerSession {
    pub match_id: u64,
    pub local_side: Option<PlayerSide>,
    pub status: ConnectionStatus,
    pub er_fqdn: Option<String>,
    pub last_action_ts: i64,
    pub last_verified_seq: u32,
}

impl Default for MultiplayerSession {
    fn default() -> Self {
        Self::offline()
    }
}

impl MultiplayerSession {
    pub fn offline() -> Self {
        Self {
            match_id: 0,
            local_side: None,
            status: ConnectionStatus::Offline,
            er_fqdn: None,
            last_action_ts: 0,
            last_verified_seq: 0,
        }
    }

    pub fn new_online(match_id: u64, local_side: PlayerSide, now_ts: i64) -> Self {
        Self {
            match_id,
            local_side: Some(local_side),
            status: ConnectionStatus::ConnectingL1,
            er_fqdn: None,
            last_action_ts: now_ts,
            last_verified_seq: 0,
        }
    }

    pub fn on_delegation_resolved(&mut self, info: DelegationInfo) {
        if info.is_delegated {
            self.er_fqdn = info.er_fqdn;
            self.status = ConnectionStatus::ConnectedEr;
        } else {
            self.er_fqdn = None;
            self.status = ConnectionStatus::DiscoveringEr;
        }
    }

    pub fn is_local_turn(&self, board: &BoardState) -> bool {
        match self.local_side {
            None => true, // Offline pass-and-play allows both sides
            Some(side) => board.current_turn == side,
        }
    }

    pub fn remaining_turn_secs(&self, now_ts: i64) -> i64 {
        let elapsed = (now_ts - self.last_action_ts).max(0);
        (CLIENT_TURN_TIMEOUT_SECS - elapsed).max(0)
    }

    pub fn can_claim_timeout(&self, board: &BoardState, now_ts: i64) -> bool {
        !self.is_local_turn(board) && self.remaining_turn_secs(now_ts) == 0
    }

    /// Verifies an incoming opponent shot from the MagicBlock ER by re-running
    /// `carrom_rules::execute_shot` locally and comparing `compute_state_hash`.
    pub fn verify_remote_shot(
        &mut self,
        current_board: &BoardState,
        remote_shot: &ShotInput,
        remote_hash: [u8; 32],
        now_ts: i64,
    ) -> SyncResult {
        if remote_shot.expected_seq < current_board.action_seq {
            return SyncResult::IgnoredStale;
        }
        if remote_shot.expected_seq > current_board.action_seq {
            return SyncResult::IgnoredStale;
        }

        let Ok(outcome) = execute_shot(current_board, remote_shot) else {
            return SyncResult::InvalidRemoteShot;
        };

        let local_hash = compute_state_hash(&outcome.next_state);
        if local_hash != remote_hash {
            return SyncResult::DisputeDetected {
                seq: remote_shot.expected_seq,
                local_hash,
                remote_hash,
            };
        }

        self.last_verified_seq = outcome.next_state.action_seq;
        self.last_action_ts = now_ts;
        SyncResult::VerifiedAndApplied(outcome.next_state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stale_shot_ignored_and_valid_shot_verified() {
        let board = BoardState::initial();
        let mut net = MultiplayerSession::new_online(42, PlayerSide::PlayerB, 1_000);
        net.on_delegation_resolved(DelegationInfo {
            is_delegated: true,
            er_fqdn: Some("devnet-us.magicblock.app".to_string()),
        });

        let shot = ShotInput {
            expected_seq: 0,
            striker_x: 0,
            vx: 0,
            vy: 1_200_000,
        };
        let expected_outcome = execute_shot(&board, &shot).unwrap();
        let valid_hash = compute_state_hash(&expected_outcome.next_state);

        // Valid remote shot
        let res = net.verify_remote_shot(&board, &shot, valid_hash, 1_005);
        assert!(matches!(res, SyncResult::VerifiedAndApplied(_)));

        // Replaying same seq=0 against updated board (seq=1) is ignored as stale
        let replay = net.verify_remote_shot(&expected_outcome.next_state, &shot, valid_hash, 1_006);
        assert_eq!(replay, SyncResult::IgnoredStale);
    }

    #[test]
    fn test_tampered_remote_hash_triggers_dispute() {
        let board = BoardState::initial();
        let mut net = MultiplayerSession::new_online(42, PlayerSide::PlayerB, 1_000);
        let shot = ShotInput {
            expected_seq: 0,
            striker_x: 0,
            vx: 0,
            vy: 1_100_000,
        };
        let forged_hash = [0xAA; 32];

        let res = net.verify_remote_shot(&board, &shot, forged_hash, 1_005);
        assert!(matches!(res, SyncResult::DisputeDetected { seq: 0, .. }));
    }

    #[test]
    fn test_timeout_claim_eligibility() {
        let board = BoardState::initial(); // PlayerA turn
        let net = MultiplayerSession::new_online(42, PlayerSide::PlayerB, 1_000);
        assert!(!net.can_claim_timeout(&board, 1_030));
        assert!(net.can_claim_timeout(&board, 1_061));
    }
}
