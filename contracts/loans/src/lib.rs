#![no_std]
//! Immutable core-authorized loan records, interest and deterministic allocation.
//! This contract holds no tokens and never calls the core or reserve.
use soroban_sdk::{
    contract, contractimpl, contracttype, Address, BytesN, Env, IntoVal, TryFromVal, Val, Vec,
};
#[path = "../../rosca/src/compact.rs"]
mod compact;
#[path = "../../rosca/src/error.rs"]
mod error;
pub use error::Error;
#[path = "../../rosca/src/events.rs"]
mod events;
#[path = "../../rosca/src/loan_types.rs"]
mod types;
pub use types::*;
const PERIOD: u64 = 30 * 86_400;
const MAX_WORK: u32 = 24;
#[contracttype]
#[derive(Clone)]
enum Key {
    Core,
    Count,
    Loan(BytesN<32>),
    Interest(BytesN<32>, u64),
    Receipt(BytesN<32>),
    Member(BytesN<32>),
    MemberDebt(Address),
}
#[contract]
pub struct LoanManager;
#[contractimpl]
impl LoanManager {
    pub fn __constructor(env: Env, core: Address) -> Result<(), soroban_sdk::Error> {
        if core.to_string().to_bytes().get(0) != Some(b'C')
            || core == env.current_contract_address()
        {
            return Err(Error::InvalidRoleConfiguration.into());
        }
        env.storage().instance().set(&Key::Core, &core);
        env.storage().instance().set(&Key::Count, &0u32);
        extend_instance(&env);
        Ok(())
    }
    pub fn binding(env: Env) -> Address {
        binding(&env)
    }
    pub fn count(env: Env) -> u32 {
        env.storage().instance().get(&Key::Count).unwrap()
    }
    // Reads return an option for absent records. Host/archive failures propagate;
    // they must never be interpreted as a fresh financial identity.
    pub fn read(env: Env, kind: u32, key: Val, index: u64) -> Result<Val, soroban_sdk::Error> {
        let result: Result<Val, Error> = (|| match kind {
            0 => Ok(get(
                &env,
                BytesN::try_from_val(&env, &key).map_err(|_| Error::InvalidRequest)?,
            )
            .into_val(&env)),
            1 => Ok(interest(
                &env,
                BytesN::try_from_val(&env, &key).map_err(|_| Error::InvalidRequest)?,
                index,
            )
            .into_val(&env)),
            2 => Ok(receipt(
                &env,
                BytesN::try_from_val(&env, &key).map_err(|_| Error::InvalidRequest)?,
            )
            .into_val(&env)),
            3 => {
                let member =
                    Address::try_from_val(&env, &key).map_err(|_| Error::InvalidRequest)?;
                let count: u32 = env
                    .storage()
                    .persistent()
                    .get(&Key::MemberDebt(member))
                    .unwrap_or(0);
                Ok((count > 0).into_val(&env))
            }
            4 => {
                let id = BytesN::try_from_val(&env, &key).map_err(|_| Error::InvalidRequest)?;
                Ok(get(&env, id)
                    .map_or(false, |loan| loan.principal > 0 || loan.interest_owed > 0)
                    .into_val(&env))
            }
            _ => Err(Error::InvalidRequest),
        })();
        result.map_err(Into::into)
    }
    pub fn process(
        env: Env,
        id: BytesN<32>,
        member: Address,
        default_at: u64,
        principal: i128,
        limit: u32,
    ) -> Result<Val, soroban_sdk::Error> {
        binding(&env).require_auth();
        catch_up(&env, id, member, default_at, principal, limit)
            .map(|l| l.into_val(&env))
            .map_err(Into::into)
    }
    pub fn repay(env: Env, request: Val) -> Result<Val, soroban_sdk::Error> {
        binding(&env).require_auth();
        let result: Result<Val, Error> = (|| {
            let request = LoanPaymentRequest::try_from_val(&env, &request)
                .map_err(|_| Error::InvalidRequest)?;
            allocate(&env, request).map(|plan| plan.into_val(&env))
        })();
        result.map_err(Into::into)
    }
    pub fn maintain(
        env: Env,
        kind: u32,
        id: BytesN<32>,
        period: u64,
    ) -> Result<(), soroban_sdk::Error> {
        let result: Result<(), Error> = (|| {
            match kind {
                0 => {
                    get(&env, id.clone()).ok_or(Error::LoanNotFound)?;
                    extend(&env, &Key::Loan(id.clone()));
                    extend(&env, &Key::Member(id.clone()));
                    extend(&env, &Key::MemberDebt(loan_member(&env, id)));
                }
                1 => {
                    interest(&env, id.clone(), period).ok_or(Error::LoanNotFound)?;
                    extend(&env, &Key::Interest(id, period));
                }
                2 => {
                    receipt(&env, id.clone()).ok_or(Error::PaymentNotFound)?;
                    extend(&env, &Key::Receipt(id));
                }
                _ => return Err(Error::InvalidRequest),
            }
            extend_instance(&env);
            Ok(())
        })();
        result.map_err(Into::into)
    }
}
fn binding(env: &Env) -> Address {
    env.storage().instance().get(&Key::Core).unwrap()
}
fn loan_member(env: &Env, id: BytesN<32>) -> Address {
    env.storage().persistent().get(&Key::Member(id)).unwrap()
}
fn get(env: &Env, id: BytesN<32>) -> Option<Loan> {
    env.storage().persistent().get(&Key::Loan(id))
}
fn interest(env: &Env, id: BytesN<32>, period: u64) -> Option<InterestCharge> {
    env.storage().persistent().get(&Key::Interest(id, period))
}
fn receipt(env: &Env, id: BytesN<32>) -> Option<LoanRepayment> {
    env.storage().persistent().get(&Key::Receipt(id))
}
fn put<T: IntoVal<Env, Val>>(env: &Env, key: &Key, value: &T) {
    env.storage().persistent().set(key, value);
    extend(env, key);
    extend_instance(env);
}
fn extend(env: &Env, key: &Key) {
    let ttl = env.storage().max_ttl();
    env.storage().persistent().extend_ttl(key, ttl / 2, ttl);
}
fn extend_instance(env: &Env) {
    let ttl = env.storage().max_ttl();
    env.storage().instance().extend_ttl(ttl / 2, ttl);
}
fn add(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_add(b).ok_or(Error::ArithmeticOverflow)
}
pub struct LoanInterestAccrued {
    pub enrollment_id: BytesN<32>,
    pub from_period: u64,
    pub through_period: u64,
    pub principal_base: i128,
    pub amount: i128,
}
impl LoanInterestAccrued {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "loan_interest_accrued",
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.enrollment_id, env)
            ],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.from_period, env),
                soroban_sdk::IntoVal::into_val(&self.through_period, env),
                soroban_sdk::IntoVal::into_val(&self.principal_base, env),
                soroban_sdk::IntoVal::into_val(&self.amount, env)
            ],
        );
    }
}

