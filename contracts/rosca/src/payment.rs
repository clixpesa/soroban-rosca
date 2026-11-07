//! Member-authorized full on-time installments and fully paid completion.
//!
//! Pre-cutoff receipts stay in refund escrow, including installment fees.
//! Deadline processing, pool coverage, and payouts are separate
//! lifecycle operations; no assessment renewal or enrollment pause check belongs
//! on an existing member's payment path.

use soroban_sdk::{contractevent, contracttype, Address, BytesN, Env};

use crate::{
    asset,
    circle::{self, Circle},
    enrollment::{self, Enrollment, MemberProfile},
    reserve, schedule, Error, Installment,
};

/// A single full payment keyed by its enrollment identity and period.
/// `refundable` records whether this receipt entered enrollment refund escrow;
/// current refund rights and liabilities belong to the enrollment record.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InstallmentPayment {
    pub enrollment_id: BytesN<32>,
    pub circle_id: BytesN<32>,
    pub member: Address,
    pub slot: u32,
    pub period: u32,
    pub token: Address,
    pub installment: Installment,
    pub paid_at: u64,
    pub refundable: bool,
}

#[contractevent]
pub struct InstallmentPaid {
    #[topic]
    pub enrollment_id: BytesN<32>,
    #[topic]
    pub circle_id: BytesN<32>,
    #[topic]
    pub member: Address,
    pub slot: u32,
    pub installment: Installment,
    pub token: Address,
    pub paid_at: u64,
    pub refundable: bool,
}

#[contractevent]
pub struct MemberCompletedCircle {
    #[topic]
    pub enrollment_id: BytesN<32>,
    #[topic]
    pub circle_id: BytesN<32>,
    #[topic]
    pub member: Address,
    pub completed_circles: u32,
    pub completed_at: u64,
}

/// Receive one stored installment amount from its enrolled member exactly once.
/// Natural retries return the original receipt, even after expiry or exit.
pub fn contribute(
    env: &Env,
    enrollment_id: BytesN<32>,
    period: u32,
) -> Result<InstallmentPayment, Error> {
    let mut record = enrollment::get(env, enrollment_id)?;
    record.request.member.require_auth();
    if let Some(receipt) = record.payments.get(period) {
        enrollment::maintain(env, record.id.clone())?;
        return Ok(receipt);
    }

    let circle = circle::get(env, record.request.circle_id.clone())?;
    let mut state = enrollment::state(env, circle.id.clone())?;
    enrollment::require_current(&record, &state)?;
    enrollment::require_contributable(env, &circle, &state)?;
    let now = env.ledger().timestamp();
    if now < circle.calendar.starts_at {
        return Err(Error::ContributionsNotStarted);
    }
    if record.request.slot == 0 {
        return Err(Error::InvalidSlot);
    }
    let terms = circle
        .slots
        .get(record.request.slot - 1)
        .ok_or(Error::InvalidSlot)?;
    let installment = schedule::installment_from_terms(&terms, period)?;
    let dates = circle
        .calendar
        .rounds
        .get(period - 1)
        .ok_or(Error::InvalidPeriod)?;

    // A later installment cannot bypass unresolved arrears in this enrollment.
    // Other circles' missed installments never block this existing payment path.
    // Equality is deliberately outside this phase's on-time acceptance scope.
    for round in circle.calendar.rounds.iter() {
        if !record.payments.contains_key(round.period) && now >= round.contribution_deadline {
            return Err(Error::DeadlineProcessingRequired);
        }
    }

    let refundable = now < circle.calendar.join_cutoff;
    let ledger = reserve::load_ledger(env)?;
    let next = if refundable {
        ledger.escrow_installment(&installment)?
    } else {
        ledger.fund_member_installment(&installment)?
    };
    let token = asset::get(env)?.token;
    let receipt = InstallmentPayment {
        enrollment_id: record.id.clone(),
        circle_id: circle.id.clone(),
        member: record.request.member.clone(),
        slot: record.request.slot,
        period,
        token: token.clone(),
        installment: installment.clone(),
        paid_at: now,
        refundable,
    };

    record.actual_member_paid = add(record.actual_member_paid, installment.member_amount)?;
    state.member_paid_cash = add(state.member_paid_cash, installment.member_amount)?;
    if refundable {
        record.refundable_paid = add(record.refundable_paid, installment.member_amount)?;
        state.escrow_cash = add(state.escrow_cash, installment.member_amount)?;
    } else {
        let principal = installment
            .base_amount
            .checked_sub(installment.reward_amount)
            .ok_or(Error::AccountingInvariant)?;
        state.payout_cash = add(state.payout_cash, principal)?;
        state.fees_collected = add(state.fees_collected, installment.fee_amount)?;
        enrollment::add_pending_reward(&mut state, period, installment.reward_amount)?;
    }
    record.payments.set(period, receipt.clone());
    let mut profile = enrollment::profile(env, record.request.member.clone())?;
    enrollment::remove_due(&mut profile, dates.contribution_deadline)?;
    let completed = now >= circle.calendar.join_cutoff
        && all_paid(&circle, &record)
        && mark_completed(&mut record, &mut profile)?;

    // All accounting and identity checks precede the token call. Any subsequent
    // failure rolls the transfer, accounting, member, and circle state back.
    reserve::receive(
        env,
        &record.request.member,
        installment.member_amount,
        &ledger,
        &next,
    )?;
    reserve::store_ledger(env, &next)?;
    enrollment::save_record(env, &record)?;
    enrollment::save_profile(env, &profile)?;
    enrollment::save_state(env, &state)?;
    circle::maintain(env, circle.id.clone())?;

    InstallmentPaid {
        enrollment_id: record.id.clone(),
        circle_id: circle.id.clone(),
        member: record.request.member.clone(),
        slot: record.request.slot,
        installment,
        token,
        paid_at: now,
        refundable,
    }
    .publish(env);
    if completed {
        publish_completion(env, &record, &profile);
    }
    Ok(receipt)
}

