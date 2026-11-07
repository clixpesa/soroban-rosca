//! Immutable scheduled day-90 snapshots, fee waiver and pre-payout replacement.
//!
//! No token transfer happens here. Positive refund claims remain liabilities for
//! complete funding-group assignment; loan repayments use the original period
//! components rather than adding coverage to borrower principal a second time.

use soroban_sdk::{contracttype, BytesN, Env};

use crate::{
    access, arrears,
    arrears::{ArrearsState, ChargeKind},
    circle, enrollment, obligation, payout, reserve, Error,
};

crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DefaultRecord {
    pub enrollment_id: BytesN<32>,
    pub circle_id: BytesN<32>,
    pub slot: u32,
    pub default_at: u64,
    pub processed_at: u64,
    pub pre_payout: bool,
    // Only post-payout default recognizes remaining contribution debt.
    pub principal: i128,
    // Pool replacement removes this principal from member debt, not funding.
    pub replaced_principal: i128,
    pub actual_cash_credit: i128,
    pub refund_amount: i128,
    pub retained_service_fees: i128,
    pub retained_penalties: i128,
    pub retained_daily_fees: i128,
    pub waived_service_fees: i128,
    pub service_fee_offsets: i128,
    pub penalty_offsets: i128,
    pub daily_fee_offsets: i128,
    pub reclassified_advances: i128,
}}

#[contracttype]
#[derive(Clone)]
enum StorageKey {
    FormalDefault(BytesN<32>),
    DefaultCount,
    DefaultAt(u32),
}

pub struct FormalDefaultRecorded {
    pub enrollment_id: BytesN<32>,

    pub circle_id: BytesN<32>,
    pub default_at: u64,
    pub pre_payout: bool,
    pub principal: i128,
    pub refund_amount: i128,
    pub waived_service_fees: i128,
}
impl FormalDefaultRecorded {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "formal_default_recorded",
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.enrollment_id, env),
                soroban_sdk::IntoVal::into_val(&self.circle_id, env)
            ],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.default_at, env),
                soroban_sdk::IntoVal::into_val(&self.pre_payout, env),
                soroban_sdk::IntoVal::into_val(&self.principal, env),
                soroban_sdk::IntoVal::into_val(&self.refund_amount, env),
                soroban_sdk::IntoVal::into_val(&self.waived_service_fees, env)
            ],
        );
    }
}

pub fn get(env: &Env, id: BytesN<32>) -> Result<DefaultRecord, Error> {
    env.storage()
        .persistent()
        .get(&StorageKey::FormalDefault(id))
        .ok_or(Error::DefaultNotFound)
}

// No formal-default restoration mutator is exposed. Exact-boundary cure runs
// before a default record exists; executed benefits cannot be duplicated.
// A future restoration route must reconcile assigned claims/committed funding
// before this hook can return true.
pub(crate) fn restored(_env: &Env, _id: BytesN<32>) -> bool {
    false
}

pub fn process(env: &Env, id: BytesN<32>) -> Result<DefaultRecord, Error> {
    access::get(env)?.administrator_operator.require_auth();
    catch_up(env, id)?.ok_or(Error::DefaultNotDue)
}

