pub mod constants;
pub mod error;
pub mod state;
pub mod token_extensions;

use anchor_lang::prelude::*;

pub use constants::*;
pub use error::ErrorCode;
pub use state::{InitializeConfigArgs, MintPolicy, ProtocolConfig, RegisterMintPolicyArgs};
pub use token_extensions::*;

declare_id!("6wsvHvrzfizTZaS6tuXceC34xGqw2qZuFdrNrRnyNK5n");

#[program]
pub mod witness {
    use super::*;

    pub fn initialize_config(
        ctx: Context<InitializeConfig>,
        args: InitializeConfigArgs,
    ) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.authority = ctx.accounts.authority.key();
        config.collateral_mint = args.collateral_mint;
        config.stable_mint = args.stable_mint;
        config.token_program = crate::constants::token_2022_program_id();
        config.paused = false;
        config.bump = ctx.bumps.config;

        Ok(())
    }

    pub fn set_pause(ctx: Context<SetPause>, paused: bool) -> Result<()> {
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

    pub fn register_mint_policy(
        ctx: Context<RegisterMintPolicy>,
        args: RegisterMintPolicyArgs,
    ) -> Result<()> {
        require!(!ctx.accounts.config.paused, ErrorCode::Paused);
        require_keys_eq!(
            ctx.accounts.config.authority,
            ctx.accounts.authority.key(),
            ErrorCode::Unauthorized
        );

        validate_token_2022_mint(
            &ctx.accounts.mint.to_account_info(),
            crate::constants::token_2022_program_id(),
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
}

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

#[derive(Accounts)]
pub struct SetPause<'info> {
    #[account(mut, has_one = authority)]
    pub config: Account<'info, ProtocolConfig>,
    pub authority: Signer<'info>,
}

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

#[event]
pub struct PauseChanged {
    pub config: Pubkey,
    pub paused: bool,
}