pub struct LoanRepaid {
    pub enrollment_id: BytesN<32>,
    pub receipt: soroban_sdk::Val,
    pub remaining_principal: i128,
}
impl LoanRepaid {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "loan_repaid",
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.enrollment_id, env)
            ],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.receipt, env),
                soroban_sdk::IntoVal::into_val(&self.remaining_principal, env)
            ],
        );
    }
}

fn periods_started(now: u64, start: u64) -> u64 {
    if now <= start {
        0
    } else {
        (now - start) / PERIOD + 1
    }
}
fn catch_up(
    env: &Env,
    id: BytesN<32>,
    member: Address,
    default_at: u64,
    principal: i128,
    limit: u32,
) -> Result<Loan, Error> {
    if limit == 0 || limit > MAX_WORK {
        return Err(Error::InvalidBatch);
    }
    if principal < 0 || env.ledger().timestamp() <= default_at {
        return Err(Error::DefaultNotDue);
    }
    let mut l = match get(env, id.clone()) {
        Some(value) => {
            if value.default_at != default_at
                || value.initial_principal != principal
                || loan_member(env, id.clone()) != member
            {
                return Err(Error::AccountingInvariant);
            }
            value
        }
        None => {
            put(env, &Key::Member(id.clone()), &member);
            let count: u32 = env
                .storage()
                .instance()
                .get(&Key::Count)
                .ok_or(Error::NotInitialized)?;
            env.storage().instance().set(
                &Key::Count,
                &count.checked_add(1).ok_or(Error::ArithmeticOverflow)?,
            );
            Loan {
                enrollment_id: id.clone(),
                default_at,
                initial_principal: principal,
                principal,
                periods: 0,
                interest_carry: 0,
                interest_owed: 0,
                interest_cursor: 1,
                principal_paid: 0,
                charges_paid: 0,
            }
        }
    };
    let started = periods_started(env.ledger().timestamp(), l.default_at);
    let end = started.min(
        l.periods
            .checked_add(u64::from(limit))
            .ok_or(Error::ArithmeticOverflow)?,
    );
    let from = l.periods + 1;
    let mut total = 0i128;
    for n in l.periods..end {
        let numerator = l
            .principal
            .checked_mul(4)
            .and_then(|v| v.checked_add(l.interest_carry))
            .ok_or(Error::ArithmeticOverflow)?;
        let amount = numerator / 100;
        l.interest_carry = numerator % 100;
        let due_at = l
            .default_at
            .checked_add(n.checked_mul(PERIOD).ok_or(Error::ArithmeticOverflow)?)
            .ok_or(Error::ArithmeticOverflow)?;
        put(
            env,
            &Key::Interest(id.clone(), n + 1),
            &InterestCharge {
                period: n + 1,
                due_at,
                base: l.principal,
                amount,
                paid: 0,
            },
        );
        l.interest_owed = add(l.interest_owed, amount)?;
        total = add(total, amount)?;
        l.periods = n + 1;
    }
    if from <= l.periods {
        LoanInterestAccrued {
            enrollment_id: id,
            from_period: from,
            through_period: l.periods,
            principal_base: l.principal,
            amount: total,
        }
        .publish(env);
    }
    // Persist bounded cursor cleanup even when a large repayment would need
    // more historical zero/settled entries than one invocation can inspect.
    for _ in 0..limit {
        if l.interest_cursor > l.periods {
            break;
        }
        let charge =
            interest(env, l.enrollment_id.clone(), l.interest_cursor).ok_or(Error::LoanNotFound)?;
        if charge.amount > charge.paid {
            break;
        }
        l.interest_cursor += 1;
    }
    save(env, &l)?;
    Ok(l)
}

