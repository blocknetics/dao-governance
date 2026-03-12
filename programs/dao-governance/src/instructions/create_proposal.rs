use anchor_lang::prelude::*;
use anchor_spl::token::TokenAccount;

use crate::errors::GovernanceError;
use crate::events::ProposalCreated;
use crate::state::*;

/// Create a new governance proposal.
///
/// The proposer must hold at least `proposal_threshold` governance tokens.
/// A new Proposal PDA is created with the next sequential ID.
pub fn handler(
    ctx: Context<CreateProposal>,
    description: String,
) -> Result<()> {
    let config = &mut ctx.accounts.config;

    require!(!config.is_paused, GovernanceError::ProtocolPaused);

    // Check proposer has enough governance tokens
    let proposer_tokens = ctx.accounts.proposer_token_account.amount;
    require!(
        proposer_tokens >= config.proposal_threshold,
        GovernanceError::BelowThreshold
    );

    let clock = Clock::get()?;
    let proposal_id = config.proposal_count;
    config.proposal_count = config
        .proposal_count
        .checked_add(1)
        .ok_or(GovernanceError::MathOverflow)?;

    let proposal = &mut ctx.accounts.proposal;
    proposal.proposal_id = proposal_id;
    proposal.proposer = ctx.accounts.proposer.key();
    proposal.description = description.clone();
    proposal.status = ProposalStatus::Active;
    proposal.votes_for = 0;
    proposal.votes_against = 0;
    proposal.votes_abstain = 0;
    proposal.start_time = clock.unix_timestamp;
    proposal.end_time = clock
        .unix_timestamp
        .checked_add(config.voting_period)
        .ok_or(GovernanceError::MathOverflow)?;
    proposal.queued_at = 0;
    proposal.executed_at = 0;
    proposal.bump = ctx.bumps.proposal;

    emit!(ProposalCreated {
        proposal_id,
        proposer: ctx.accounts.proposer.key(),
        description,
        end_time: proposal.end_time,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct CreateProposal<'info> {
    #[account(mut)]
    pub proposer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"governance"],
        bump = config.bump,
    )]
    pub config: Account<'info, GovernanceConfig>,

    /// The proposer's governance token account
    #[account(
        constraint = proposer_token_account.owner == proposer.key(),
        constraint = proposer_token_account.mint == config.governance_token_mint,
    )]
    pub proposer_token_account: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = proposer,
        space = 8 + Proposal::INIT_SPACE,
        seeds = [b"proposal", config.proposal_count.to_le_bytes().as_ref()],
        bump,
    )]
    pub proposal: Account<'info, Proposal>,

    pub system_program: Program<'info, System>,
}
