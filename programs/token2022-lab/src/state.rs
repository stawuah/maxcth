use anchor_lang::prelude::*;

use crate::constants::ExtensionMask;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InitializeConfigArgs {
    pub stable_mint: Pubkey,
    pub collateral_mint: Pubkey,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RegisterMintPolicyArgs {
    pub decimals: u8,
    pub required_extension_mask: ExtensionMask,
}

#[account]
#[derive(Default)]
pub struct ProtocolConfig {
    pub authority: Pubkey,
    pub collateral_mint: Pubkey,
    pub stable_mint: Pubkey,
    pub token_program: Pubkey,
    pub paused: bool,
    pub bump: u8,
}

impl ProtocolConfig {
    pub const LEN: usize = 32 + 32 + 32 + 32 + 1 + 1;
}

#[account]
#[derive(Default)]
pub struct MintPolicy {
    pub config: Pubkey,
    pub mint: Pubkey,
    pub decimals: u8,
    pub required_extension_mask: ExtensionMask,
    pub is_enabled: bool,
    pub bump: u8,
}

impl MintPolicy {
    pub const LEN: usize = 32 + 32 + 1 + 8 + 1 + 1;
}
