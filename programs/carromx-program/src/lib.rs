use anchor_lang::prelude::*;
use carrom_core::{BoardState, BASELINE_HALF_LEN, V_MAX, V_MIN};
use ephemeral_rollups_sdk::anchor::{commit, delegate, ephemeral};
use ephemeral_rollups_sdk::cpi::DelegateConfig;
use ephemeral_rollups_sdk::ephem::MagicIntentBundleBuilder;

pub mod errors;
pub mod state;

use errors::CarromError;
use state::{
    MatchAccount, OnChainMatchStatus, PlayerProfile, ShotInputArg, ShotOutcomeArg,
    TURN_TIMEOUT_SECS,
};

declare_id!("E3Rw3KFLMkswaf2hfGQuKvq1wdZMQdG4ypFSXqWgtwTA");

#[ephemeral]
#[program]
pub mod carromx_program {
    use super::*;

    /// Creates a new 1v1 match on Solana L1 with the standard initial 19-coin rack.
    pub fn create_match(ctx: Context<CreateMatch>, match_id: u64) -> Result<()> {
        let m = &mut ctx.accounts.match_account;
        let clock = Clock::get()?;

        m.match_id = match_id;
        m.player_a = ctx.accounts.player_a.key();
        m.player_b = Pubkey::default();
        m.session_a = Pubkey::default();
        m.session_a_exp = 0;
        m.session_b = Pubkey::default();
        m.session_b_exp = 0;
        m.status = OnChainMatchStatus::WaitingForOpponent;
        m.last_action_ts = clock.unix_timestamp;
        m.winner = None;
        m.profile_settled = false;
        m.bump = ctx.bumps.match_account;
        m.init_from_board(&BoardState::initial());
        Ok(())
    }

    /// Joins an open match on Solana L1 as Player B (Black).
    pub fn join_match(ctx: Context<JoinMatch>) -> Result<()> {
        let m = &mut ctx.accounts.match_account;
        require!(
            m.status == OnChainMatchStatus::WaitingForOpponent,
            CarromError::InvalidMatchStatus
        );
        require!(
            ctx.accounts.player_b.key() != m.player_a,
            CarromError::CannotJoinOwnMatch
        );

        m.player_b = ctx.accounts.player_b.key();
        m.status = OnChainMatchStatus::Ready;
        m.last_action_ts = Clock::get()?.unix_timestamp;
        Ok(())
    }

    /// Cancels an unjoined match and refunds rent to Player A.
    pub fn cancel_match(_ctx: Context<CancelMatch>) -> Result<()> {
        Ok(())
    }

    /// Authorizes an ephemeral browser Session Key for silent ER gameplay.
    pub fn authorize_session(
        ctx: Context<AuthorizeSession>,
        session_key: Pubkey,
        expires_at: i64,
    ) -> Result<()> {
        let clock = Clock::get()?;
        require!(expires_at > clock.unix_timestamp, CarromError::InvalidSessionExpiry);

        let m = &mut ctx.accounts.match_account;
        require!(
            m.status == OnChainMatchStatus::WaitingForOpponent
                || m.status == OnChainMatchStatus::Ready,
            CarromError::InvalidMatchStatus
        );

        let caller = ctx.accounts.player.key();
        if caller == m.player_a {
            m.session_a = session_key;
            m.session_a_exp = expires_at;
        } else if caller == m.player_b {
            m.session_b = session_key;
            m.session_b_exp = expires_at;
        } else {
            return err!(CarromError::NotParticipant);
        }
        Ok(())
    }

    /// Delegates MatchAccount to a MagicBlock Ephemeral Rollup and marks it Active.
    pub fn delegate_match(ctx: Context<DelegateMatch>, match_id: u64) -> Result<()> {
        ctx.accounts.delegate_match_account(
            &ctx.accounts.payer,
            &[b"match", &match_id.to_le_bytes()],
            DelegateConfig::default(),
        )?;
        Ok(())
    }

    /// Activates a Ready match (called on ER right after delegation or by first turn).
    pub fn start_match(ctx: Context<StartMatch>) -> Result<()> {
        let m = &mut ctx.accounts.match_account;
        require!(m.status == OnChainMatchStatus::Ready, CarromError::InvalidMatchStatus);
        let caller = ctx.accounts.signer.key();
        require!(
            caller == m.player_a || caller == m.player_b || caller == m.session_a || caller == m.session_b,
            CarromError::NotParticipant
        );
        m.status = OnChainMatchStatus::Active;
        m.last_action_ts = Clock::get()?.unix_timestamp;
        Ok(())
    }

