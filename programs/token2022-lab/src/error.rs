use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Only the configured authority may perform this action")]
    Unauthorized,
    #[msg("The protocol is paused")]
    Paused,
    #[msg("The mint must be owned by the Token-2022 program")]
    WrongToken2022Program,
    #[msg("The mint decimals do not match the configured policy")]
    InvalidDecimals,
    #[msg("A required Token-2022 extension is missing")]
    MissingRequiredExtension,
    #[msg("The mint account could not be decoded")]
    InvalidMintAccount,
    #[msg("The requested extension mask is empty")]
    EmptyExtensionMask,
}
