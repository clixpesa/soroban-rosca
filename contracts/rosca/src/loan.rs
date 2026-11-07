//! Core adapter to immutable loan management. Original circle obligations and
//! reserve cash stay in core custody orchestration; interest/state live remotely.
pub use crate::loan_types::{InterestCharge, Loan, LoanRepayment};
use crate::loan_types::{LoanChargeDue, LoanDue, LoanPaymentRequest, LoanPlan};
use crate::{arrears, circle, enrollment, formal_default, groups, obligation, reserve, Error};
use soroban_sdk::{
    contractclient, contracttype, Address, BytesN, Env, IntoVal, TryFromVal, Val, Vec,
};
const MAX_WORK: u32 = 24;
#[contracttype]
#[derive(Clone)]
enum Key {
    Manager,
}
#[contractclient(name = "ManagerClient")]
pub trait ManagerInterface {
    fn binding(env: Env) -> Address;
    fn count(env: Env) -> u32;
    fn read(env: Env, kind: u32, key: Val, index: u64) -> Result<Val, soroban_sdk::Error>;
    fn process(
        env: Env,
        id: BytesN<32>,
        member: Address,
        default_at: u64,
        principal: i128,
        limit: u32,
    ) -> Result<Val, soroban_sdk::Error>;
    fn repay(env: Env, request: Val) -> Result<Val, soroban_sdk::Error>;
    fn maintain(env: Env, kind: u32, id: BytesN<32>, period: u64)
        -> Result<(), soroban_sdk::Error>;
}
pub fn initialize(env: &Env, manager: Address) -> Result<(), Error> {
    if env.storage().instance().has(&Key::Manager) {
        return Err(Error::AlreadyInitialized);
    }
    if manager == env.current_contract_address()
        || manager == reserve::address(env)?
        || manager.to_string().to_bytes().get(0) != Some(b'C')
    {
        return Err(Error::InvalidRoleConfiguration);
    }
    let client = ManagerClient::new(env, &manager);
    if client.binding() != env.current_contract_address() || client.count() != 0 {
        return Err(Error::InvalidRoleConfiguration);
    }
    env.storage().instance().set(&Key::Manager, &manager);
    Ok(())
}
pub fn address(env: &Env) -> Result<Address, Error> {
    env.storage()
        .instance()
        .get(&Key::Manager)
        .ok_or(Error::NotInitialized)
}
fn read<T: TryFromVal<Env, Val>>(env: &Env, kind: u32, key: Val, index: u64) -> Result<T, Error> {
    let value = ManagerClient::new(env, &address(env)?).read(&kind, &key, &index);
    T::try_from_val(env, &value).map_err(|_| Error::AccountingInvariant)
}
pub fn get(env: &Env, id: BytesN<32>) -> Result<Loan, Error> {
    read::<Option<Loan>>(env, 0, id.into_val(env), 0)?.ok_or(Error::LoanNotFound)
}
pub fn interest(env: &Env, id: BytesN<32>, period: u64) -> Result<InterestCharge, Error> {
    read::<Option<InterestCharge>>(env, 1, id.into_val(env), period)?.ok_or(Error::LoanNotFound)
}
pub fn receipt(env: &Env, id: BytesN<32>) -> Result<LoanRepayment, Error> {
    read::<Option<LoanRepayment>>(env, 2, id.into_val(env), 0)?.ok_or(Error::PaymentNotFound)
}
pub fn process(env: &Env, id: BytesN<32>, limit: u32) -> Result<Val, Error> {
    circle::operator(env)?.require_auth();
    catch_up(env, id, limit)
}
pub(crate) fn catch_up(env: &Env, id: BytesN<32>, limit: u32) -> Result<Val, Error> {
    if limit == 0 || limit > MAX_WORK {
        return Err(Error::InvalidBatch);
    }
    formal_default::catch_up(env, id.clone())?;
    let d = formal_default::get(env, id.clone())?;
    let member = enrollment::get(env, id.clone())?.request.member;
    let value = ManagerClient::new(env, &address(env)?).process(
        &id,
        &member,
        &d.default_at,
        &d.principal,
        &limit,
    );
    Ok(value)
}

