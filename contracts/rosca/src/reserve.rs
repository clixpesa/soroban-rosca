//! Shared stored accounting and verified USDC transfers.
//! Member callers supply installment identity and lifecycle checks; this module
//! also retains persistent operator reserve-deposit receipts. Its outgoing helper
//! can consume only an exactly matched reserved-refund accounting transition;
//! enrollment callers must establish refund eligibility and the fixed recipient.

use soroban_sdk::{
    contractevent, contracttype, token::TokenClient, Address, BytesN, Env, MuxedAddress,
};

use crate::{
    accounting::{AccountingSnapshot, Ledger},
    asset, circle, Error,
};

pub const RESERVE_SCHEMA_VERSION: u32 = 1;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReserveTopUp {
    pub id: BytesN<32>,
    pub schema_version: u32,
    pub payer: Address,
    pub token: Address,
    pub amount: i128,
    pub paid_at: u64,
}

/// Unallocated tokens are outside the ledger, not withdrawable protocol income.
/// A shortfall is visible here even when mutating operations fail closed.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustodyStatus {
    pub accounting: AccountingSnapshot,
    pub actual_token_balance: i128,
    pub unallocated_cash: i128,
    pub backing_shortfall: i128,
}

#[contracttype]
#[derive(Clone)]
enum StorageKey {
    ReserveAccounting,
    ReserveTopUp(BytesN<32>),
}

#[contractevent]
pub struct ReserveToppedUp {
    #[topic]
    pub id: BytesN<32>,
    #[topic]
    pub payer: Address,
    pub token: Address,
    pub amount: i128,
    pub paid_at: u64,
    pub controlled_cash: i128,
    pub pool_cash: i128,
}

/// Constructor only. Prefunded tokens are not silently credited to the pool.
pub fn initialize(env: &Env) -> Result<(), Error> {
    if env.storage().instance().has(&StorageKey::ReserveAccounting) {
        return Err(Error::AlreadyInitialized);
    }
    if circle::operator(env)? == env.current_contract_address() {
        return Err(Error::InvalidOperator);
    }
    env.storage().instance().set(
        &StorageKey::ReserveAccounting,
        &Ledger::default().snapshot(),
    );
    extend_instance(env);
    Ok(())
}

pub fn accounting(env: &Env) -> Result<AccountingSnapshot, Error> {
    Ok(load_ledger(env)?.snapshot())
}

pub fn custody(env: &Env) -> Result<CustodyStatus, Error> {
    let accounting = accounting(env)?;
    let config = asset::get(env)?;
    let actual_token_balance =
        TokenClient::new(env, &config.token).balance(&env.current_contract_address());
    if actual_token_balance < 0 {
        return Err(Error::AccountingInvariant);
    }
    let (unallocated_cash, backing_shortfall) =
        if actual_token_balance >= accounting.controlled_cash {
            (actual_token_balance - accounting.controlled_cash, 0)
        } else {
            (0, accounting.controlled_cash - actual_token_balance)
        };
    Ok(CustodyStatus {
        accounting,
        actual_token_balance,
        unallocated_cash,
        backing_shortfall,
    })
}

/// Move the current operator's own USDC into the reserve once per opaque ID.
/// Every invocation requires authorization, including an identical retry.
pub fn top_up(env: &Env, id: BytesN<32>, amount: i128) -> Result<ReserveTopUp, Error> {
    let payer = circle::operator(env)?;
    payer.require_auth();
    let config = asset::get(env)?;
    let key = StorageKey::ReserveTopUp(id.clone());

    // Persistent identities survive archival; restoration must precede access.
    // A retry returns the historical receipt even if today's backing changed.
    if let Some(existing) = env.storage().persistent().get::<_, ReserveTopUp>(&key) {
        if existing.amount != amount || existing.payer != payer || existing.token != config.token {
            return Err(Error::TopUpConflict);
        }
        extend_receipt(env, &key);
        return Ok(existing);
    }

    let ledger = load_ledger(env)?;
    // Positivity, accounting equality, and amount overflow are checked before
    // the token transfer. The arithmetic kernel does not itself prove receipt.
    let next = ledger.top_up(amount)?.snapshot();
    let recipient = env.current_contract_address();
    let token = TokenClient::new(env, &config.token);
    let before = token.balance(&recipient);
    if before < ledger.snapshot().controlled_cash {
        return Err(Error::InsufficientBacking);
    }
    let expected = before
        .checked_add(amount)
        .ok_or(Error::ArithmeticOverflow)?;

    token.transfer(&payer, &recipient, &amount);
    if token.balance(&recipient) != expected {
        return Err(Error::TokenBalanceMismatch);
    }
    // Any error in this invocation rolls back the transfer and its state.
    // Exact receipt and prior backing imply actual cash >= next controlled cash.
    let receipt = ReserveTopUp {
        id: id.clone(),
        schema_version: RESERVE_SCHEMA_VERSION,
        payer: payer.clone(),
        token: config.token.clone(),
        amount,
        paid_at: env.ledger().timestamp(),
    };
    env.storage()
        .instance()
        .set(&StorageKey::ReserveAccounting, &next);
    env.storage().persistent().set(&key, &receipt);
    extend_receipt(env, &key);
    ReserveToppedUp {
        id,
        payer,
        token: config.token,
        amount,
        paid_at: receipt.paid_at,
        controlled_cash: next.controlled_cash,
        pool_cash: next.pool_cash,
    }
    .publish(env);
    Ok(receipt)
}

