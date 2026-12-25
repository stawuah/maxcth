use witness::{
    required_extension_names, required_extensions, EXT_INTEREST_BEARING, EXT_METADATA_POINTER,
    EXT_PAUSABLE, EXT_TRANSFER_FEE,
};

#[test]
fn extension_masks_map_to_expected_extensions() {
    assert_eq!(
        required_extensions(EXT_TRANSFER_FEE | EXT_METADATA_POINTER),
        vec![
            spl_token_2022::extension::ExtensionType::TransferFeeConfig,
            spl_token_2022::extension::ExtensionType::MetadataPointer,
        ]
    );
}

#[test]
fn extension_names_are_readable() {
    assert_eq!(
        required_extension_names(EXT_INTEREST_BEARING | EXT_PAUSABLE),
        vec!["interest_bearing", "pausable"]
    );
}
