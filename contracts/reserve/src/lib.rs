#![no_std]
//! Immutable custody and cash-ledger boundary. Only the bound core can mutate it.
use soroban_sdk::{
    contract, contractimpl, contracttype, token::TokenClient, Address, Env, MuxedAddress,
};
#[path = "../../rosca/src/error.rs"]
mod error;
pub use error::Error;
mod accounting;
#[path = "../../rosca/src/events.rs"]
mod events;
pub use accounting::AccountingSnapshot;
use accounting::Ledger;
#[path = "../../rosca/src/asset.rs"]
mod asset;
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Binding {
    pub core: Address,
    pub token: Address,
}
#[contracttype]
#[derive(Clone)]
enum Key {
    Binding,
    Ledger,
}
#[contract]
pub struct ReserveContract;
#[contractimpl]
impl ReserveContract {
    pub fn __constructor(env: Env, core: Address, usdc: Address) -> Result<(), Error> {
        // The counterpart core ID is derived from its reviewed fresh-deployment salt.
        // Contract identity, token identity and network are immutable after creation.
        if core.to_string().to_bytes().get(0) != Some(b'C')
            || core == env.current_contract_address()
        {
            return Err(Error::InvalidRoleConfiguration);
        }
        asset::initialize(&env, usdc.clone())?;
        env.storage()
            .instance()
            .set(&Key::Binding, &Binding { core, token: usdc });
        env.storage()
            .instance()
            .set(&Key::Ledger, &Ledger::default().snapshot());
        extend(&env);
        Ok(())
    }
    pub fn binding(env: Env) -> Binding {
        binding(&env)
    }
    pub fn accounting(env: Env) -> AccountingSnapshot {
        load(&env).snapshot()
    }
    pub fn balance(env: Env) -> i128 {
        TokenClient::new(&env, &binding(&env).token).balance(&env.current_contract_address())
    }
    pub fn commit(env: Env, next: AccountingSnapshot) -> Result<(), Error> {
        auth(&env);
        let old = load(&env).snapshot();
        let ledger = Ledger::from_snapshot(next.clone())?;
        // Transfers already commit their exact transition atomically. A matching
        // subsequent core checkpoint is an idempotent no-op.
        if old == next {
            return Ok(());
        }
        if old.controlled_cash != next.controlled_cash {
            return Err(Error::AccountingInvariant);
        }
        backing(&env, &old)?;
        store(&env, &ledger);
        Ok(())
    }
    pub fn receive(
        env: Env,
        payer: Address,
        amount: i128,
        before: AccountingSnapshot,
        next: AccountingSnapshot,
    ) -> Result<(), Error> {
        auth(&env);
        if amount <= 0 || payer == env.current_contract_address() {
            return Err(Error::InvalidAmount);
        }
        check(&env, &before, &next)?;
        if next.controlled_cash
            != before
                .controlled_cash
                .checked_add(amount)
                .ok_or(Error::ArithmeticOverflow)?
        {
            return Err(Error::AccountingInvariant);
        }
        let token = TokenClient::new(&env, &binding(&env).token);
        let to = env.current_contract_address();
        let actual = token.balance(&to);
        backing(&env, &before)?;
        let expected = actual
            .checked_add(amount)
            .ok_or(Error::ArithmeticOverflow)?;
        token.transfer(&payer, &MuxedAddress::from(to.clone()), &amount);
        if token.balance(&to) != expected {
            return Err(Error::TokenBalanceMismatch);
        }
        store(&env, &Ledger::from_snapshot(next)?);
        Ok(())
    }
    pub fn send(
        env: Env,
        recipient: Address,
        amount: i128,
        refund: bool,
        before: AccountingSnapshot,
        next: AccountingSnapshot,
    ) -> Result<(), Error> {
        auth(&env);
        if amount <= 0
            || recipient == env.current_contract_address()
            || recipient == binding(&env).core
        {
            return Err(Error::InvalidAmount);
        }
        check(&env, &before, &next)?;
        let l = Ledger::from_snapshot(before.clone())?;
        let expected = if refund {
            l.settle_reserved_refund(amount)?
        } else {
            l.settle_payout(amount)?
        };
        if next != expected.snapshot() {
            return Err(Error::AccountingInvariant);
        }
        backing(&env, &before)?;
        let token = TokenClient::new(&env, &binding(&env).token);
        let from = env.current_contract_address();
        let from_before = token.balance(&from);
        let to_before = token.balance(&recipient);
        let from_after = from_before
            .checked_sub(amount)
            .ok_or(Error::ArithmeticOverflow)?;
        let to_after = to_before
            .checked_add(amount)
            .ok_or(Error::ArithmeticOverflow)?;
        token.transfer(&from, &MuxedAddress::from(recipient.clone()), &amount);
        if token.balance(&from) != from_after || token.balance(&recipient) != to_after {
            return Err(Error::TokenBalanceMismatch);
        }
        store(&env, &expected);
        Ok(())
    }
    pub fn maintain(env: Env) {
        extend(&env)
    }
}
fn binding(env: &Env) -> Binding {
    env.storage().instance().get(&Key::Binding).unwrap()
}
fn auth(env: &Env) {
    binding(env).core.require_auth();
}
fn load(env: &Env) -> Ledger {
    Ledger::from_snapshot(env.storage().instance().get(&Key::Ledger).unwrap()).unwrap()
}
fn backing(env: &Env, s: &AccountingSnapshot) -> Result<(), Error> {
    if TokenClient::new(env, &binding(env).token).balance(&env.current_contract_address())
        < s.controlled_cash
    {
        Err(Error::InsufficientBacking)
    } else {
        Ok(())
    }
}
fn check(env: &Env, before: &AccountingSnapshot, next: &AccountingSnapshot) -> Result<(), Error> {
    if load(env).snapshot() != *before {
        return Err(Error::AccountingInvariant);
    }
    Ledger::from_snapshot(next.clone())?.reconcile()
}
fn store(env: &Env, l: &Ledger) {
    env.storage().instance().set(&Key::Ledger, &l.snapshot());
    extend(env)
}
fn extend(env: &Env) {
    let ttl = env.storage().max_ttl();
    env.storage().instance().extend_ttl(ttl / 2, ttl);
}
