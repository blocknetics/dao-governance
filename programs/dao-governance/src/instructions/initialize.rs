use anchor_lang::prelude::*;
use anchor_spl::token::Mint;

use crate::errors::GovernanceError;
use crate::state::*;

/// Initialize the DAO governance protocol.
///
/// Sets up the GovernanceConfig and TreasuryConfig PDAs with the provided
/// parameters. The caller becomes the governance authority.
pub fn handler(
    ctx: Context<Initialize>,
    proposal_threshold: u64,
    quorum_votes: u64,
    voting_period: i64,
    timelock_delay: i64,
    treasury_signers: Vec<Pubkey>,
    treasury_threshold: u8,
) -> Result<()> {
    require!(
        proposal_threshold > 0,
        GovernanceError::InvalidParameter
    );
    require!(
        quorum_votes > 0,
        GovernanceError::InvalidParameter
    );
    require!(
        voting_period > 0,
        GovernanceError::InvalidParameter
    );
    require!(
        timelock_delay >= 0,
        GovernanceError::InvalidParameter
    );
    require!(
        !treasury_signers.is_empty() && treasury_signers.len() <= MAX_SIGNERS,
        GovernanceError::TooManySigners
    );
    require!(
        treasury_threshold > 0 && treasury_threshold as usize <= treasury_signers.len(),
        GovernanceError::InvalidParameter
    );

    let config = &mut ctx.accounts.config;
    config.authority = ctx.accounts.authority.key();
    config.governance_token_mint = ctx.accounts.governance_token_mint.key();
    config.proposal_threshold = proposal_threshold;
    config.quorum_votes = quorum_votes;
    config.voting_period = voting_period;
    config.timelock_delay = timelock_delay;
    config.proposal_count = 0;
    config.total_executed = 0;
    config.is_paused = false;
    config.bump = ctx.bumps.config;

    let treasury = &mut ctx.accounts.treasury;
    treasury.signers = treasury_signers;
    treasury.threshold = treasury_threshold;
    treasury.total_withdrawn = 0;
    treasury.bump = ctx.bumps.treasury;
    treasury.vault_bump = ctx.bumps.treasury_vault;

    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    /// The SPL token mint used for governance voting
    pub governance_token_mint: Account<'info, Mint>,

    #[account(
        init,
        payer = authority,
        space = 8 + GovernanceConfig::INIT_SPACE,
        seeds = [b"governance"],
        bump,
    )]
    pub config: Account<'info, GovernanceConfig>,

    #[account(
        init,
        payer = authority,
        space = 8 + TreasuryConfig::INIT_SPACE,
        seeds = [b"treasury"],
        bump,
    )]
    pub treasury: Account<'info, TreasuryConfig>,

    /// CHECK: Treasury vault PDA that holds SOL. No data, just lamports.
    #[account(
        mut,
        seeds = [b"treasury-vault"],
        bump,
    )]
    pub treasury_vault: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}
