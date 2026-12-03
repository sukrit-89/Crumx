//! WASM-compatible bridge to the browser Wallet Standard & MagicBlock ER TypeScript layer.

use std::sync::{Arc, Mutex};

use carrom_core::{BoardState, PieceStatus, QueenState, ShotInput, NUM_COINS};
pub use carrom_shared::{DelegationInfo, WalletState};

#[cfg(target_arch = "wasm32")]
pub mod wasm_bridge {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "/../../web/src/magicblock_bridge.js")]
    extern "C" {
        #[wasm_bindgen(js_name = connectWallet, catch)]
        pub async fn js_connect_wallet() -> Result<JsValue, JsValue>;

        #[wasm_bindgen(js_name = createAndDelegateMatch, catch)]
        pub async fn js_create_and_delegate_match(match_id_str: &str) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(js_name = joinAndDelegateMatch, catch)]
        pub async fn js_join_and_delegate_match(match_id_str: &str) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(js_name = getDelegationStatus, catch)]
        pub async fn js_get_delegation_status(match_pda: &str) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(js_name = submitShotToEr, catch)]
        pub async fn js_submit_shot_to_er(
            er_fqdn: &str,
            match_pda: &str,
            expected_seq: u32,
            striker_x: i32,
            vx: i32,
            vy: i32,
            outcome_bytes: &[u8],
        ) -> Result<JsValue, JsValue>;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BridgeEvent {
    WalletConnected { pubkey: String },
    MatchCreated { match_pda: String, er_fqdn: Option<String> },
    ShotSubmitted { signature: String },
    Error(String),
}

/// High-level client adapter used by `carrom-client` across WASM and native targets.
pub struct SolanaBridgeClient {
    pub wallet: WalletState,
    pub active_match_pda: Option<String>,
    pub active_er_fqdn: Option<String>,
    events: Arc<Mutex<Vec<BridgeEvent>>>,
}

impl Default for SolanaBridgeClient {
    fn default() -> Self {
        Self::new()
    }
}

impl SolanaBridgeClient {
    pub fn new() -> Self {
        Self {
            wallet: WalletState::Disconnected,
            active_match_pda: None,
            active_er_fqdn: None,
            events: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn is_connected(&self) -> bool {
        matches!(self.wallet, WalletState::Connected { .. })
    }

    pub fn set_delegation(&mut self, info: DelegationInfo) {
        self.active_er_fqdn = if info.is_delegated { info.er_fqdn } else { None };
    }

    pub fn drain_events(&mut self) -> Vec<BridgeEvent> {
        let mut out = Vec::new();
        if let Ok(mut guard) = self.events.lock() {
            std::mem::swap(&mut out, &mut *guard);
        }
        for ev in &out {
            match ev {
                BridgeEvent::WalletConnected { pubkey } => {
                    self.wallet = WalletState::Connected { pubkey: pubkey.clone() };
                }
                BridgeEvent::MatchCreated { match_pda, er_fqdn } => {
                    self.active_match_pda = Some(match_pda.clone());
                    self.active_er_fqdn = er_fqdn.clone();
                }
                _ => {}
            }
        }
        out
    }

    /// Serializes `ShotOutcomeArg` in Borsh layout matching `carromx-program::state::ShotOutcomeArg`.
    pub fn encode_outcome_borsh(next_board: &BoardState) -> Vec<u8> {
        let mut buf = Vec::with_capacity(256);
        for i in 0..NUM_COINS {
            let c = next_board.coins[i];
            buf.extend_from_slice(&c.x.to_le_bytes());
            buf.extend_from_slice(&c.y.to_le_bytes());
            buf.push(u8::from(c.status != PieceStatus::OnBoard));
        }
        let q_tag = match next_board.queen_state {
            QueenState::OnBoard => 0u8,
            QueenState::PendingCover(carrom_core::PlayerSide::PlayerA) => 1u8,
            QueenState::PendingCover(carrom_core::PlayerSide::PlayerB) => 2u8,
            QueenState::Covered(carrom_core::PlayerSide::PlayerA) => 3u8,
            QueenState::Covered(carrom_core::PlayerSide::PlayerB) => 4u8,
        };
        buf.push(q_tag);
        buf.push(next_board.current_turn as u8);
        buf.push(next_board.score_a);
        buf.push(next_board.score_b);
        buf.push(u8::from(next_board.status == carrom_core::MatchStatus::Completed));
        match next_board.winner {
            None => buf.push(0),
            Some(side) => {
                buf.push(1);
                buf.push(side as u8);
            }
        }
        buf.extend_from_slice(&carrom_core::compute_state_hash(next_board));
        buf
    }

    pub fn trigger_connect_wallet(&mut self) {
        self.wallet = WalletState::Connecting;
        #[cfg(target_arch = "wasm32")]
        {
            let events = self.events.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let ev = match wasm_bridge::js_connect_wallet().await {
                    Ok(val) => {
                        #[derive(serde::Deserialize)]
                        struct Resp {
                            pubkey: String,
                        }
                        match serde_wasm_bindgen::from_value::<Resp>(val) {
                            Ok(r) => BridgeEvent::WalletConnected { pubkey: r.pubkey },
                            Err(e) => BridgeEvent::Error(format!("Parse error: {}", e)),
                        }
                    }
                    Err(e) => BridgeEvent::Error(format!("Wallet error: {:?}", e)),
                };
                if let Ok(mut guard) = events.lock() {
                    guard.push(ev);
                }
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Ok(mut guard) = self.events.lock() {
                guard.push(BridgeEvent::Error(
                    "Browser Wallet Standard requires wasm32 target (run via Trunk)".to_string(),
                ));
            }
            self.wallet = WalletState::Disconnected;
        }
    }

    pub fn trigger_submit_shot(&self, shot: ShotInput, next_board: &BoardState) {
        #[cfg(target_arch = "wasm32")]
        {
            let (Some(er_fqdn), Some(match_pda)) =
                (self.active_er_fqdn.clone(), self.active_match_pda.clone())
            else {
                if let Ok(mut guard) = self.events.lock() {
                    guard.push(BridgeEvent::Error("Match not delegated to ER".to_string()));
                }
                return;
            };
            let outcome_bytes = Self::encode_outcome_borsh(next_board);
            let events = self.events.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let ev = match wasm_bridge::js_submit_shot_to_er(
                    &er_fqdn,
                    &match_pda,
                    shot.expected_seq,
                    shot.striker_x,
                    shot.vx,
                    shot.vy,
                    &outcome_bytes,
                )
                .await
                {
                    Ok(val) => {
                        #[derive(serde::Deserialize)]
                        struct Resp {
                            signature: String,
                        }
                        match serde_wasm_bindgen::from_value::<Resp>(val) {
                            Ok(r) => BridgeEvent::ShotSubmitted { signature: r.signature },
                            Err(e) => BridgeEvent::Error(format!("ER parse failed: {}", e)),
                        }
                    }
                    Err(e) => BridgeEvent::Error(format!("ER submit failed: {:?}", e)),
                };
                if let Ok(mut guard) = events.lock() {
                    guard.push(ev);
                }
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (shot, next_board);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_borsh_outcome_encoding_length() {
        let board = BoardState::initial();
        let bytes = SolanaBridgeClient::encode_outcome_borsh(&board);
        // 19 * 9 + 1(queen) + 1(turn) + 2(scores) + 1(completed) + 1(winner=None) + 32(hash) = 209
        assert_eq!(bytes.len(), 209);
    }
}
