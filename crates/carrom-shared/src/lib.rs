use carrom_core::{BoardState, ShotInput};

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DelegationInfo {
    pub is_delegated: bool,
    pub er_fqdn: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MatchSnapshot {
    pub match_id: u64,
    pub player_a: String,
    pub player_b: Option<String>,
    pub board: BoardState,
    pub last_shot: Option<ShotInput>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum WalletState {
    #[default]
    Disconnected,
    Connecting,
    Connected { pubkey: String },
}
