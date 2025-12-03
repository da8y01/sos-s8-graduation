//-------------------------------------------------------------------------------
///
/// TASK: Implement the withdraw functionality for the on-chain vault
/// 
/// Requirements:
/// - Verify that the vault is not locked
/// - Verify that the vault has enough balance to withdraw
/// - Transfer lamports from vault to vault authority
/// - Emit a withdraw event after successful transfer
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use anchor_lang::system_program;
use crate::state::Vault;
use crate::errors::VaultError;
use crate::events::WithdrawEvent;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    // TODO: Add required accounts and constraints
    //pub placeholder: Signer<'info>,

    /// Vault authority authorized to withdraw
    #[account(mut)]
    pub vault_authority: Signer<'info>,

    /// Vault storing SOL
    #[account(
        mut,
        seeds = [b"vault", vault_authority.key().as_ref()],
        bump,
        has_one = vault_authority
    )]
    pub vault: Account<'info, Vault>,

    pub system_program: Program<'info, System>,
}

pub fn _withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    // TODO: Implement withdraw functionality
    //todo!()

    let vault = &ctx.accounts.vault;
    let vault_authority = &ctx.accounts.vault_authority;

    // Ensure vault is unlocked
    if vault.locked {
        return Err(VaultError::VaultLocked.into());
    }

    // Ensure vault has enough lamports
    let vault_balance = **vault.to_account_info().lamports.borrow();
    if vault_balance < amount {
        return Err(VaultError::InsufficientBalance.into());
    }

    // Transfer lamports from vault → vault_authority
    **vault.to_account_info().try_borrow_mut_lamports()? -= amount;
    **vault_authority.to_account_info().try_borrow_mut_lamports()? += amount;

    emit!(WithdrawEvent {
        amount,
        vault_authority: vault_authority.key(),
        vault: vault.key(),
    });

    Ok(())
}
