use anchor_lang::prelude::*;

use crate::{state::ProtocolConfig, ErrorCode};

#[derive(Accounts)]
pub struct SetPause<'info> {
    #[account(mut, has_one = authority)]
    pub config: Account<'info, ProtocolConfig>,
    pub authority: Signer<'info>,
}

pub fn handler(ctx: Context<SetPause>, paused: bool) -> Result<()> {
    require_keys_eq!(
        ctx.accounts.config.authority,
        ctx.accounts.authority.key(),
        ErrorCode::Unauthorized
    );

    ctx.accounts.config.paused = paused;
    emit!(PauseChanged {
        config: ctx.accounts.config.key(),
        paused,
    });
    Ok(())
}

#[event]
pub struct PauseChanged {
    pub config: Pubkey,
    pub paused: bool,
}
