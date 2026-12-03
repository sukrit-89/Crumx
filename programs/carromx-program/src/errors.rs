use anchor_lang::prelude::*;

#[error_code]
pub enum CarromError {
    #[msg("Match is not in the required status for this action")]
    InvalidMatchStatus,
    #[msg("Player cannot join their own match")]
    CannotJoinOwnMatch,
    #[msg("Caller is not a participant in this match")]
    NotParticipant,
    #[msg("It is not this player's turn")]
    NotPlayersTurn,
    #[msg("Session key is expired or unauthorized")]
    InvalidSessionKey,
    #[msg("Shot sequence number does not match current action_seq")]
    SequenceMismatch,
    #[msg("Striker X position is out of baseline bounds")]
    StrikerOutOfBounds,
    #[msg("Shot velocity is outside allowed [V_MIN, V_MAX] bounds")]
    ShotPowerOutOfBounds,
    #[msg("Turn timeout has not elapsed yet")]
    TimeoutNotReached,
    #[msg("Match profile stats have already been finalized")]
    AlreadySettled,
    #[msg("Session expiration must be in the future")]
    InvalidSessionExpiry,
}