    /// Executes a validated shot on the MagicBlock Ephemeral Rollup.
    /// Commits and undelegates back to L1 automatically if the match completes.
    pub fn submit_shot(
        ctx: Context<SubmitShot>,
        shot: ShotInputArg,
        outcome: ShotOutcomeArg,
    ) -> Result<()> {
        let clock = Clock::get()?;
        let m = &mut ctx.accounts.match_account;

        if m.status == OnChainMatchStatus::Ready {
            m.status = OnChainMatchStatus::Active;
        }
        require!(m.status == OnChainMatchStatus::Active, CarromError::InvalidMatchStatus);
        require!(shot.expected_seq == m.action_seq, CarromError::SequenceMismatch);

        // Verify turn signer (main wallet OR valid non-expired session key)
        let signer_key = ctx.accounts.signer.key();
        let is_valid_signer = if m.current_turn == 0 {
            signer_key == m.player_a
                || (signer_key == m.session_a && clock.unix_timestamp <= m.session_a_exp)
        } else {
            signer_key == m.player_b
                || (signer_key == m.session_b && clock.unix_timestamp <= m.session_b_exp)
        };
        require!(is_valid_signer, CarromError::NotPlayersTurn);

        // Validate striker baseline bounds and shot velocity bounds
        let sx = shot.striker_x as i64;
        require!(
            (-BASELINE_HALF_LEN..=BASELINE_HALF_LEN).contains(&sx),
            CarromError::StrikerOutOfBounds
        );
        let speed_sq = (shot.vx as i128) * (shot.vx as i128) + (shot.vy as i128) * (shot.vy as i128);
        let min_sq = (V_MIN as i128) * (V_MIN as i128);
        let max_sq = (V_MAX as i128) * (V_MAX as i128);
        require!(speed_sq >= min_sq && speed_sq <= max_sq, CarromError::ShotPowerOutOfBounds);

        // Apply outcome
        m.coins = outcome.next_coins;
        m.queen_state = outcome.next_queen_state;
        m.current_turn = outcome.next_turn;
        m.score_a = outcome.score_a;
        m.score_b = outcome.score_b;
        m.state_hash = outcome.next_state_hash;
        m.action_seq = m.action_seq.saturating_add(1);
        m.last_action_ts = clock.unix_timestamp;

        if outcome.completed {
            m.status = OnChainMatchStatus::Completed;
            m.winner = match outcome.winner_side {
                Some(0) => Some(m.player_a),
                Some(1) => Some(m.player_b),
                _ => None,
            };

            MagicIntentBundleBuilder::new(
                ctx.accounts.signer.to_account_info(),
                ctx.accounts.magic_context.to_account_info(),
                ctx.accounts.magic_program.to_account_info(),
            )
            .commit_and_undelegate(&[ctx.accounts.match_account.to_account_info()])
            .build_and_invoke()?;
        }

        Ok(())
    }

    /// Flags a match as Disputed on the ER if the opponent's deterministic simulation disagrees.
    pub fn dispute_shot(ctx: Context<DisputeShot>, disputed_seq: u32) -> Result<()> {
        let m = &mut ctx.accounts.match_account;
        require!(m.status == OnChainMatchStatus::Active, CarromError::InvalidMatchStatus);
        require!(disputed_seq == m.action_seq, CarromError::SequenceMismatch);
        let caller = ctx.accounts.signer.key();
        require!(
            caller == m.player_a || caller == m.player_b || caller == m.session_a || caller == m.session_b,
            CarromError::NotParticipant
        );
        m.status = OnChainMatchStatus::Disputed;
        Ok(())
    }

    /// Claims a timeout victory on the ER if the active player exceeds TURN_TIMEOUT_SECS.
    pub fn claim_timeout(ctx: Context<SubmitShot>) -> Result<()> {
        let clock = Clock::get()?;
        let m = &mut ctx.accounts.match_account;
        require!(m.status == OnChainMatchStatus::Active, CarromError::InvalidMatchStatus);
        require!(
            clock.unix_timestamp - m.last_action_ts > TURN_TIMEOUT_SECS,
            CarromError::TimeoutNotReached
        );

        let caller = ctx.accounts.signer.key();
        // Waiting player claims the win
        let waiting_is_a = m.current_turn == 1;
        let valid_claimer = if waiting_is_a {
            caller == m.player_a || caller == m.session_a
        } else {
            caller == m.player_b || caller == m.session_b
        };
        require!(valid_claimer, CarromError::NotParticipant);

        m.status = OnChainMatchStatus::Completed;
        m.winner = Some(if waiting_is_a { m.player_a } else { m.player_b });

        MagicIntentBundleBuilder::new(
            ctx.accounts.signer.to_account_info(),
            ctx.accounts.magic_context.to_account_info(),
            ctx.accounts.magic_program.to_account_info(),
        )
        .commit_and_undelegate(&[ctx.accounts.match_account.to_account_info()])
        .build_and_invoke()?;

        Ok(())
    }

