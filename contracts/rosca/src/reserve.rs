//! Core-only adapter to immutable reserve custody. Retry identities stay in core.
use crate::{
    accounting::{AccountingSnapshot, Ledger},
    asset, circle, Error,
};
use soroban_sdk::{contractclient, contracttype, Address, BytesN, Env};
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VaultBinding {
    pub core: Address,
    pub token: Address,
}
#[contractclient(name = "VaultClient")]
pub trait VaultInterface {
    fn binding(env: Env) -> VaultBinding;
    fn accounting(env: Env) -> AccountingSnapshot;
    fn balance(env: Env) -> i128;
    fn commit(env: Env, next: AccountingSnapshot) -> Result<(), Error>;
    fn receive(
        env: Env,
        payer: Address,
        amount: i128,
        before: AccountingSnapshot,
        next: AccountingSnapshot,
    ) -> Result<(), Error>;
    fn send(
        env: Env,
        recipient: Address,
        amount: i128,
        refund: bool,
        before: AccountingSnapshot,
        next: AccountingSnapshot,
    ) -> Result<(), Error>;
    fn maintain(env: Env);
}
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReserveTopUp {
    pub id: BytesN<32>,
    pub schema_version: u32,
    pub payer: Address,
    pub token: Address,
    pub amount: i128,
    pub paid_at: u64,
}}
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustodyStatus {
    pub accounting: AccountingSnapshot,
    pub actual_token_balance: i128,
    pub unallocated_cash: i128,
    pub backing_shortfall: i128,
}}
#[contracttype]
#[derive(Clone)]
enum Key {
    Vault,
    TopUp(BytesN<32>),
}
pub struct ReserveToppedUp {
    pub id: BytesN<32>,

    pub payer: Address,
    pub amount: i128,
    pub paid_at: u64,
    pub controlled_cash: i128,
    pub pool_cash: i128,
}
impl ReserveToppedUp {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "reserve_topped_up",
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.id, env),
                soroban_sdk::IntoVal::into_val(&self.payer, env)
            ],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.amount, env),
                soroban_sdk::IntoVal::into_val(&self.paid_at, env),
                soroban_sdk::IntoVal::into_val(&self.controlled_cash, env),
                soroban_sdk::IntoVal::into_val(&self.pool_cash, env)
            ],
        );
    }
}

pub fn initialize(env: &Env, address: Address) -> Result<(), Error> {
    if env.storage().instance().has(&Key::Vault) {
        return Err(Error::AlreadyInitialized);
    }
    if address == env.current_contract_address() {
        return Err(Error::InvalidRoleConfiguration);
    }
    let client = VaultClient::new(env, &address);
    let binding = client.binding();
    if binding.core != env.current_contract_address()
        || binding.token != asset::get(env)?.token
        || client.accounting() != AccountingSnapshot::default()
    {
        return Err(Error::InvalidAsset);
    }
    env.storage().instance().set(&Key::Vault, &address);
    extend_instance(env);
    Ok(())
}
pub fn address(env: &Env) -> Result<Address, Error> {
    env.storage()
        .instance()
        .get(&Key::Vault)
        .ok_or(Error::NotInitialized)
}
pub(crate) fn vault(env: &Env) -> Result<VaultClient<'_>, Error> {
    Ok(VaultClient::new(env, &address(env)?))
}
pub fn accounting(env: &Env) -> Result<AccountingSnapshot, Error> {
    Ok(vault(env)?.accounting())
}
pub fn custody(env: &Env) -> Result<CustodyStatus, Error> {
    let client = vault(env)?;
    let a = client.accounting();
    let actual = client.balance();
    if actual < 0 {
        return Err(Error::AccountingInvariant);
    }
    Ok(CustodyStatus {
        accounting: a.clone(),
        actual_token_balance: actual,
        unallocated_cash: (actual - a.controlled_cash).max(0),
        backing_shortfall: (a.controlled_cash - actual).max(0),
    })
}
pub fn top_up(env: &Env, id: BytesN<32>, amount: i128) -> Result<ReserveTopUp, Error> {
    let payer = circle::operator(env)?;
    payer.require_auth();
    let token = asset::get(env)?.token;
    if let Ok(r) = get_top_up(env, id.clone()) {
        if r.amount != amount || r.payer != payer || r.token != token {
            return Err(Error::TopUpConflict);
        }
        maintain_top_up(env, id)?;
        return Ok(r);
    }
    let before = load_ledger(env)?;
    let next = before.top_up(amount)?;
    receive(env, &payer, amount, &before, &next)?;
    store_ledger(env, &next)?;
    let r = ReserveTopUp {
        id: id.clone(),
        schema_version: 2,
        payer: payer.clone(),
        token,
        amount,
        paid_at: env.ledger().timestamp(),
    };
    env.storage().persistent().set(&Key::TopUp(id.clone()), &r);
    maintain_top_up(env, id.clone())?;
    ReserveToppedUp {
        id,
        payer,
        amount,
        paid_at: r.paid_at,
        controlled_cash: next.snapshot().controlled_cash,
        pool_cash: next.snapshot().pool_cash,
    }
    .publish(env);
    Ok(r)
}
pub fn get_top_up(env: &Env, id: BytesN<32>) -> Result<ReserveTopUp, Error> {
    env.storage()
        .persistent()
        .get(&Key::TopUp(id))
        .ok_or(Error::TopUpNotFound)
}
pub fn maintain_top_up(env: &Env, id: BytesN<32>) -> Result<(), Error> {
    get_top_up(env, id.clone())?;
    let ttl = env.storage().max_ttl();
    env.storage()
        .persistent()
        .extend_ttl(&Key::TopUp(id), ttl / 2, ttl);
    extend_instance(env);
    Ok(())
}
pub(crate) fn load_ledger(env: &Env) -> Result<Ledger, Error> {
    Ledger::from_snapshot(accounting(env)?)
}
pub(crate) fn store_ledger(env: &Env, l: &Ledger) -> Result<(), Error> {
    l.reconcile()?;
    vault(env)?.commit(&l.snapshot());
    extend_instance(env);
    Ok(())
}
pub(crate) fn receive(
    env: &Env,
    payer: &Address,
    amount: i128,
    before: &Ledger,
    next: &Ledger,
) -> Result<(), Error> {
    vault(env)?.receive(payer, &amount, &before.snapshot(), &next.snapshot());
    Ok(())
}
pub(crate) fn require_backing(env: &Env, l: &Ledger) -> Result<(), Error> {
    let s = custody(env)?;
    if s.accounting != l.snapshot() {
        return Err(Error::AccountingInvariant);
    }
    if s.backing_shortfall > 0 {
        return Err(Error::InsufficientBacking);
    }
    Ok(())
}
pub(crate) fn send_reserved_refund(
    env: &Env,
    to: &Address,
    amount: i128,
    before: &Ledger,
    next: &Ledger,
) -> Result<(), Error> {
    vault(env)?.send(to, &amount, &true, &before.snapshot(), &next.snapshot());
    Ok(())
}
pub(crate) fn send_payout(
    env: &Env,
    to: &Address,
    amount: i128,
    before: &Ledger,
    next: &Ledger,
) -> Result<(), Error> {
    vault(env)?.send(to, &amount, &false, &before.snapshot(), &next.snapshot());
    Ok(())
}
fn extend_instance(env: &Env) {
    let ttl = env.storage().max_ttl();
    env.storage().instance().extend_ttl(ttl / 2, ttl);
}
