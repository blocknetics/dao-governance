use anchor_lang::prelude::*;
use anchor_spl::token::TokenAccount;

use crate::errors::GovernanceError;
use crate::events::VoteDelegated;
use crate::state::*;

/// Delegate voting power to another address.
///
/// The delegator's token balance becomes the delegation amount.
/// Prevents self-delegation.
pub fn handler(ctx: Context<Delegate>) -> Result<()> {
    let config = &ctx.accounts.config;
    require!(!config.is_paused, GovernanceError::ProtocolPaused);

    let delegator = ctx.accounts.delegator.key();
    let delegate = ctx.accounts.delegate.key();

    require!(delegator != delegate, GovernanceError::SelfDelegation);

    let token_balance = ctx.accounts.delegator_token_account.amount;
    require!(token_balance > 0, GovernanceError::BelowThreshold);

    let clock = Clock::get()?;
    let delegation = &mut ctx.accounts.delegation_record;
    delegation.delegator = delegator;
    delegation.delegate = delegate;
    delegation.amount = token_balance;
    delegation.delegated_at = clock.unix_timestamp;
    delegation.bump = ctx.bumps.delegation_record;

    emit!(VoteDelegated {
        delegator,
        delegate,
        amount: token_balance,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct Delegate<'info> {
    #[account(mut)]
    pub delegator: Signer<'info>,

    /// CHECK: The delegate address — does not need to sign
    pub delegate: UncheckedAccount<'info>,

    #[account(
        seeds = [b"governance"],
        bump = config.bump,
    )]
    pub config: Account<'info, GovernanceConfig>,

    /// The delegator's governance token account
    #[account(
        constraint = delegator_token_account.owner == delegator.key(),
        constraint = delegator_token_account.mint == config.governance_token_mint,
    )]
    pub delegator_token_account: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = delegator,
        space = 8 + DelegationRecord::INIT_SPACE,
        seeds = [b"delegation", delegator.key().as_ref()],
        bump,
    )]
    pub delegation_record: Account<'info, DelegationRecord>,

    pub system_program: Program<'info, System>,
}
