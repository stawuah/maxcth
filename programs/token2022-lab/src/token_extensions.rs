use anchor_lang::{prelude::*, require};
use spl_token_2022::extension::{BaseStateWithExtensions, ExtensionType, StateWithExtensions};
use spl_token_2022::state::Mint;

use crate::{
    constants::{
        ExtensionMask, EXT_DEFAULT_ACCOUNT_STATE, EXT_INTEREST_BEARING, EXT_METADATA_POINTER,
        EXT_MINT_CLOSE_AUTHORITY, EXT_PAUSABLE, EXT_TRANSFER_FEE,
    },
    error::ErrorCode,
};

pub fn validate_token_2022_mint(
    mint_info: &AccountInfo,
    expected_program_id: Pubkey,
    expected_decimals: u8,
    required_extension_mask: ExtensionMask,
) -> Result<()> {
    require!(required_extension_mask != 0, ErrorCode::EmptyExtensionMask);
    require_keys_eq!(
        *mint_info.owner,
        expected_program_id,
        ErrorCode::WrongToken2022Program
    );

    let mint_data = mint_info.data.borrow();
    let mint = StateWithExtensions::<Mint>::unpack(&mint_data)
        .map_err(|_| error!(ErrorCode::InvalidMintAccount))?;
    require!(
        mint.base.decimals == expected_decimals,
        ErrorCode::InvalidDecimals
    );

    let extension_types = mint
        .get_extension_types()
        .map_err(|_| error!(ErrorCode::InvalidMintAccount))?;

    for required_extension in required_extensions(required_extension_mask) {
        require!(
            extension_types.contains(&required_extension),
            ErrorCode::MissingRequiredExtension
        );
    }

    Ok(())
}

pub fn required_extensions(mask: ExtensionMask) -> Vec<ExtensionType> {
    let mut required = Vec::new();
    if mask & EXT_TRANSFER_FEE != 0 {
        required.push(ExtensionType::TransferFeeConfig);
    }
    if mask & EXT_METADATA_POINTER != 0 {
        required.push(ExtensionType::MetadataPointer);
    }
    if mask & EXT_INTEREST_BEARING != 0 {
        required.push(ExtensionType::InterestBearingConfig);
    }
    if mask & EXT_MINT_CLOSE_AUTHORITY != 0 {
        required.push(ExtensionType::MintCloseAuthority);
    }
    if mask & EXT_PAUSABLE != 0 {
        required.push(ExtensionType::Pausable);
    }
    if mask & EXT_DEFAULT_ACCOUNT_STATE != 0 {
        required.push(ExtensionType::DefaultAccountState);
    }
    required
}

pub fn required_extension_names(mask: ExtensionMask) -> Vec<&'static str> {
    required_extensions(mask)
        .into_iter()
        .map(|extension| match extension {
            ExtensionType::TransferFeeConfig => "transfer_fee",
            ExtensionType::MetadataPointer => "metadata_pointer",
            ExtensionType::InterestBearingConfig => "interest_bearing",
            ExtensionType::MintCloseAuthority => "mint_close_authority",
            ExtensionType::Pausable => "pausable",
            ExtensionType::DefaultAccountState => "default_account_state",
            _ => "other",
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_extension_masks() {
        let extensions = required_extensions(EXT_TRANSFER_FEE | EXT_METADATA_POINTER);
        assert_eq!(
            extensions,
            vec![
                ExtensionType::TransferFeeConfig,
                ExtensionType::MetadataPointer
            ]
        );
    }

    #[test]
    fn names_are_stable_for_learning_notes() {
        assert_eq!(
            required_extension_names(EXT_INTEREST_BEARING | EXT_PAUSABLE),
            vec!["interest_bearing", "pausable"]
        );
    }
}
