use anchor_lang::prelude::*;

use crate::errors::GovernanceError;
use crate::events::ProposalCancelled;
use crate::state::*;

/// Cancel a proposal.
///
/// Can be called by either the original proposer or the governance authority.
/// Only proposals in Active or Queued status can be cancelled.
pub fn handler(ctx: Context<CancelProposal>) -> Result<()> {
    let config = &ctx.accounts.config;
    let proposal = &mut ctx.accounts.proposal;
    let caller = ctx.accounts.caller.key();

    // Only proposer or authority can cancel
    require!(
        caller == proposal.proposer || caller == config.authority,
        GovernanceError::Unauthorized
    );

    // Only Active or Queued proposals can be cancelled
    require!(
        proposal.status == ProposalStatus::Active || proposal.status == ProposalStatus::Queued,
        GovernanceError::ProposalNotCancellable
    );

    let clock = Clock::get()?;
    proposal.status = ProposalStatus::Cancelled;

    emit!(ProposalCancelled {
        proposal_id: proposal.proposal_id,
        cancelled_by: caller,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct CancelProposal<'info> {
    #[account(mut)]
    pub caller: Signer<'info>,

    #[account(
        seeds = [b"governance"],
        bump = config.bump,
    )]
    pub config: Account<'info, GovernanceConfig>,

    #[account(
        mut,
        seeds = [b"proposal", proposal.proposal_id.to_le_bytes().as_ref()],
        bump = proposal.bump,
    )]
    pub proposal: Account<'info, Proposal>,
}
