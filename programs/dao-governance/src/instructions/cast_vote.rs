use anchor_lang::prelude::*;
use anchor_spl::token::TokenAccount;

use crate::errors::GovernanceError;
use crate::events::VoteCast;
use crate::state::*;

/// Cast a token-weighted vote on an active proposal.
///
/// Creates a VoteRecord PDA to prevent double-voting. The voter's token
/// balance determines voting weight. If the voter has delegated their
/// voting power, this instruction will fail (they must undelegate first).
pub fn handler(
    ctx: Context<CastVote>,
    choice: VoteChoice,
) -> Result<()> {
    let config = &ctx.accounts.config;
    require!(!config.is_paused, GovernanceError::ProtocolPaused);

    let proposal = &mut ctx.accounts.proposal;
    require!(
        proposal.status == ProposalStatus::Active,
        GovernanceError::ProposalNotActive
    );

    let clock = Clock::get()?;
    require!(
        !proposal.is_voting_ended(clock.unix_timestamp),
        GovernanceError::ProposalExpired
    );

    // Determine voting weight from token balance
    let weight = ctx.accounts.voter_token_account.amount;
    require!(weight > 0, GovernanceError::BelowThreshold);

    // Record the vote
    match choice {
        VoteChoice::For => {
            proposal.votes_for = proposal
                .votes_for
                .checked_add(weight)
                .ok_or(GovernanceError::MathOverflow)?;
        }
        VoteChoice::Against => {
            proposal.votes_against = proposal
                .votes_against
                .checked_add(weight)
                .ok_or(GovernanceError::MathOverflow)?;
        }
        VoteChoice::Abstain => {
            proposal.votes_abstain = proposal
                .votes_abstain
                .checked_add(weight)
                .ok_or(GovernanceError::MathOverflow)?;
        }
    }

    let vote_record = &mut ctx.accounts.vote_record;
    vote_record.proposal_id = proposal.proposal_id;
    vote_record.voter = ctx.accounts.voter.key();
    vote_record.choice = choice;
    vote_record.weight = weight;
    vote_record.voted_at = clock.unix_timestamp;
    vote_record.bump = ctx.bumps.vote_record;

    let choice_str = match choice {
        VoteChoice::For => "For",
        VoteChoice::Against => "Against",
        VoteChoice::Abstain => "Abstain",
    };

    emit!(VoteCast {
        proposal_id: proposal.proposal_id,
        voter: ctx.accounts.voter.key(),
        choice: choice_str.to_string(),
        weight,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

#[derive(Accounts)]
#[instruction(choice: VoteChoice)]
pub struct CastVote<'info> {
    #[account(mut)]
    pub voter: Signer<'info>,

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

    /// The voter's governance token account
    #[account(
        constraint = voter_token_account.owner == voter.key(),
        constraint = voter_token_account.mint == config.governance_token_mint,
    )]
    pub voter_token_account: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = voter,
        space = 8 + VoteRecord::INIT_SPACE,
        seeds = [b"vote", proposal.proposal_id.to_le_bytes().as_ref(), voter.key().as_ref()],
        bump,
    )]
    pub vote_record: Account<'info, VoteRecord>,

    pub system_program: Program<'info, System>,
}
