//! Compiled public asset allowlist for the Testnet-only Phase 04 contract.
//!
//! Reviewed 2026-11-04 against Circle's official USDC address list:
//! https://developers.circle.com/stablecoins/usdc-contract-addresses
//! Network passphrase reference:
//! https://developers.stellar.org/docs/platforms/stellar-disbursement-platform/admin-guide/advanced-configuration
//! This file contains no credentials and enables no transaction submission.

pub const NETWORK_PASSPHRASE: &str = "Test SDF Network ; September 2015";
pub const USDC_ISSUER: &str = "GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5";
pub const ASSET_CODE: &str = "USDC";
