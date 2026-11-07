//! Noncompounding fixed-period interest and original-obligation repayments.
use crate::{arrears, circle, enrollment, formal_default, groups, obligation, reserve, Error};
use soroban_sdk::IntoVal;
use soroban_sdk::{contracttype, Address, BytesN, Env};
const PERIOD: u64 = 30 * 86_400;
const MAX_WORK: u32 = 24;

crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InterestCharge {
    pub period: u64,
    pub due_at: u64,
    pub base: i128,
    pub amount: i128,
    pub paid: i128,
}}
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Loan {
    pub enrollment_id: BytesN<32>,
    pub default_at: u64,
    pub initial_principal: i128,
    pub principal: i128,
    pub periods: u64,
    pub interest_carry: i128,
    pub interest_owed: i128,
    pub interest_cursor: u64,
    pub principal_paid: i128,
    pub charges_paid: i128,
}}
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoanRepayment {
    pub id: BytesN<32>,
    pub enrollment_id: BytesN<32>,
    pub amount: i128,
    pub principal: i128,
    pub service_fees: i128,
    pub penalties: i128,
    pub daily_fees: i128,
    pub interest: i128,
    pub paid_at: u64,
}}
#[contracttype]
#[derive(Clone)]
enum Key {
    Loan(BytesN<32>),
    Interest(BytesN<32>, u64),
    Receipt(BytesN<32>),
    MemberDebt(Address),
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

pub fn get(env: &Env, id: BytesN<32>) -> Result<Loan, Error> {
    env.storage()
        .persistent()
        .get(&Key::Loan(id))
        .ok_or(Error::LoanNotFound)
}
pub fn interest(env: &Env, id: BytesN<32>, period: u64) -> Result<InterestCharge, Error> {
    env.storage()
        .persistent()
        .get(&Key::Interest(id, period))
        .ok_or(Error::LoanNotFound)
}
pub fn receipt(env: &Env, id: BytesN<32>) -> Result<LoanRepayment, Error> {
    env.storage()
        .persistent()
        .get(&Key::Receipt(id))
        .ok_or(Error::PaymentNotFound)
}
pub fn process(env: &Env, id: BytesN<32>, limit: u32) -> Result<Loan, Error> {
    circle::operator(env)?.require_auth();
    catch_up(env, id, limit)
}
fn periods_started(now: u64, start: u64) -> u64 {
    if now <= start {
        0
    } else {
        (now - start) / PERIOD + 1
    }
}
pub(crate) fn catch_up(env: &Env, id: BytesN<32>, limit: u32) -> Result<Loan, Error> {
    if limit == 0 || limit > MAX_WORK {
        return Err(Error::InvalidBatch);
    }
    formal_default::catch_up(env, id.clone())?;
    let d = formal_default::get(env, id.clone())?;
    let mut l = match get(env, id.clone()) {
        Ok(value) => value,
        Err(Error::LoanNotFound) => Loan {
            enrollment_id: id.clone(),
            default_at: d.default_at,
            initial_principal: d.principal,
            principal: d.principal,
            periods: 0,
            interest_carry: 0,
            interest_owed: 0,
            interest_cursor: 1,
            principal_paid: 0,
            charges_paid: 0,
        },
        Err(error) => return Err(error),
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
        groups::put(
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
        let charge = interest(env, l.enrollment_id.clone(), l.interest_cursor)?;
        if charge.amount > charge.paid {
            break;
        }
        l.interest_cursor += 1;
    }
    save(env, &l)?;
    Ok(l)
}

// Repay principal first; then select the oldest economic charge across types.
// A very old loan can be caught up in separate bounded process_loan calls.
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
        extend(env, &Key::Receipt(id));
        return Ok(existing);
    }
    if amount <= 0 {
        return Err(Error::InvalidAmount);
    }
    let mut l = catch_up(env, enrollment_id.clone(), MAX_WORK)?;
    if l.periods != periods_started(env.ledger().timestamp(), l.default_at) {
        return Err(Error::LoanCatchUpRequired);
    }
    let c = circle::get(env, record.request.circle_id.clone())?;
    let mut roster = enrollment::state(env, c.id.clone())?;
    let mut profile = enrollment::profile(env, record.request.member.clone())?;
    let mut a = arrears::get(env, enrollment_id.clone())?;
    let before = reserve::load_ledger(env)?;
    let mut next = before.clone();
    let mut value = LoanRepayment {
        id: id.clone(),
        enrollment_id: enrollment_id.clone(),
        amount,
        principal: amount.min(l.principal),
        service_fees: 0,
        penalties: 0,
        daily_fees: 0,
        interest: 0,
        paid_at: env.ledger().timestamp(),
    };
    let mut left = value.principal;
    for period in 1..=c.slots.len() {
        if left == 0 {
            break;
        }
        let mut o = obligation::get(env, enrollment_id.clone(), period)?;
        let take = left.min(o.remaining_principal()?);
        if take == 0 {
            continue;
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
        left -= take;
    }
    if left != 0 {
        return Err(Error::AccountingInvariant);
    }
    l.principal -= value.principal;
    l.principal_paid = add(l.principal_paid, value.principal)?;
    let mut remaining = amount - value.principal;
    let mut work = 0u32;
    while remaining > 0 {
        // Bound writes per invocation. A rejected oversized allocation receives
        // no cash; callers can use smaller receipts at the same ledger time.
        if work >= MAX_WORK + 48 {
            return Err(Error::LoanRepaymentBatchRequired);
        }
        work += 1;
        let mut selected: Option<(u64, u32, u64)> = None;
        for round in c.calendar.rounds.iter() {
            let o = obligation::get(env, enrollment_id.clone(), round.period)?;
            if o.remaining_fee()? > 0 {
                select(
                    &mut selected,
                    (round.contribution_deadline, 0, u64::from(round.period)),
                );
            }
        }
        if let Some(index) = arrears::oldest_charge(&a)? {
            let charge = a.charges.get(index).ok_or(Error::AccountingInvariant)?;
            let rank = match charge.kind {
                arrears::ChargeKind::Penalty => 1,
                arrears::ChargeKind::DailyFee => 2,
            };
            select(&mut selected, (charge.due_at, rank, u64::from(index)));
        }
        // Skip previously settled/zero interest charges in bounded work.
        while l.interest_cursor <= l.periods {
            let charge = interest(env, enrollment_id.clone(), l.interest_cursor)?;
            if charge.amount > charge.paid {
                select(&mut selected, (charge.due_at, 3, l.interest_cursor));
                break;
            }
            if work >= MAX_WORK + 48 {
                return Err(Error::LoanRepaymentBatchRequired);
            }
            work += 1;
            l.interest_cursor += 1;
        }
        let (_, kind, index) = selected.ok_or(Error::InvalidAmount)?;
        let take = match kind {
            0 => {
                let period = u32::try_from(index).map_err(|_| Error::ArithmeticOverflow)?;
                let mut o = obligation::get(env, enrollment_id.clone(), period)?;
                let take = remaining.min(o.remaining_fee()?);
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
                value.service_fees = add(value.service_fees, take)?;
                obligation::save(env, &o)?;
                take
            }
            1 | 2 => {
                let index = u32::try_from(index).map_err(|_| Error::ArithmeticOverflow)?;
                let mut charge = a.charges.get(index).ok_or(Error::AccountingInvariant)?;
                let take = remaining.min(charge.remaining()?);
                charge.paid = add(charge.paid, take)?;
                a.charges.set(index, charge);
                if kind == 1 {
                    value.penalties = add(value.penalties, take)?;
                } else {
                    value.daily_fees = add(value.daily_fees, take)?;
                }
                next = next.top_up(take)?;
                take
            }
            3 => {
                let mut charge = interest(env, enrollment_id.clone(), index)?;
                let take = remaining.min(charge.amount - charge.paid);
                charge.paid = add(charge.paid, take)?;
                groups::put(env, &Key::Interest(enrollment_id.clone(), index), &charge);
                l.interest_owed -= take;
                value.interest = add(value.interest, take)?;
                next = next.top_up(take)?;
                take
            }
            _ => return Err(Error::AccountingInvariant),
        };
        remaining -= take;
    }
    l.charges_paid = add(l.charges_paid, amount - value.principal)?;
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
    save(env, &l)?;
    groups::put(env, &Key::Receipt(id), &value);
    LoanRepaid {
        enrollment_id,
        receipt: (value.clone()).into_val(env),
        remaining_principal: l.principal,
    }
    .publish(env);
    Ok(value)
}
fn select(selected: &mut Option<(u64, u32, u64)>, candidate: (u64, u32, u64)) {
    if selected.map_or(true, |previous| candidate < previous) {
        *selected = Some(candidate);
    }
}
pub(crate) fn blocked(env: &Env, id: BytesN<32>) -> Result<bool, Error> {
    match get(env, id) {
        Ok(l) => Ok(l.principal > 0 || l.interest_owed > 0),
        Err(Error::LoanNotFound) => Ok(false),
        Err(e) => Err(e),
    }
}
pub(crate) fn member_blocked(env: &Env, member: Address) -> bool {
    env.storage()
        .persistent()
        .get::<_, u32>(&Key::MemberDebt(member))
        .unwrap_or(0)
        > 0
}
fn save(env: &Env, l: &Loan) -> Result<(), Error> {
    let was = get(env, l.enrollment_id.clone())
        .map_or(false, |old| old.principal > 0 || old.interest_owed > 0);
    let is = l.principal > 0 || l.interest_owed > 0;
    let member = enrollment::get(env, l.enrollment_id.clone())?
        .request
        .member;
    let key = Key::MemberDebt(member);
    let mut count: u32 = env.storage().persistent().get(&key).unwrap_or(0);
    if !was && is {
        count = count.checked_add(1).ok_or(Error::ArithmeticOverflow)?;
    } else if was && !is {
        count = count.checked_sub(1).ok_or(Error::AccountingInvariant)?;
    }
    groups::put(env, &key, &count);
    groups::put(env, &Key::Loan(l.enrollment_id.clone()), l);
    Ok(())
}
fn extend(env: &Env, key: &Key) {
    let ttl = env.storage().max_ttl();
    env.storage().persistent().extend_ttl(key, ttl / 2, ttl);
}
pub fn maintain(env: &Env, id: BytesN<32>) -> Result<(), Error> {
    let l = get(env, id.clone())?;
    extend(env, &Key::Loan(id));
    extend(
        env,
        &Key::MemberDebt(enrollment::get(env, l.enrollment_id)?.request.member),
    );
    Ok(())
}
pub fn maintain_interest(env: &Env, id: BytesN<32>, period: u64) -> Result<(), Error> {
    interest(env, id.clone(), period)?;
    extend(env, &Key::Interest(id, period));
    Ok(())
}
pub fn maintain_receipt(env: &Env, id: BytesN<32>) -> Result<(), Error> {
    receipt(env, id.clone())?;
    extend(env, &Key::Receipt(id));
    Ok(())
}
fn add(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_add(b).ok_or(Error::ArithmeticOverflow)
}