// All payment, repayment, payout and complete-group discovery paths invoke
// this before mutating cash or entitlement. Exact day 90 still returns None.
pub(crate) fn catch_up(env: &Env, id: BytesN<32>) -> Result<Option<DefaultRecord>, Error> {
    if let Ok(existing) = get(env, id.clone()) {
        maintain(env, id)?;
        return Ok(Some(existing));
    }
    let record = enrollment::get(env, id.clone())?;
    if record.status != enrollment::EnrollmentStatus::Enrolled {
        return Ok(None);
    }
    let circle = circle::get(env, record.request.circle_id.clone())?;
    let roster = enrollment::state(env, circle.id.clone())?;
    if roster.cancelled {
        return Ok(None);
    }
    let now = env.ledger().timestamp();
    if now >= circle.calendar.join_cutoff
        && circle
            .request
            .duration_months
            .checked_sub(roster.slots.len())
            .ok_or(Error::AccountingInvariant)?
            >= 3
    {
        // Mandatory cutoff cancellation cannot become borrower default merely
        // because an operator has not yet finalized the failed enrollment.
        return Ok(None);
    }
    let mut state = arrears::catch_up(env, &record, &circle, now)?;
    if !arrears::conversion_due(&state, now) {
        return Ok(None);
    }
    let cutoff = arrears::active_episode(&state)
        .ok_or(Error::AccountingInvariant)?
        .default_at;
    let pre_payout = match payout::get(env, circle.id.clone(), record.request.slot) {
        Ok(settlement) => {
            // A payout path must have caught up first; a stale member payout
            // after the cutoff would violate the day-90 entitlement transition.
            if settlement.recipient == Some(record.request.member.clone()) {
                if settlement.executed_at > cutoff {
                    return Err(Error::AccountingInvariant);
                }
                false
            } else {
                true
            }
        }
        Err(Error::PayoutNotFound) => true,
        Err(error) => return Err(error),
    };
    let mut ledger = reserve::load_ledger(env)?;
    let mut snapshot = DefaultRecord {
        enrollment_id: id.clone(),
        circle_id: circle.id.clone(),
        slot: record.request.slot,
        default_at: cutoff,
        processed_at: now,
        pre_payout,
        principal: 0,
        replaced_principal: 0,
        actual_cash_credit: 0,
        refund_amount: 0,
        retained_service_fees: 0,
        retained_penalties: 0,
        retained_daily_fees: 0,
        waived_service_fees: 0,
        service_fee_offsets: 0,
        penalty_offsets: 0,
        daily_fee_offsets: 0,
        reclassified_advances: 0,
    };
    for round in circle.calendar.rounds.iter() {
        let mut obligation = obligation::get(env, id.clone(), round.period)?;
        snapshot.actual_cash_credit =
            add(snapshot.actual_cash_credit, obligation.actual_cash_paid)?;
        if round.contribution_deadline > cutoff {
            let waived = obligation.remaining_fee()?;
            snapshot.waived_service_fees = add(snapshot.waived_service_fees, waived)?;
            let recorded = core::cmp::min(waived, obligation.fee_recorded);
            ledger = ledger.forgo_fee_receivable(recorded)?;
            obligation.fee_recorded -= recorded;
            obligation.fee_waived = add(obligation.fee_waived, waived)?;
        }
        let remaining = obligation.remaining_principal()?;
        if pre_payout {
            obligation.principal_replaced = add(obligation.principal_replaced, remaining)?;
            snapshot.replaced_principal = add(snapshot.replaced_principal, remaining)?;
            let covered = obligation
                .principal_covered
                .checked_sub(obligation.principal_recovered)
                .ok_or(Error::AccountingInvariant)?;
            // Existing coverage now backs a pool-owned replacement position.
            // It is neither still collectible debt nor an additional advance.
            ledger = ledger.reclassify_advance_as_replacement(covered)?;
            snapshot.reclassified_advances = add(snapshot.reclassified_advances, covered)?;
        } else {
            snapshot.principal = add(snapshot.principal, remaining)?;
        }
        obligation::save(env, &obligation)?;
    }
    if snapshot.actual_cash_credit != record.actual_member_paid {
        return Err(Error::AccountingInvariant);
    }
    if pre_payout {
        snapshot.refund_amount =
            offset_credit(env, &circle, &mut state, &mut ledger, &mut snapshot)?;
    }
    let mut profile = enrollment::profile(env, record.request.member.clone())?;
    for round in circle.calendar.rounds.iter() {
        let mut obligation = obligation::get(env, id.clone(), round.period)?;
        snapshot.retained_service_fees =
            add(snapshot.retained_service_fees, obligation.remaining_fee()?)?;
        if obligation.remaining()? == 0 && !obligation.deadline_cleared {
            enrollment::remove_due(&mut profile, round.contribution_deadline)?;
            obligation.deadline_cleared = true;
            obligation::save(env, &obligation)?;
        }
    }
    for charge in state.charges.iter() {
        match charge.kind {
            ChargeKind::Penalty => {
                snapshot.retained_penalties =
                    add(snapshot.retained_penalties, charge.remaining()?)?;
            }
            ChargeKind::DailyFee => {
                snapshot.retained_daily_fees =
                    add(snapshot.retained_daily_fees, charge.remaining()?)?;
            }
        }
    }
    arrears::mark_converted(&mut state, cutoff)?;
    arrears::save(env, &state)?;
    enrollment::save_profile(env, &profile)?;
    reserve::store_ledger(env, &ledger)?;
    save_new(env, &snapshot)?;
    FormalDefaultRecorded {
        enrollment_id: id,
        circle_id: circle.id,
        default_at: snapshot.default_at,
        pre_payout: snapshot.pre_payout,
        principal: snapshot.principal,
        refund_amount: snapshot.refund_amount,
        waived_service_fees: snapshot.waived_service_fees,
    }
    .publish(env);
    Ok(Some(snapshot))
}