/// Finalize fully paid participation once enrollment can no longer be cancelled
/// for underfilling. Capacity stays reserved in every original scheduled month.
/// This also handles members who prepaid all installments before cutoff.
pub fn complete(env: &Env, enrollment_id: BytesN<32>) -> Result<Enrollment, Error> {
    let mut record = enrollment::get(env, enrollment_id)?;
    record.request.member.require_auth();
    if record.completed {
        enrollment::maintain(env, record.id.clone())?;
        return Ok(record);
    }
    let circle = circle::get(env, record.request.circle_id.clone())?;
    let state = enrollment::state(env, circle.id.clone())?;
    enrollment::require_current(&record, &state)?;
    if env.ledger().timestamp() < circle.calendar.join_cutoff {
        return Err(Error::EnrollmentStillOpen);
    }
    enrollment::require_contributable(env, &circle, &state)?;
    if !all_paid(&circle, &record) {
        return Err(Error::InstallmentsOutstanding);
    }

    let mut profile = enrollment::profile(env, record.request.member.clone())?;
    if mark_completed(&mut record, &mut profile)? {
        enrollment::save_record(env, &record)?;
        enrollment::save_profile(env, &profile)?;
        publish_completion(env, &record, &profile);
    }
    enrollment::maintain(env, record.id.clone())?;
    Ok(record)
}

fn all_paid(circle: &Circle, record: &Enrollment) -> bool {
    (1..=circle.request.duration_months).all(|period| record.payments.contains_key(period))
}

fn mark_completed(record: &mut Enrollment, profile: &mut MemberProfile) -> Result<bool, Error> {
    if record.completed {
        return Ok(false);
    }
    profile.completed_circles = profile
        .completed_circles
        .checked_add(1)
        .ok_or(Error::ArithmeticOverflow)?;
    record.completed = true;
    Ok(true)
}

fn publish_completion(env: &Env, record: &Enrollment, profile: &MemberProfile) {
    MemberCompletedCircle {
        enrollment_id: record.id.clone(),
        circle_id: record.request.circle_id.clone(),
        member: record.request.member.clone(),
        completed_circles: profile.completed_circles,
        completed_at: env.ledger().timestamp(),
    }
    .publish(env);
}

fn add(balance: i128, amount: i128) -> Result<i128, Error> {
    balance.checked_add(amount).ok_or(Error::ArithmeticOverflow)
}
