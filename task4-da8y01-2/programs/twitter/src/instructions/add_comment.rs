//-------------------------------------------------------------------------------
///
/// TASK: Implement the add comment functionality for the Twitter program
/// 
/// Requirements:
/// - Validate that comment content doesn't exceed maximum length
/// - Initialize a new comment account with proper PDA seeds
/// - Set comment fields: content, author, parent tweet, and bump
/// - Use content hash in PDA seeds for unique comment identification
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use anchor_lang::solana_program::{hash::hash, system_instruction, program::invoke_signed};
use crate::errors::TwitterError;
use crate::states::*;

pub fn add_comment(ctx: Context<AddCommentContext>, comment_content: String) -> Result<()> {
    // TODO: Implement add comment functionality
    //todo!()

    // Validate length
    require!(
        comment_content.as_bytes().len() <= COMMENT_LENGTH,
        TwitterError::CommentTooLong
    );

    let author = ctx.accounts.comment_author.key();
    let tweet_key = ctx.accounts.tweet.key();

    // Compute SHA256 hash of the comment content
    let content_hash = hash(comment_content.as_bytes());
    let content_hash_bytes = content_hash.to_bytes();

    // Derive PDA
    let (comment_pda, bump) = Pubkey::find_program_address(
        &[
            COMMENT_SEED.as_bytes(),
            author.as_ref(),
            content_hash_bytes.as_ref(),
            tweet_key.as_ref(),
        ],
        ctx.program_id,
    );

    // Verify PDA
    require_keys_eq!(
        comment_pda,
        ctx.accounts.comment.key(),
        TwitterError::InvalidCommentPDA
    );

    // Allocate and fund the account manually
    let space: usize = 8 + 32 + 32 + 4 + COMMENT_LENGTH + 1;
    let lamports = Rent::get()?.minimum_balance(space);

    invoke_signed(
        &system_instruction::create_account(
            &author,
            &comment_pda,
            lamports,
            space as u64,
            ctx.program_id,
        ),
        &[
            ctx.accounts.comment_author.to_account_info(),
            ctx.accounts.comment.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[&[
            COMMENT_SEED.as_bytes(),
            author.as_ref(),
            content_hash_bytes.as_ref(),
            tweet_key.as_ref(),
            &[bump],
        ]],
    )?;

    // --- Write data manually into the new account ---
    let mut account_data = ctx.accounts.comment.try_borrow_mut_data()?;
    let comment_struct = Comment {
        comment_author: author,
        parent_tweet: tweet_key,
        content: comment_content,
        bump,
    };

    // Serialize it into the account’s data section
    comment_struct.try_serialize(&mut *account_data)?;

    Ok(())
}

#[derive(Accounts)]
#[instruction(comment_content: String)]
pub struct AddCommentContext<'info> {
    // TODO: Add required account constraints

    #[account(mut)]
    pub comment_author: Signer<'info>,

    /// CHECK: Created manually via invoke_signed
    #[account(mut)]
    pub comment: UncheckedAccount<'info>,

    #[account(mut)]
    pub tweet: Account<'info, Tweet>,

    pub system_program: Program<'info, System>,
}
