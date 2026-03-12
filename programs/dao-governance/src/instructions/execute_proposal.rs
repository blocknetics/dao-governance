use anchor_lang::prelude::*;

use crate::errors::GovernanceError;
use crate::events::ProposalExecuted;
use crate::state::*;

/// Execute a proposal that has passed and cleared the timelock.
///
/// Flow: Active → (voting ends) → Succeeded → Queued → (timelock) → Executed
/// This instruction handles the transition from Active/Succeeded → Queued → Executed.
pub fn handler(ctx: Context<ExecuteProposal>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require!(!config.is_paused, GovernanceError::ProtocolPaused);

    let proposal = &mut ctx.accounts.proposal;
    let clock = Clock::get()?;

    // If the proposal is Active and voting has ended, finalize it
    if proposal.status == ProposalStatus::Active {
        require!(
            proposal.is_voting_ended(clock.unix_timestamp),
            GovernanceError::VotingNotEnded
        );

        // Check quorum
        require!(
            proposal.has_quorum(config.quorum_votes),
            GovernanceError::QuorumNotReached
        );

        // Check if it passed
        require!(
            proposal.is_passing(),
            GovernanceError::ProposalDefeated
        );

        // Move to Queued with timelock
        proposal.status = ProposalStatus::Queued;
        proposal.queued_at = clock.unix_timestamp;

        // If timelock is 0, allow immediate execution
        if config.timelock_delay == 0 {
            proposal.status = ProposalStatus::Executed;
            proposal.executed_at = clock.unix_timestamp;
            config.total_executed = config
                .total_executed
                .checked_add(1)
                .ok_or(GovernanceError::MathOverflow)?;

            emit!(ProposalExecuted {
                proposal_id: proposal.proposal_id,
                executor: ctx.accounts.executor.key(),
                timestamp: clock.unix_timestamp,
            });
        }

        return Ok(());
    }

    // If the proposal is already Queued, check timelock
    if proposal.status == ProposalStatus::Queued {
        require!(
            proposal.is_timelock_elapsed(clock.unix_timestamp, config.timelock_delay),
            GovernanceError::TimelockNotElapsed
        );

        proposal.status = ProposalStatus::Executed;
        proposal.executed_at = clock.unix_timestamp;
        config.total_executed = config
            .total_executed
            .checked_add(1)
            .ok_or(GovernanceError::MathOverflow)?;

        emit!(ProposalExecuted {
            proposal_id: proposal.proposal_id,
            executor: ctx.accounts.executor.key(),
            timestamp: clock.unix_timestamp,
        });

        return Ok(());
    }

    // Any other status is invalid
    err!(GovernanceError::ProposalNotSucceeded)
}

#[derive(Accounts)]
pub struct ExecuteProposal<'info> {
    #[account(mut)]
    pub executor: Signer<'info>,

    #[account(
        mut,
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
