//-------------------------------------------------------------------------------
///
/// TASK: Implement the deposit functionality for the on-chain vault
/// 
/// Requirements:
/// - Verify that the user has enough balance to deposit
/// - Verify that the vault is not locked
/// - Transfer lamports from user to vault using CPI (Cross-Program Invocation)
/// - Emit a deposit event after successful transfer
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use anchor_lang::system_program;
use anchor_lang::solana_program::program::invoke;
use anchor_lang::solana_program::system_instruction::transfer;
use crate::state::Vault;
use crate::errors::VaultError;
use crate::events::DepositEvent;

#[derive(Accounts)]
pub struct Deposit<'info> {
    // TODO: Add required accounts and constraints
    //pub placeholder: Signer<'info>,

    /// User sending SOL to the vault
    #[account(mut)]
    pub user: Signer<'info>,

    /// Vault that receives the SOL
    #[account(
        mut,
        seeds = [b"vault", vault.vault_authority.as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,

    pub system_program: Program<'info, System>,
}

pub fn _deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    // TODO: Implement deposit functionality
    //todo!()

    let vault = &ctx.accounts.vault;
    let user = &ctx.accounts.user;

    // Ensure vault is unlocked
    if vault.locked {
        return Err(VaultError::VaultLocked.into());
    }

    // Ensure user has enough lamports
    let user_balance = **user.to_account_info().lamports.borrow();
    if user_balance < amount {
        return Err(VaultError::InsufficientBalance.into());
    }

    // Transfer lamports from user → vault
    let transfer_accounts = system_program::Transfer {
        from: user.to_account_info(),
        to: vault.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(ctx.accounts.system_program.to_account_info(), transfer_accounts);
    system_program::transfer(cpi_ctx, amount)?;

    emit!(DepositEvent {
        amount,
        user: user.key(),
        vault: vault.key(),
    });

    Ok(())
}
