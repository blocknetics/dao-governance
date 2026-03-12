use anchor_lang::prelude::*;

use crate::errors::GovernanceError;
use crate::events::ConfigUpdated;
use crate::state::*;

/// Update governance configuration parameters.
///
/// Only the governance authority can update these parameters.
pub fn handler(
    ctx: Context<UpdateConfig>,
    new_proposal_threshold: Option<u64>,
    new_quorum_votes: Option<u64>,
    new_voting_period: Option<i64>,
    new_timelock_delay: Option<i64>,
) -> Result<()> {
    let config = &mut ctx.accounts.config;
    let clock = Clock::get()?;

    if let Some(val) = new_proposal_threshold {
        require!(val > 0, GovernanceError::InvalidParameter);
        let old = config.proposal_threshold;
        config.proposal_threshold = val;
        emit!(ConfigUpdated {
            authority: ctx.accounts.authority.key(),
            field: "proposal_threshold".to_string(),
            old_value: old,
            new_value: val,
            timestamp: clock.unix_timestamp,
        });
    }

    if let Some(val) = new_quorum_votes {
        require!(val > 0, GovernanceError::InvalidParameter);
        let old = config.quorum_votes;
        config.quorum_votes = val;
        emit!(ConfigUpdated {
            authority: ctx.accounts.authority.key(),
            field: "quorum_votes".to_string(),
            old_value: old,
            new_value: val,
            timestamp: clock.unix_timestamp,
        });
    }

    if let Some(val) = new_voting_period {
        require!(val > 0, GovernanceError::InvalidParameter);
        let old = config.voting_period;
        config.voting_period = val;
        emit!(ConfigUpdated {
            authority: ctx.accounts.authority.key(),
            field: "voting_period".to_string(),
            old_value: old as u64,
            new_value: val as u64,
            timestamp: clock.unix_timestamp,
        });
    }

    if let Some(val) = new_timelock_delay {
        require!(val >= 0, GovernanceError::InvalidParameter);
        let old = config.timelock_delay;
        config.timelock_delay = val;
        emit!(ConfigUpdated {
            authority: ctx.accounts.authority.key(),
            field: "timelock_delay".to_string(),
            old_value: old as u64,
            new_value: val as u64,
            timestamp: clock.unix_timestamp,
        });
    }

    Ok(())
}

#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    #[account(
        constraint = authority.key() == config.authority @ GovernanceError::Unauthorized,
    )]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [b"governance"],
        bump = config.bump,
    )]
    pub config: Account<'info, GovernanceConfig>,
}