    /// Settles PlayerProfile win/loss stats on Solana L1 after MatchAccount undelegation.
    pub fn finalize_profile(ctx: Context<FinalizeProfile>) -> Result<()> {
        let m = &mut ctx.accounts.match_account;
        require!(m.status == OnChainMatchStatus::Completed, CarromError::InvalidMatchStatus);
        require!(!m.profile_settled, CarromError::AlreadySettled);

        let pa = &mut ctx.accounts.profile_a;
        if pa.wallet == Pubkey::default() {
            pa.wallet = m.player_a;
            pa.bump = ctx.bumps.profile_a;
        }
        pa.matches_played = pa.matches_played.saturating_add(1);

        let pb = &mut ctx.accounts.profile_b;
        if pb.wallet == Pubkey::default() {
            pb.wallet = m.player_b;
            pb.bump = ctx.bumps.profile_b;
        }
        pb.matches_played = pb.matches_played.saturating_add(1);

        if let Some(winner) = m.winner {
            if winner == m.player_a {
                pa.wins = pa.wins.saturating_add(1);
                pb.losses = pb.losses.saturating_add(1);
            } else if winner == m.player_b {
                pb.wins = pb.wins.saturating_add(1);
                pa.losses = pa.losses.saturating_add(1);
            }
        }

        m.profile_settled = true;
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(match_id: u64)]
pub struct CreateMatch<'info> {
    #[account(mut)]
    pub player_a: Signer<'info>,
    #[account(
        init,
        payer = player_a,
        space = 8 + MatchAccount::INIT_SPACE,
        seeds = [b"match", match_id.to_le_bytes().as_ref()],
        bump
    )]
    pub match_account: Account<'info, MatchAccount>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct JoinMatch<'info> {
    #[account(mut)]
    pub player_b: Signer<'info>,
    #[account(mut)]
    pub match_account: Account<'info, MatchAccount>,
}

#[derive(Accounts)]
pub struct CancelMatch<'info> {
    #[account(mut)]
    pub player_a: Signer<'info>,
    #[account(
        mut,
        close = player_a,
        has_one = player_a,
        constraint = match_account.status == OnChainMatchStatus::WaitingForOpponent @ CarromError::InvalidMatchStatus
    )]
    pub match_account: Account<'info, MatchAccount>,
}

#[derive(Accounts)]
pub struct AuthorizeSession<'info> {
    pub player: Signer<'info>,
    #[account(mut)]
    pub match_account: Account<'info, MatchAccount>,
}

#[delegate]
#[derive(Accounts)]
#[instruction(match_id: u64)]
pub struct DelegateMatch<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: The MatchAccount PDA to delegate to MagicBlock ER
    #[account(mut, del, seeds = [b"match", match_id.to_le_bytes().as_ref()], bump)]
    pub match_account: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct StartMatch<'info> {
    pub signer: Signer<'info>,
    #[account(mut)]
    pub match_account: Account<'info, MatchAccount>,
}

#[commit]
#[derive(Accounts)]
pub struct SubmitShot<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(mut)]
    pub match_account: Account<'info, MatchAccount>,
}

#[derive(Accounts)]
pub struct DisputeShot<'info> {
    pub signer: Signer<'info>,
    #[account(mut)]
    pub match_account: Account<'info, MatchAccount>,
}

#[derive(Accounts)]
pub struct FinalizeProfile<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(mut)]
    pub match_account: Account<'info, MatchAccount>,
    #[account(
        init_if_needed,
        payer = payer,
        space = 8 + PlayerProfile::INIT_SPACE,
        seeds = [b"player", match_account.player_a.as_ref()],
        bump
    )]
    pub profile_a: Account<'info, PlayerProfile>,
    #[account(
        init_if_needed,
        payer = payer,
        space = 8 + PlayerProfile::INIT_SPACE,
        seeds = [b"player", match_account.player_b.as_ref()],
        bump
    )]
    pub profile_b: Account<'info, PlayerProfile>,
    pub system_program: Program<'info, System>,
}
