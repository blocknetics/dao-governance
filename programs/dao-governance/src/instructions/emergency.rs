use anchor_lang::prelude::*;

use crate::errors::GovernanceError;
use crate::events::{EmergencyPaused, EmergencyUnpaused};
use crate::state::*;

/// Toggle emergency pause on the governance protocol.
///
/// When paused, proposal creation, voting, execution, delegation,
/// and treasury operations are blocked. Only the authority can pause/unpause.
pub fn handler(ctx: Context<EmergencyPause>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    let clock = Clock::get()?;

    if config.is_paused {
        config.is_paused = false;
        emit!(EmergencyUnpaused {
            authority: ctx.accounts.authority.key(),
            timestamp: clock.unix_timestamp,
        });
    } else {
        config.is_paused = true;
        emit!(EmergencyPaused {
            authority: ctx.accounts.authority.key(),
            timestamp: clock.unix_timestamp,
        });
    }

    Ok(())
}

#[derive(Accounts)]
pub struct EmergencyPause<'info> {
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
