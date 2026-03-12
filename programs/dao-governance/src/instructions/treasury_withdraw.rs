use anchor_lang::prelude::*;

use crate::errors::GovernanceError;
use crate::events::TreasuryWithdrawal;
use crate::state::*;

/// Withdraw SOL from the treasury vault.
///
/// Requires at least `threshold` number of authorized signers.
/// Each remaining account must be a Signer that appears in the treasury's
/// authorized signers list.
pub fn handler(ctx: Context<TreasuryWithdraw>, amount: u64) -> Result<()> {
    let config = &ctx.accounts.config;
    require!(!config.is_paused, GovernanceError::ProtocolPaused);

    let treasury = &mut ctx.accounts.treasury;

    // Count how many remaining accounts are authorized signers
    let mut signer_count: u8 = 0;
    for account_info in ctx.remaining_accounts.iter() {
        if account_info.is_signer
            && treasury.signers.contains(account_info.key)
        {
            signer_count += 1;
        }
    }

    require!(
        signer_count >= treasury.threshold,
        GovernanceError::InsufficientSignatures
    );

    // Check treasury has enough funds
    let treasury_vault = &ctx.accounts.treasury_vault;
    let vault_balance = treasury_vault.lamports();
    let rent_exempt = Rent::get()?.minimum_balance(0);
    let available = vault_balance.saturating_sub(rent_exempt);

    require!(
        available >= amount,
        GovernanceError::TreasuryInsufficientFunds
    );

    // Transfer SOL from treasury vault PDA via CPI
    let vault_bump = treasury.vault_bump;
    let seeds: &[&[u8]] = &[b"treasury-vault", &[vault_bump]];
    let signer_seeds = &[seeds];

    anchor_lang::system_program::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(),
            anchor_lang::system_program::Transfer {
                from: ctx.accounts.treasury_vault.to_account_info(),
                to: ctx.accounts.recipient.to_account_info(),
            },
            signer_seeds,
        ),
        amount,
    )?;

    treasury.total_withdrawn = treasury
        .total_withdrawn
        .checked_add(amount)
        .ok_or(GovernanceError::MathOverflow)?;

    let clock = Clock::get()?;
    emit!(TreasuryWithdrawal {
        recipient: ctx.accounts.recipient.key(),
        amount,
        signers_count: signer_count,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct TreasuryWithdraw<'info> {
    #[account(
        seeds = [b"governance"],
        bump = config.bump,
    )]
    pub config: Account<'info, GovernanceConfig>,

    #[account(
        mut,
        seeds = [b"treasury"],
        bump = treasury.bump,
    )]
    pub treasury: Account<'info, TreasuryConfig>,

    /// CHECK: Treasury vault PDA holding SOL
    #[account(
        mut,
        seeds = [b"treasury-vault"],
        bump = treasury.vault_bump,
    )]
    pub treasury_vault: UncheckedAccount<'info>,

    /// CHECK: Recipient of the withdrawal
    #[account(mut)]
    pub recipient: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}
