# Witness

**An Anchor practice project for learning how Solana Token-2022 programs check the tokens they accept.**

Token-2022 mints can carry extensions such as transfer fees or a pause switch. A
program that accepts any mint can be surprised by them. Witness is a small safety
gate: an admin registers a mint only after the program has checked its owner,
decimals and required extensions.

> **For learning only.** Not audited, and it does not mint, burn or move tokens.

## What you can learn from it

- Setting up protocol state in a program-derived address (PDA)
- Restricting admin actions to one authority
- Pausing part of a program
- Reading Token-2022 mint data and its extensions safely

## Run the tests

Install [Rust](https://rustup.rs), then:

```bash
git clone https://github.com/stawuah/witness.git
cd witness
cargo test --locked
```

The repository pins Rust 1.89.0. The tests cover how extension masks map to
Token-2022 extensions. The on-chain instructions do not have integration tests yet.

## Instructions

| Instruction | What it does |
| --- | --- |
| `initialize_config` | Creates the config with its authority, collateral mint and stable mint |
| `set_pause` | Pauses or resumes mint registration, and emits `PauseChanged` |
| `register_mint_policy` | Validates a Token-2022 mint and records its policy |

`set_pause` and `register_mint_policy` need the config authority's signature.

## Accounts

| Account | PDA seeds | Stores |
| --- | --- | --- |
| `ProtocolConfig` | `"config"`, authority | Authority, collateral and stable mints, token program, pause state |
| `MintPolicy` | `"mint-policy"`, config, mint | Mint, decimals, required extensions, enabled flag |

## Extension checks

Required extensions are passed as a bit mask. Combine flags with `|`. An empty mask
is rejected.

| Flag | Token-2022 extension |
| --- | --- |
| `EXT_TRANSFER_FEE` | Transfer fee |
| `EXT_METADATA_POINTER` | Metadata pointer |
| `EXT_INTEREST_BEARING` | Interest bearing |
| `EXT_MINT_CLOSE_AUTHORITY` | Mint close authority |
| `EXT_PAUSABLE` | Pausable |
| `EXT_DEFAULT_ACCOUNT_STATE` | Default account state |

The check confirms that required extensions are **present**. It does not reject a
mint for having extra ones, which a production program would need to consider.

## Where to look

The program is in [`programs/token2022-lab/src`](programs/token2022-lab/src):

- [`lib.rs`](programs/token2022-lab/src/lib.rs): instructions and account constraints
- [`token_extensions.rs`](programs/token2022-lab/src/token_extensions.rs): mint validation
- [`state.rs`](programs/token2022-lab/src/state.rs): stored accounts
- [`error.rs`](programs/token2022-lab/src/error.rs): error codes

## Next steps

- [ ] Integration tests with LiteSVM
- [ ] Mint creation through a cross-program call to Token-2022
- [ ] Token-2022 associated token accounts
- [ ] Mint, burn and transfer instructions
- [ ] Extension-specific rules, such as a maximum transfer fee

## Related

[The Solana Ghana curriculum](https://github.com/stawuah/solana-ghana/tree/main/curriculum) is a full exercise path from
Rust basics to production Solana programs.
