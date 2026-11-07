//! Immutable binding to Circle's USDC Stellar Asset Contract on Testnet.
//!
//! Symbol and precision alone cannot authenticate a token. Derive the SAC
//! address from the reviewed issuer/asset and the actual network before making
//! any call to the requested token. No SAC is deployed by this module.

use soroban_sdk::IntoVal;
use soroban_sdk::{
    contracttype, token::TokenClient, xdr::ToXdr, Address, Bytes, BytesN, Env, String,
};

use crate::Error;

#[path = "../../../config/assets/testnet.rs"]
mod testnet;

pub const ASSET_SCHEMA_VERSION: u32 = 1;
pub const USDC_DECIMALS: u32 = 7;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssetConfig {
    pub schema_version: u32,
    pub network_id: BytesN<32>,
    pub asset_code: String,
    pub issuer: Address,
    pub token: Address,
    pub decimals: u32,
}

#[contracttype]
#[derive(Clone)]
enum StorageKey {
    UsdcAsset,
}

pub struct AssetConfigured {
    pub token: Address,
    pub config: soroban_sdk::Val,
}
impl AssetConfigured {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "asset_configured",
            soroban_sdk::vec![env, soroban_sdk::IntoVal::into_val(&self.token, env)],
            soroban_sdk::vec![env, soroban_sdk::IntoVal::into_val(&self.config, env)],
        );
    }
}

// Constructor-only initialization. Asset replacement is not exposed.
pub fn initialize(env: &Env, token: Address) -> Result<(), Error> {
    if env.storage().instance().has(&StorageKey::UsdcAsset) {
        return Err(Error::AlreadyInitialized);
    }

    let network_id = env.ledger().network_id();
    let expected_network_id = env
        .crypto()
        .sha256(&Bytes::from_slice(
            env,
            testnet::NETWORK_PASSPHRASE.as_bytes(),
        ))
        .to_bytes();
    if network_id != expected_network_id {
        return Err(Error::UnsupportedNetwork);
    }

    let issuer = Address::from_str(env, testnet::USDC_ISSUER);
    let serialized_asset = usdc_asset_xdr(env, &issuer)?;
    let expected_token = env
        .deployer()
        .with_stellar_asset(serialized_asset)
        .deployed_address();
    if token != expected_token {
        return Err(Error::InvalidAsset);
    }

    // The deterministic identity check must precede all cross-contract calls.
    // An absent SAC or failing metadata invocation aborts initialization.
    if TokenClient::new(env, &token).decimals() != USDC_DECIMALS {
        return Err(Error::InvalidAsset);
    }

    let config = AssetConfig {
        schema_version: ASSET_SCHEMA_VERSION,
        network_id,
        asset_code: String::from_str(env, testnet::ASSET_CODE),
        issuer,
        token: token.clone(),
        decimals: USDC_DECIMALS,
    };
    env.storage()
        .instance()
        .set(&StorageKey::UsdcAsset, &config);
    let target = env.storage().max_ttl();
    env.storage().instance().extend_ttl(target / 2, target);
    AssetConfigured {
        token,
        config: (config).into_val(env),
    }
    .publish(env);
    Ok(())
}

// Reading configuration does not extend TTL or alter the binding.
pub fn get(env: &Env) -> Result<AssetConfig, Error> {
    env.storage()
        .instance()
        .get(&StorageKey::UsdcAsset)
        .ok_or(Error::NotInitialized)
}

// Encode Asset::CreditAlphanum4("USDC", issuer) without host-only XDR writers.
fn usdc_asset_xdr(env: &Env, issuer: &Address) -> Result<Bytes, Error> {
    // In SDK/XDR 28.0.0 an account Address serializes as:
    // ScVal::Address (4 bytes), ScAddress::Account (4 bytes), then AccountID
    // (PublicKeyTypeEd25519 discriminant + the 32-byte key). Keep AccountID
    // intact; prepend AssetType::CreditAlphanum4 and the four asset-code bytes.
    // Reject an unexpected layout rather than deriving from a truncated key.
    let issuer_xdr = issuer.clone().to_xdr(env);
    let account_prefix = Bytes::from_slice(env, &[0, 0, 0, 18, 0, 0, 0, 0, 0, 0, 0, 0]);
    if issuer_xdr.len() != 44 || issuer_xdr.slice(..12) != account_prefix {
        return Err(Error::InvalidAsset);
    }

    let mut asset = Bytes::from_slice(env, &[0, 0, 0, 1]);
    asset.append(&Bytes::from_slice(env, testnet::ASSET_CODE.as_bytes()));
    asset.append(&issuer_xdr.slice(8..));
    Ok(asset)
}
