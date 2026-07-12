use anchor_lang::prelude::*;

use crate::{constants::CONFIG_SEED, state::*, ErrorCode};

#[derive(Accounts)]
pub struct InitializeConfig<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + ProtocolConfig::LEN,
        seeds = [CONFIG_SEED, authority.key().as_ref()],
        bump
    )]
    pub config: Account<'info, ProtocolConfig>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<InitializeConfig>, args: InitializeConfigArgs) -> Result<()> {
    let config = &mut ctx.accounts.config;
    config.authority = ctx.accounts.authority.key();
    config.collateral_mint = args.collateral_mint;
    config.stable_mint = args.stable_mint;
    config.token_program = crate::constants::token_2022_program_id();
    config.paused = false;
    config.bump = ctx.bumps.config;

    require_keys_eq!(
        config.authority,
        ctx.accounts.authority.key(),
        ErrorCode::Unauthorized
    );
    Ok(())
}