// Manager allocation and core writes are nested in one atomic invocation. A
// failed USDC transfer rolls back manager interest/balances/receipts as well.
pub fn repay(
    env: &Env,
    id: BytesN<32>,
    enrollment_id: BytesN<32>,
    amount: i128,
) -> Result<LoanRepayment, Error> {
    let mut record = enrollment::get(env, enrollment_id.clone())?;
    record.request.member.require_auth();
    if let Ok(existing) = receipt(env, id.clone()) {
        if existing.enrollment_id != enrollment_id || existing.amount != amount {
            return Err(Error::PaymentConflict);
        }
        maintain_receipt(env, id)?;
        return Ok(existing);
    }
    if amount <= 0 {
        return Err(Error::InvalidAmount);
    }
    catch_up(env, enrollment_id.clone(), MAX_WORK)?;
    let c = circle::get(env, record.request.circle_id.clone())?;
    let mut roster = enrollment::state(env, c.id.clone())?;
    let mut profile = enrollment::profile(env, record.request.member.clone())?;
    let mut a = arrears::get(env, enrollment_id.clone())?;
    let before = reserve::load_ledger(env)?;
    let mut next = before.clone();
    let mut dues = Vec::new(env);
    for round in c.calendar.rounds.iter() {
        let o = obligation::get(env, enrollment_id.clone(), round.period)?;
        dues.push_back(LoanDue {
            period: round.period,
            due_at: round.contribution_deadline,
            principal: o.remaining_principal()?,
            service_fee: o.remaining_fee()?,
        });
    }
    let mut charges = Vec::new(env);
    for (index, charge) in a.charges.iter().enumerate() {
        if charge.remaining()? > 0 {
            charges.push_back(LoanChargeDue {
                index: u32::try_from(index).map_err(|_| Error::ArithmeticOverflow)?,
                kind: match charge.kind {
                    arrears::ChargeKind::Penalty => 1,
                    arrears::ChargeKind::DailyFee => 2,
                },
                episode: charge.episode,
                ordinal: charge.ordinal,
                due_at: charge.due_at,
                remaining: charge.remaining()?,
            });
        }
    }
    let request = LoanPaymentRequest {
        id,
        enrollment_id: enrollment_id.clone(),
        member: record.request.member.clone(),
        amount,
        dues,
        charges,
    };
    let plan = ManagerClient::new(env, &address(env)?).repay(&request.into_val(env));
    let plan = LoanPlan::try_from_val(env, &plan).map_err(|_| Error::AccountingInvariant)?;
    let value = plan.receipt;
    for part in plan.principal.iter() {
        let period = part.index;
        let mut o = obligation::get(env, enrollment_id.clone(), period)?;
        let take = part.amount;
        if take <= 0 || take > o.remaining_principal()? {
            return Err(Error::AccountingInvariant);
        }
        let recovery = take.min(o.principal_covered - o.principal_recovered);
        if recovery > 0 {
            next = next.recover_advance(recovery)?;
            o.principal_recovered = add(o.principal_recovered, recovery)?;
        }
        if take > recovery {
            next = next.receive_components(take - recovery, 0, false)?;
            groups::payment_received(env, c.id.clone(), period, take - recovery)?;
        }
        o.principal_paid = add(o.principal_paid, take)?;
        o.actual_cash_paid = add(o.actual_cash_paid, take)?;
        record.actual_member_paid = add(record.actual_member_paid, take)?;
        roster.member_paid_cash = add(roster.member_paid_cash, take)?;
        roster.payout_cash = add(roster.payout_cash, take)?;
        obligation::save(env, &o)?;
    }
    for part in plan.service_fees.iter() {
        let mut o = obligation::get(env, enrollment_id.clone(), part.index)?;
        let take = part.amount;
        if take <= 0 || take > o.remaining_fee()? {
            return Err(Error::AccountingInvariant);
        }
        let posted = take.min(o.fee_recorded);
        if posted > 0 {
            next = next.collect_fee_receivable(posted)?;
            o.fee_recorded -= posted;
        }
        if take > posted {
            next = next.receive_components(0, take - posted, false)?;
        }
        o.service_fee_paid = add(o.service_fee_paid, take)?;
        o.actual_cash_paid = add(o.actual_cash_paid, take)?;
        record.actual_member_paid = add(record.actual_member_paid, take)?;
        roster.member_paid_cash = add(roster.member_paid_cash, take)?;
        roster.fees_collected = add(roster.fees_collected, take)?;
        obligation::save(env, &o)?;
    }
    for part in plan.charges.iter() {
        let mut charge = a
            .charges
            .get(part.index)
            .ok_or(Error::AccountingInvariant)?;
        if part.amount <= 0 || part.amount > charge.remaining()? {
            return Err(Error::AccountingInvariant);
        }
        charge.paid = add(charge.paid, part.amount)?;
        a.charges.set(part.index, charge);
    }
    let pool_charges = add(add(value.penalties, value.daily_fees)?, value.interest)?;
    if pool_charges > 0 {
        next = next.top_up(pool_charges)?;
    }
    for round in c.calendar.rounds.iter() {
        let mut o = obligation::get(env, enrollment_id.clone(), round.period)?;
        if o.remaining()? == 0 && !o.deadline_cleared {
            enrollment::remove_due(&mut profile, round.contribution_deadline)?;
            o.deadline_cleared = true;
            obligation::save(env, &o)?;
        }
    }
    reserve::receive(env, &record.request.member, amount, &before, &next)?;
    reserve::store_ledger(env, &next)?;
    enrollment::save_record(env, &record)?;
    enrollment::save_state(env, &roster)?;
    enrollment::save_profile(env, &profile)?;
    arrears::save(env, &a)?;
    Ok(value)
}
pub(crate) fn blocked(env: &Env, id: BytesN<32>) -> Result<bool, Error> {
    read(env, 4, id.into_val(env), 0)
}
// Forward canonical manager records without repacking them in the core WASM.
pub fn record_value(env: &Env, kind: u32, id: BytesN<32>, period: u64) -> Result<Val, Error> {
    let value = ManagerClient::new(env, &address(env)?).read(&kind, &id.into_val(env), &period);
    if value.is_void() {
        return Err(if kind == 2 {
            Error::PaymentNotFound
        } else {
            Error::LoanNotFound
        });
    }
    Ok(value)
}
pub(crate) fn member_blocked(env: &Env, member: Address) -> bool {
    read(env, 3, member.into_val(env), 0).unwrap()
}
pub fn maintain(env: &Env, id: BytesN<32>) -> Result<(), Error> {
    ManagerClient::new(env, &address(env)?).maintain(&0, &id, &0);
    Ok(())
}
pub fn maintain_interest(env: &Env, id: BytesN<32>, period: u64) -> Result<(), Error> {
    ManagerClient::new(env, &address(env)?).maintain(&1, &id, &period);
    Ok(())
}
pub fn maintain_receipt(env: &Env, id: BytesN<32>) -> Result<(), Error> {
    ManagerClient::new(env, &address(env)?).maintain(&2, &id, &0);
    Ok(())
}
fn add(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_add(b).ok_or(Error::ArithmeticOverflow)
}