/// Read-only; fetching a receipt does not extend its TTL.
pub fn get_top_up(env: &Env, id: BytesN<32>) -> Result<ReserveTopUp, Error> {
    env.storage()
        .persistent()
        .get(&StorageKey::ReserveTopUp(id))
        .ok_or(Error::TopUpNotFound)
}

/// Bounded, permissionless maintenance cannot change any balances or receipt.
pub fn maintain_top_up(env: &Env, id: BytesN<32>) -> Result<(), Error> {
    let key = StorageKey::ReserveTopUp(id);
    if !env.storage().persistent().has(&key) {
        return Err(Error::TopUpNotFound);
    }
    extend_receipt(env, &key);
    Ok(())
}

pub(crate) fn load_ledger(env: &Env) -> Result<Ledger, Error> {
    let balances = env
        .storage()
        .instance()
        .get(&StorageKey::ReserveAccounting)
        .ok_or(Error::NotInitialized)?;
    Ledger::from_snapshot(balances)
}

/// Store only reconciled contract-owned accounting, without implicitly creating
/// an absent ledger. The caller must establish the matching token movement or
/// purely internal cash reclassification before storing this replacement.
pub(crate) fn store_ledger(env: &Env, ledger: &Ledger) -> Result<(), Error> {
    ledger.reconcile()?;
    if !env.storage().instance().has(&StorageKey::ReserveAccounting) {
        return Err(Error::NotInitialized);
    }
    env.storage()
        .instance()
        .set(&StorageKey::ReserveAccounting, &ledger.snapshot());
    extend_instance(env);
    Ok(())
}

/// Receive an exact authorized USDC amount for a caller-validated transition.
/// This proves backing and receipt but does not store the replacement ledger;
/// the caller must persist matching accounting and installment identity in the
/// same atomic invocation. Neither snapshot comes from public invocation args.
pub(crate) fn receive(
    env: &Env,
    payer: &Address,
    amount: i128,
    before_ledger: &Ledger,
    next_ledger: &Ledger,
) -> Result<(), Error> {
    // The member entry point authenticates once in this invocation frame.
    // The nested token transfer authenticates its own frame.
    if amount <= 0 {
        return Err(Error::InvalidAmount);
    }
    let recipient = env.current_contract_address();
    if payer == &recipient {
        return Err(Error::Unauthorized);
    }
    before_ledger.reconcile()?;
    next_ledger.reconcile()?;
    let before = before_ledger.snapshot();
    let next = next_ledger.snapshot();
    if before != load_ledger(env)?.snapshot()
        || next.controlled_cash
            != before
                .controlled_cash
                .checked_add(amount)
                .ok_or(Error::ArithmeticOverflow)?
    {
        return Err(Error::AccountingInvariant);
    }

    let config = asset::get(env)?;
    let token = TokenClient::new(env, &config.token);
    let actual_before = token.balance(&recipient);
    if actual_before < before.controlled_cash {
        return Err(Error::InsufficientBacking);
    }
    let expected = actual_before
        .checked_add(amount)
        .ok_or(Error::ArithmeticOverflow)?;
    token.transfer(payer, &recipient, &amount);
    if token.balance(&recipient) != expected {
        return Err(Error::TokenBalanceMismatch);
    }
    Ok(())
}

/// Establish actual backing before a cash reclassification with no token call.
/// The supplied ledger must be the current contract-owned accounting state.
pub(crate) fn require_backing(env: &Env, ledger: &Ledger) -> Result<(), Error> {
    ledger.reconcile()?;
    let snapshot = ledger.snapshot();
    if snapshot != load_ledger(env)?.snapshot() {
        return Err(Error::AccountingInvariant);
    }
    let config = asset::get(env)?;
    let actual = TokenClient::new(env, &config.token).balance(&env.current_contract_address());
    if actual < snapshot.controlled_cash {
        return Err(Error::InsufficientBacking);
    }
    Ok(())
}

