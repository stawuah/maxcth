# Maxcth

Maxcth is an Anchor project for learning how Solana Token-2022 apps are put
together.

## Plain English

This project is a practice app that teaches you how to:

- set up a protocol with an owner
- pause the app when you need to stop actions
- define rules for which Token-2022 mints are allowed
- check that a mint really belongs to the Token-2022 program
- check mint extensions before trusting the token

Think of it as a small safety gate for a future token product.

## What the code currently does

- creates a `ProtocolConfig` account for protocol settings
- stores the authority, collateral mint, stable mint, and pause state
- creates `MintPolicy` accounts for approved Token-2022 mints
- validates mint ownership, decimals, and required extensions
- provides helper functions for mapping extension flags to Token-2022 features

## Why this exists

The goal is to give you a clean starting point for learning:

- Anchor account validation
- program-derived addresses
- Token-2022 mint checks
- token extension inspection
- authority-gated admin actions

## What to build next

1. Add mint creation CPI using `spl-token-2022`
2. Add associated token account creation for Token-2022
3. Add mint, burn, and transfer instructions
4. Add extension-specific rules like transfer fees or metadata checks
5. Add integration tests with LiteSVM or local validator
