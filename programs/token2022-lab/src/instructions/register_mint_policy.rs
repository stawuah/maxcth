use anchor_lang::prelude::*;

use crate::{
    constants::{token_2022_program_id, MINT_POLICY_SEED},
    state::{MintPolicy, ProtocolConfig, RegisterMintPolicyArgs},
    token_extensions::validate_token_2022_mint,
    ErrorCode,
};

#[derive(Accounts)]
pub struct RegisterMintPolicy<'info> {
    #[account(mut, has_one = authority)]
    pub config: Account<'info, ProtocolConfig>,
    pub authority: Signer<'info>,
    /// CHECK: The mint is validated by Token-2022 ownership and extension checks.
    pub mint: UncheckedAccount<'info>,
    #[account(
        init,
        payer = payer,
        space = 8 + MintPolicy::LEN,
        seeds = [MINT_POLICY_SEED, config.key().as_ref(), mint.key().as_ref()],
        bump
    )]
    pub mint_policy: Account<'info, MintPolicy>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<RegisterMintPolicy>, args: RegisterMintPolicyArgs) -> Result<()> {
    require!(!ctx.accounts.config.paused, ErrorCode::Paused);
    require_keys_eq!(
        ctx.accounts.config.authority,
        ctx.accounts.authority.key(),
        ErrorCode::Unauthorized
    );

    validate_token_2022_mint(
        &ctx.accounts.mint.to_account_info(),
        token_2022_program_id(),
        args.decimals,
        args.required_extension_mask,
    )?;

    let policy = &mut ctx.accounts.mint_policy;
    policy.config = ctx.accounts.config.key();
    policy.mint = ctx.accounts.mint.key();
    policy.decimals = args.decimals;
    policy.required_extension_mask = args.required_extension_mask;
    policy.is_enabled = true;
    policy.bump = ctx.bumps.mint_policy;

    Ok(())
}