/// Send exactly an already-reserved enrollment refund to its fixed recipient.
///
/// This does not select a recipient, establish refund entitlement, authenticate
/// a public caller, or persist the ledger. The enrollment caller must establish
/// those conditions and consume its unique liability in this atomic invocation.
/// Excess unallocated tokens and every other funded cash bucket stay untouched.
pub(crate) fn send_reserved_refund(
    env: &Env,
    recipient: &Address,
    amount: i128,
    before_ledger: &Ledger,
    next_ledger: &Ledger,
) -> Result<(), Error> {
    if amount <= 0 {
        return Err(Error::InvalidAmount);
    }
    let sender = env.current_contract_address();
    if recipient == &sender {
        return Err(Error::Unauthorized);
    }
    let expected_ledger = before_ledger.settle_reserved_refund(amount)?;
    next_ledger.reconcile()?;
    if next_ledger.snapshot() != expected_ledger.snapshot()
        || before_ledger.snapshot() != load_ledger(env)?.snapshot()
    {
        return Err(Error::AccountingInvariant);
    }

    let config = asset::get(env)?;
    let token = TokenClient::new(env, &config.token);
    let sender_before = token.balance(&sender);
    if sender_before < before_ledger.snapshot().controlled_cash {
        return Err(Error::InsufficientBacking);
    }
    let recipient_before = token.balance(recipient);
    if recipient_before < 0 {
        return Err(Error::AccountingInvariant);
    }
    let sender_after = sender_before
        .checked_sub(amount)
        .ok_or(Error::ArithmeticOverflow)?;
    let recipient_after = recipient_before
        .checked_add(amount)
        .ok_or(Error::ArithmeticOverflow)?;

    // The current contract directly invokes the token, so its own transfer
    // authorization is implicit. No allowance or administrator spending power
    // is introduced, and the token/recipient are not caller-selectable here.
    token.transfer(&sender, &MuxedAddress::from(recipient.clone()), &amount);
    if token.balance(&sender) != sender_after || token.balance(recipient) != recipient_after {
        return Err(Error::TokenBalanceMismatch);
    }
    Ok(())
}

pub(crate) fn send_payout(
    env: &Env,
    recipient: &Address,
    amount: i128,
    before_ledger: &Ledger,
    next_ledger: &Ledger,
) -> Result<(), Error> {
    if amount <= 0 {
        return Err(Error::InvalidAmount);
    }
    let sender = env.current_contract_address();
    if recipient == &sender {
        return Err(Error::Unauthorized);
    }
    let expected_ledger = before_ledger.settle_payout(amount)?;
    next_ledger.reconcile()?;
    if next_ledger.snapshot() != expected_ledger.snapshot()
        || before_ledger.snapshot() != load_ledger(env)?.snapshot()
    {
        return Err(Error::AccountingInvariant);
    }

    let config = asset::get(env)?;
    let token = TokenClient::new(env, &config.token);
    let sender_before = token.balance(&sender);
    if sender_before < before_ledger.snapshot().controlled_cash {
        return Err(Error::InsufficientBacking);
    }
    let recipient_before = token.balance(recipient);
    if recipient_before < 0 {
        return Err(Error::AccountingInvariant);
    }
    let sender_after = sender_before
        .checked_sub(amount)
        .ok_or(Error::ArithmeticOverflow)?;
    let recipient_after = recipient_before
        .checked_add(amount)
        .ok_or(Error::ArithmeticOverflow)?;

    // The current contract directly invokes the token, so its own transfer
    // authorization is implicit. No allowance or administrator spending power
    // is introduced, and the token/recipient are not caller-selectable here.
    token.transfer(&sender, &MuxedAddress::from(recipient.clone()), &amount);
    if token.balance(&sender) != sender_after || token.balance(recipient) != recipient_after {
        return Err(Error::TokenBalanceMismatch);
    }
    Ok(())
}

fn extend_receipt(env: &Env, key: &StorageKey) {
    let target = env.storage().max_ttl();
    env.storage()
        .persistent()
        .extend_ttl(key, target / 2, target);
    extend_instance(env);
}

fn extend_instance(env: &Env) {
    let target = env.storage().max_ttl();
    env.storage().instance().extend_ttl(target / 2, target);
}
