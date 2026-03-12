use anchor_lang::prelude::*;

pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;

use instructions::*;
use state::VoteChoice;

declare_id!("GoVRNz5KvMiVfm2SG7BRuRbBx8LaAqJkuEjcCSNWMF99");

/// DAO Governance Framework — On-chain governance for Solana
///
/// Features:
/// - Token-weighted voting
/// - Proposal lifecycle (Active → Succeeded → Queued → Executed)
/// - Timelock execution
/// - Quorum enforcement
/// - Vote delegation
/// - Multi-sig treasury management
/// - Emergency pause/unpause
#[program]
pub mod dao_governance {
    use super::*;

    /// Initialize the governance protocol with configuration and treasury.
    pub fn initialize(
        ctx: Context<Initialize>,
        proposal_threshold: u64,
        quorum_votes: u64,
        voting_period: i64,
        timelock_delay: i64,
        treasury_signers: Vec<Pubkey>,
        treasury_threshold: u8,
    ) -> Result<()> {
        instructions::initialize::handler(
            ctx,
            proposal_threshold,
            quorum_votes,
            voting_period,
            timelock_delay,
            treasury_signers,
            treasury_threshold,
        )
    }

    /// Create a new governance proposal.
    pub fn create_proposal(
        ctx: Context<CreateProposal>,
        description: String,
    ) -> Result<()> {
        instructions::create_proposal::handler(ctx, description)
    }

    /// Cast a token-weighted vote on an active proposal.
    pub fn cast_vote(
        ctx: Context<CastVote>,
        choice: VoteChoice,
    ) -> Result<()> {
        instructions::cast_vote::handler(ctx, choice)
    }

    /// Execute a proposal that has passed and cleared the timelock.
    pub fn execute_proposal(ctx: Context<ExecuteProposal>) -> Result<()> {
        instructions::execute_proposal::handler(ctx)
    }

    /// Cancel an active or queued proposal.
    pub fn cancel_proposal(ctx: Context<CancelProposal>) -> Result<()> {
        instructions::cancel_proposal::handler(ctx)
    }

    /// Delegate voting power to another address.
    pub fn delegate(ctx: Context<Delegate>) -> Result<()> {
        instructions::delegate::handler(ctx)
    }

    /// Remove a delegation and reclaim voting power.
    pub fn undelegate(ctx: Context<Undelegate>) -> Result<()> {
        instructions::undelegate::handler(ctx)
    }

    /// Withdraw SOL from the treasury (requires multi-sig).
    pub fn treasury_withdraw(ctx: Context<TreasuryWithdraw>, amount: u64) -> Result<()> {
        instructions::treasury_withdraw::handler(ctx, amount)
    }

    /// Update governance configuration parameters.
    pub fn update_config(
        ctx: Context<UpdateConfig>,
        new_proposal_threshold: Option<u64>,
        new_quorum_votes: Option<u64>,
        new_voting_period: Option<i64>,
        new_timelock_delay: Option<i64>,
    ) -> Result<()> {
        instructions::update_config::handler(
            ctx,
            new_proposal_threshold,
            new_quorum_votes,
            new_voting_period,
            new_timelock_delay,
        )
    }

    /// Toggle emergency pause on the governance protocol.
    pub fn emergency_pause(ctx: Context<EmergencyPause>) -> Result<()> {
        instructions::emergency::handler(ctx)
    }
}
