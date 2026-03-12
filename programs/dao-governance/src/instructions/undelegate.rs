use anchor_lang::prelude::*;

use crate::events::DelegationRevoked;
use crate::state::*;

/// Remove a delegation and reclaim voting power.
///
/// Closes the DelegationRecord PDA and refunds rent to the delegator.
pub fn handler(ctx: Context<Undelegate>) -> Result<()> {
    let delegation = &ctx.accounts.delegation_record;
    let clock = Clock::get()?;

    emit!(DelegationRevoked {
        delegator: delegation.delegator,
        delegate: delegation.delegate,
        amount: delegation.amount,
        timestamp: clock.unix_timestamp,
    });

    // The account closure is handled by the `close` constraint below

    Ok(())
}

#[derive(Accounts)]
pub struct Undelegate<'info> {
    #[account(mut)]
    pub delegator: Signer<'info>,

    #[account(
        mut,
        close = delegator,
        seeds = [b"delegation", delegator.key().as_ref()],
        bump = delegation_record.bump,
        constraint = delegation_record.delegator == delegator.key(),
    )]
    pub delegation_record: Account<'info, DelegationRecord>,
}