// Default deductions use economic due times, with service fees before penalty
// before daily fee at the same timestamp. They extinguish receivables once;
// they are never reported as member cash receipts or collected fee income.
fn offset_credit(
    env: &Env,
    circle: &crate::Circle,
    state: &mut ArrearsState,
    ledger: &mut crate::accounting::Ledger,
    snapshot: &mut DefaultRecord,
) -> Result<i128, Error> {
    let mut credit = snapshot.actual_cash_credit;
    while credit > 0 {
        let mut fee: Option<(u32, u64)> = None;
        for round in circle.calendar.rounds.iter() {
            if round.contribution_deadline > snapshot.default_at {
                break;
            }
            if obligation::get(env, snapshot.enrollment_id.clone(), round.period)?
                .remaining_fee()?
                > 0
            {
                fee = Some((round.period, round.contribution_deadline));
                break;
            }
        }
        let charge_index = arrears::oldest_charge(state)?;
        let charge = charge_index.and_then(|index| state.charges.get(index));
        let choose_fee = match (&fee, &charge) {
            (Some((_, due)), Some(charge)) => *due <= charge.due_at,
            (Some(_), None) => true,
            _ => false,
        };
        if choose_fee {
            let (period, _) = fee.ok_or(Error::AccountingInvariant)?;
            let mut obligation = obligation::get(env, snapshot.enrollment_id.clone(), period)?;
            let applied = core::cmp::min(credit, obligation.remaining_fee()?);
            obligation.fee_offset = add(obligation.fee_offset, applied)?;
            let recorded = core::cmp::min(applied, obligation.fee_recorded);
            *ledger = ledger.forgo_fee_receivable(recorded)?;
            obligation.fee_recorded -= recorded;
            obligation::save(env, &obligation)?;
            snapshot.service_fee_offsets = add(snapshot.service_fee_offsets, applied)?;
            credit -= applied;
        } else if let (Some(index), Some(mut charge)) = (charge_index, charge) {
            let applied = core::cmp::min(credit, charge.remaining()?);
            charge.offset = add(charge.offset, applied)?;
            match charge.kind {
                ChargeKind::Penalty => {
                    snapshot.penalty_offsets = add(snapshot.penalty_offsets, applied)?
                }
                ChargeKind::DailyFee => {
                    snapshot.daily_fee_offsets = add(snapshot.daily_fee_offsets, applied)?
                }
            }
            state.charges.set(index, charge);
            credit -= applied;
        } else {
            break;
        }
    }
    Ok(credit)
}

pub fn count(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&StorageKey::DefaultCount)
        .unwrap_or(0)
}

pub fn at(env: &Env, index: u32) -> Result<BytesN<32>, Error> {
    env.storage()
        .persistent()
        .get(&StorageKey::DefaultAt(index))
        .ok_or(Error::DefaultNotFound)
}

fn save_new(env: &Env, record: &DefaultRecord) -> Result<(), Error> {
    let key = StorageKey::FormalDefault(record.enrollment_id.clone());
    if env.storage().persistent().has(&key) {
        return Err(Error::AccountingInvariant);
    }
    let index = count(env);
    let next = index.checked_add(1).ok_or(Error::ArithmeticOverflow)?;
    let index_key = StorageKey::DefaultAt(index);
    env.storage()
        .persistent()
        .set(&index_key, &record.enrollment_id);
    env.storage()
        .instance()
        .set(&StorageKey::DefaultCount, &next);
    env.storage().persistent().set(&key, record);
    extend(env, &key);
    extend(env, &index_key);
    Ok(())
}

pub fn maintain(env: &Env, id: BytesN<32>) -> Result<(), Error> {
    let key = StorageKey::FormalDefault(id);
    if !env.storage().persistent().has(&key) {
        return Err(Error::DefaultNotFound);
    }
    extend(env, &key);
    Ok(())
}

// Index maintenance is bounded, and archived index records must be restored
// before they can be used as evidence of complete refund-group discovery.
pub fn maintain_index(env: &Env, index: u32) -> Result<(), Error> {
    at(env, index)?;
    extend(env, &StorageKey::DefaultAt(index));
    Ok(())
}

fn extend(env: &Env, key: &StorageKey) {
    let target = env.storage().max_ttl();
    env.storage()
        .persistent()
        .extend_ttl(key, target / 2, target);
    env.storage().instance().extend_ttl(target / 2, target);
}

fn add(left: i128, right: i128) -> Result<i128, Error> {
    left.checked_add(right).ok_or(Error::ArithmeticOverflow)
}

#[cfg(test)]
#[path = "formal_default_test.rs"]
mod test;
