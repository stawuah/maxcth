use anchor_lang::prelude::*;

pub const CONFIG_SEED: &[u8] = b"config";
pub const MINT_POLICY_SEED: &[u8] = b"mint-policy";

pub type ExtensionMask = u64;

pub const EXT_TRANSFER_FEE: ExtensionMask = 1 << 0;
pub const EXT_METADATA_POINTER: ExtensionMask = 1 << 1;
pub const EXT_INTEREST_BEARING: ExtensionMask = 1 << 2;
pub const EXT_MINT_CLOSE_AUTHORITY: ExtensionMask = 1 << 3;
pub const EXT_PAUSABLE: ExtensionMask = 1 << 4;
pub const EXT_DEFAULT_ACCOUNT_STATE: ExtensionMask = 1 << 5;

pub fn token_2022_program_id() -> Pubkey {
    Pubkey::new_from_array(spl_token_2022::id().to_bytes())
}