fn save(env: &Env, l: &Loan) -> Result<(), Error> {
    let was = get(env, l.enrollment_id.clone())
        .map_or(false, |old| old.principal > 0 || old.interest_owed > 0);
    let is = l.principal > 0 || l.interest_owed > 0;
    let member = loan_member(env, l.enrollment_id.clone());
    let key = Key::MemberDebt(member);
    let mut count: u32 = env.storage().persistent().get(&key).unwrap_or(0);
    if !was && is {
        count = count.checked_add(1).ok_or(Error::ArithmeticOverflow)?;
    } else if was && !is {
        count = count.checked_sub(1).ok_or(Error::AccountingInvariant)?;
    }
    put(env, &key, &count);
    put(env, &Key::Loan(l.enrollment_id.clone()), l);
    Ok(())
}

// Preserve the principal-first rule and oldest economic due order across
// service fees, penalties, daily fees and incurred interest, with stable ties.
fn allocate(env: &Env, mut request: LoanPaymentRequest) -> Result<LoanPlan, Error> {
    if receipt(env, request.id.clone()).is_some() {
        return Err(Error::PaymentConflict);
    }
    if request.amount <= 0 {
        return Err(Error::InvalidAmount);
    }
    if loan_member(env, request.enrollment_id.clone()) != request.member {
        return Err(Error::AccountingInvariant);
    }
    let mut l = get(env, request.enrollment_id.clone()).ok_or(Error::LoanNotFound)?;
    if l.periods != periods_started(env.ledger().timestamp(), l.default_at) {
        return Err(Error::LoanCatchUpRequired);
    }
    let mut previous = 0;
    for due in request.dues.iter() {
        if due.period <= previous || due.principal < 0 || due.service_fee < 0 {
            return Err(Error::AccountingInvariant);
        }
        previous = due.period;
    }
    let mut previous = None;
    for charge in request.charges.iter() {
        if previous.map_or(false, |index| charge.index <= index)
            || charge.remaining < 0
            || !(1..=2).contains(&charge.kind)
        {
            return Err(Error::AccountingInvariant);
        }
        previous = Some(charge.index);
    }
    let mut value = LoanRepayment {
        id: request.id.clone(),
        enrollment_id: request.enrollment_id.clone(),
        amount: request.amount,
        principal: request.amount.min(l.principal),
        service_fees: 0,
        penalties: 0,
        daily_fees: 0,
        interest: 0,
        paid_at: env.ledger().timestamp(),
    };
    let mut plan = LoanPlan {
        receipt: value.clone(),
        principal: Vec::new(env),
        service_fees: Vec::new(env),
        charges: Vec::new(env),
    };
    let mut left = value.principal;
    for due in request.dues.iter() {
        if left == 0 {
            break;
        }
        let take = left.min(due.principal);
        if take > 0 {
            plan.principal.push_back(LoanPart {
                index: due.period,
                amount: take,
            });
        }
        left -= take;
    }
    if left != 0 {
        return Err(Error::AccountingInvariant);
    }
    l.principal -= value.principal;
    l.principal_paid = add(l.principal_paid, value.principal)?;
    let mut remaining = request.amount - value.principal;
    let mut work = 0u32;
    while remaining > 0 {
        if work >= MAX_WORK + 48 {
            return Err(Error::LoanRepaymentBatchRequired);
        }
        work += 1;
        let mut selected: Option<(u64, u32, u32, u32, u64)> = None;
        for (index, due) in request.dues.iter().enumerate() {
            if due.service_fee > 0 {
                select(&mut selected, (due.due_at, 0, 0, 0, index as u64));
            }
        }
        // Preserve economic due time, category, episode and ordinal ties exactly.
        for (index, charge) in request.charges.iter().enumerate() {
            if charge.remaining > 0 {
                select(
                    &mut selected,
                    (
                        charge.due_at,
                        charge.kind,
                        charge.episode,
                        charge.ordinal,
                        index as u64,
                    ),
                );
            }
        }
        while l.interest_cursor <= l.periods {
            let charge = interest(env, request.enrollment_id.clone(), l.interest_cursor)
                .ok_or(Error::LoanNotFound)?;
            if charge.amount > charge.paid {
                select(&mut selected, (charge.due_at, 3, 0, 0, l.interest_cursor));
                break;
            }
            if work >= MAX_WORK + 48 {
                return Err(Error::LoanRepaymentBatchRequired);
            }
            work += 1;
            l.interest_cursor += 1;
        }
        let (_, kind, _, _, index) = selected.ok_or(Error::InvalidAmount)?;
        let take = match kind {
            0 => {
                let i = u32::try_from(index).map_err(|_| Error::ArithmeticOverflow)?;
                let mut due = request.dues.get(i).ok_or(Error::AccountingInvariant)?;
                let take = remaining.min(due.service_fee);
                due.service_fee -= take;
                value.service_fees = add(value.service_fees, take)?;
                plan.service_fees.push_back(LoanPart {
                    index: due.period,
                    amount: take,
                });
                request.dues.set(i, due);
                take
            }
            1 | 2 => {
                let i = u32::try_from(index).map_err(|_| Error::ArithmeticOverflow)?;
                let mut charge = request.charges.get(i).ok_or(Error::AccountingInvariant)?;
                let take = remaining.min(charge.remaining);
                charge.remaining -= take;
                if kind == 1 {
                    value.penalties = add(value.penalties, take)?;
                } else {
                    value.daily_fees = add(value.daily_fees, take)?;
                }
                plan.charges.push_back(LoanPart {
                    index: charge.index,
                    amount: take,
                });
                request.charges.set(i, charge);
                take
            }
            3 => {
                let mut charge = interest(env, request.enrollment_id.clone(), index)
                    .ok_or(Error::LoanNotFound)?;
                let take = remaining.min(charge.amount - charge.paid);
                charge.paid = add(charge.paid, take)?;
                put(
                    env,
                    &Key::Interest(request.enrollment_id.clone(), index),
                    &charge,
                );
                l.interest_owed -= take;
                value.interest = add(value.interest, take)?;
                take
            }
            _ => return Err(Error::AccountingInvariant),
        };
        remaining -= take;
    }
    l.charges_paid = add(l.charges_paid, request.amount - value.principal)?;
    save(env, &l)?;
    put(env, &Key::Receipt(value.id.clone()), &value);
    LoanRepaid {
        enrollment_id: request.enrollment_id,
        receipt: value.clone().into_val(env),
        remaining_principal: l.principal,
    }
    .publish(env);
    plan.receipt = value;
    Ok(plan)
}
fn select(selected: &mut Option<(u64, u32, u32, u32, u64)>, candidate: (u64, u32, u32, u32, u64)) {
    if selected.map_or(true, |previous| candidate < previous) {
        *selected = Some(candidate);
    }
}
