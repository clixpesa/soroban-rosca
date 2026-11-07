//! Member-authorized cumulative partial installments and fully paid completion.
//!
//! Pre-cutoff receipts stay in refund escrow, including installment fees.
//! Deadline processing, pool coverage, and payouts are separate
//! lifecycle operations; no assessment renewal or enrollment pause check belongs
//! on an existing member's payment path.

use soroban_sdk::{contractevent, contracttype, Address, BytesN, Env, Map};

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

/// A durable, member-authorized payment request identity. An installment may
/// have any number of request receipts; those receipts do not establish payoff.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PaymentReceipt {
    pub id: BytesN<32>,
    pub enrollment_id: BytesN<32>,
    pub period: u32,
    pub amount: i128,
    pub principal: i128,
    pub service_fee: i128,
    pub paid_at: u64,
    pub refundable: bool,
}

#[contracttype]
#[derive(Clone)]
enum StorageKey {
    Payment(BytesN<32>),
    ArrearsPayment(BytesN<32>),
}

#[contractevent]
pub struct PartialInstallmentPaid {
    #[topic]
    pub id: BytesN<32>,
    #[topic]
    pub enrollment_id: BytesN<32>,
    pub receipt: PaymentReceipt,
}

pub fn receipt(env: &Env, id: BytesN<32>) -> Result<PaymentReceipt, Error> {
    env.storage()
        .persistent()
        .get(&StorageKey::Payment(id))
        .ok_or(Error::PaymentNotFound)
}

pub fn maintain_receipt(env: &Env, id: BytesN<32>) -> Result<(), Error> {
    if let Ok(value) = receipt(env, id.clone()) {
        extend_receipt(env, &StorageKey::Payment(id));
        enrollment::maintain(env, value.enrollment_id)
    } else {
        let value = arrears_receipt(env, id.clone())?;
        extend_receipt(env, &StorageKey::ArrearsPayment(id));
        enrollment::maintain(env, value.enrollment_id)
    }
}

/// Convenience route for the whole remaining installment, retaining its natural
/// enrollment/period retry identity after payment, exit, or cutoff.
pub fn contribute(
    env: &Env,
    enrollment_id: BytesN<32>,
    period: u32,
) -> Result<InstallmentPayment, Error> {
    let record = enrollment::get(env, enrollment_id.clone())?;
    if let Some(value) = record.payments.get(period) {
        record.request.member.require_auth();
        enrollment::maintain(env, enrollment_id)?;
        return Ok(value);
    }
    let amount = crate::obligation::get(env, enrollment_id.clone(), period)?.remaining()?;
    use soroban_sdk::xdr::ToXdr;
    let payload = (
        soroban_sdk::Symbol::new(env, "full_installment"),
        enrollment_id.clone(),
        period,
    )
        .to_xdr(env);
    let id = env.crypto().sha256(&payload).to_bytes();
    pay(env, id, enrollment_id.clone(), period, amount)?;
    enrollment::get(env, enrollment_id)?
        .payments
        .get(period)
        .ok_or(Error::AccountingInvariant)
}

/// Receive an exactly identified partial/full payment through the deadline,
/// inclusive. Late acceptance is connected to ordered catch-up in Phase 08.
pub fn pay(
    env: &Env,
    id: BytesN<32>,
    enrollment_id: BytesN<32>,
    period: u32,
    amount: i128,
) -> Result<PaymentReceipt, Error> {
    let mut record = enrollment::get(env, enrollment_id.clone())?;
    record.request.member.require_auth();
    let key = StorageKey::Payment(id.clone());
    if env
        .storage()
        .persistent()
        .has(&StorageKey::ArrearsPayment(id.clone()))
    {
        return Err(Error::PaymentConflict);
    }
    if let Some(existing) = env.storage().persistent().get::<_, PaymentReceipt>(&key) {
        if existing.enrollment_id != enrollment_id
            || existing.period != period
            || existing.amount != amount
        {
            return Err(Error::PaymentConflict);
        }
        extend_receipt(env, &key);
        return Ok(existing);
    }
    let circle = circle::get(env, record.request.circle_id.clone())?;
    let mut state = enrollment::state(env, circle.id.clone())?;
    enrollment::require_current(&record, &state)?;
    enrollment::require_contributable(env, &circle, &state)?;
    let now = env.ledger().timestamp();
    if crate::formal_default::catch_up(env, record.id.clone())?.is_some() {
        return Err(Error::ConversionRequired);
    }
    if now < circle.calendar.starts_at {
        return Err(Error::ContributionsNotStarted);
    }
    let mut arrears = crate::arrears::catch_up(env, &record, &circle, now)?;
    if crate::arrears::conversion_due(&arrears, now) {
        return Err(Error::DeadlineProcessingRequired);
    }
    crate::arrears::maybe_cure(env, &record, &circle, &mut arrears, now)?;
    if crate::arrears::outstanding(&arrears)? > 0 {
        return Err(Error::DeadlineProcessingRequired);
    }
    for round in circle.calendar.rounds.iter() {
        if crate::obligation::get(env, record.id.clone(), round.period)?.remaining()? > 0
            && now > round.contribution_deadline
        {
            return Err(Error::DeadlineProcessingRequired);
        }
    }
    let ledger = reserve::load_ledger(env)?;
    let mut next = ledger.clone();
    let mut profile = enrollment::profile(env, record.request.member.clone())?;
    let (principal, service_fee) = apply_piece(
        env,
        &mut record,
        &mut state,
        &mut profile,
        &mut next,
        period,
        amount,
        now,
    )?;
    let value = PaymentReceipt {
        id: id.clone(),
        enrollment_id,
        period,
        amount,
        principal,
        service_fee,
        paid_at: now,
        refundable: now < circle.calendar.join_cutoff,
    };
    let completed = now >= circle.calendar.join_cutoff
        && all_paid(env, &circle, &record)?
        && mark_completed(&mut record, &mut profile)?;
    reserve::receive(env, &record.request.member, amount, &ledger, &next)?;
    reserve::store_ledger(env, &next)?;
    enrollment::save_record(env, &record)?;
    enrollment::save_profile(env, &profile)?;
    enrollment::save_state(env, &state)?;
    env.storage().persistent().set(&key, &value);
    extend_receipt(env, &key);
    circle::maintain(env, circle.id)?;
    PartialInstallmentPaid {
        id,
        enrollment_id: record.id.clone(),
        receipt: value.clone(),
    }
    .publish(env);
    if completed {
        publish_completion(env, &record, &profile);
    }
    Ok(value)
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArrearsPayment {
    pub id: BytesN<32>,
    pub enrollment_id: BytesN<32>,
    pub amount: i128,
    pub installments: Map<u32, i128>,
    pub principal: i128,
    pub service_fee: i128,
    pub charges: i128,
    pub paid_at: u64,
}

#[contractevent]
pub struct ArrearsPaid {
    #[topic]
    pub id: BytesN<32>,
    #[topic]
    pub enrollment_id: BytesN<32>,
    pub receipt: ArrearsPayment,
}

pub fn arrears_receipt(env: &Env, id: BytesN<32>) -> Result<ArrearsPayment, Error> {
    env.storage()
        .persistent()
        .get(&StorageKey::ArrearsPayment(id))
        .ok_or(Error::PaymentNotFound)
}

pub fn pay_arrears(
    env: &Env,
    id: BytesN<32>,
    enrollment_id: BytesN<32>,
    amount: i128,
) -> Result<ArrearsPayment, Error> {
    let mut record = enrollment::get(env, enrollment_id.clone())?;
    record.request.member.require_auth();
    let key = StorageKey::ArrearsPayment(id.clone());
    if env
        .storage()
        .persistent()
        .has(&StorageKey::Payment(id.clone()))
    {
        return Err(Error::PaymentConflict);
    }
    if let Some(existing) = env.storage().persistent().get::<_, ArrearsPayment>(&key) {
        if existing.enrollment_id != enrollment_id || existing.amount != amount {
            return Err(Error::PaymentConflict);
        }
        extend_receipt(env, &key);
        return Ok(existing);
    }
    if amount <= 0 {
        return Err(Error::InvalidAmount);
    }
    let circle = circle::get(env, record.request.circle_id.clone())?;
    let mut state = enrollment::state(env, circle.id.clone())?;
    enrollment::require_current(&record, &state)?;
    enrollment::require_contributable(env, &circle, &state)?;
    let now = env.ledger().timestamp();
    if crate::formal_default::catch_up(env, record.id.clone())?.is_some() {
        return Err(Error::ConversionRequired);
    }
    if now < circle.calendar.starts_at {
        return Err(Error::ContributionsNotStarted);
    }
    let mut arrears = crate::arrears::catch_up(env, &record, &circle, now)?;
    if crate::arrears::conversion_due(&arrears, now) || arrears.default_finalized {
        return Err(Error::DeadlineProcessingRequired);
    }
    let ledger = reserve::load_ledger(env)?;
    let mut next = ledger.clone();
    let mut profile = enrollment::profile(env, record.request.member.clone())?;
    let mut remaining = amount;
    let mut installments = Map::new(env);
    let mut principal = 0i128;
    let mut service_fee = 0i128;
    for round in circle.calendar.rounds.iter() {
        if remaining == 0 || round.contribution_deadline >= now {
            break;
        }
        let obligation = crate::obligation::get(env, record.id.clone(), round.period)?;
        let piece = core::cmp::min(remaining, obligation.remaining()?);
        if piece == 0 {
            continue;
        }
        let (part_principal, part_fee) = apply_piece(
            env,
            &mut record,
            &mut state,
            &mut profile,
            &mut next,
            round.period,
            piece,
            now,
        )?;
        principal = add(principal, part_principal)?;
        service_fee = add(service_fee, part_fee)?;
        installments.set(round.period, piece);
        remaining -= piece;
    }
    let charges = remaining;
    if charges > crate::arrears::outstanding(&arrears)? {
        return Err(Error::InvalidAmount);
    }
    if charges > 0 {
        crate::arrears::allocate_charges(&mut arrears, charges)?;
        // Collected charges are pool cash, distinct from service-fee revenue.
        next = next.top_up(charges)?;
    }
    crate::arrears::maybe_cure(env, &record, &circle, &mut arrears, now)?;
    crate::arrears::save(env, &arrears)?;
    let completed = now >= circle.calendar.join_cutoff
        && all_paid(env, &circle, &record)?
        && mark_completed(&mut record, &mut profile)?;
    let value = ArrearsPayment {
        id: id.clone(),
        enrollment_id,
        amount,
        installments,
        principal,
        service_fee,
        charges,
        paid_at: now,
    };
    reserve::receive(env, &record.request.member, amount, &ledger, &next)?;
    reserve::store_ledger(env, &next)?;
    enrollment::save_record(env, &record)?;
    enrollment::save_profile(env, &profile)?;
    enrollment::save_state(env, &state)?;
    env.storage().persistent().set(&key, &value);
    extend_receipt(env, &key);
    ArrearsPaid {
        id,
        enrollment_id: record.id.clone(),
        receipt: value.clone(),
    }
    .publish(env);
    if completed {
        publish_completion(env, &record, &profile);
    }
    Ok(value)
}

/// Apply one original-period allocation without transferring or persisting the
/// aggregate ledger/record. The calling entry point must receive the total cash
/// atomically and save those aggregates. Obligation writes roll back on failure.
pub(crate) fn apply_piece(
    env: &Env,
    record: &mut Enrollment,
    state: &mut enrollment::CircleEnrollment,
    profile: &mut MemberProfile,
    next: &mut crate::accounting::Ledger,
    period: u32,
    amount: i128,
    now: u64,
) -> Result<(i128, i128), Error> {
    let circle = circle::get(env, record.request.circle_id.clone())?;
    let mut obligation = crate::obligation::get(env, record.id.clone(), period)?;
    let fee_recorded_before = obligation.fee_recorded;
    let (principal, fee) = obligation.allocate(amount)?;
    let refundable = now < circle.calendar.join_cutoff;
    record.actual_member_paid = add(record.actual_member_paid, amount)?;
    state.member_paid_cash = add(state.member_paid_cash, amount)?;
    if refundable {
        *next = next.receive_components(principal, fee, true)?;
        record.refundable_paid = add(record.refundable_paid, amount)?;
        state.escrow_cash = add(state.escrow_cash, amount)?;
        obligation.escrow_principal = add(obligation.escrow_principal, principal)?;
        obligation.escrow_fee = add(obligation.escrow_fee, fee)?;
    } else {
        let recovery = core::cmp::min(
            principal,
            obligation.principal_covered - obligation.principal_recovered,
        );
        let recorded_fee = core::cmp::min(fee, fee_recorded_before);
        if recovery > 0 {
            *next = next.recover_advance(recovery)?;
            obligation.principal_recovered += recovery;
        }
        if recorded_fee > 0 {
            *next = next.collect_fee_receivable(recorded_fee)?;
        }
        if principal > recovery || fee > recorded_fee {
            *next = next.receive_components(principal - recovery, fee - recorded_fee, false)?;
        }
        crate::groups::payment_received(env, circle.id.clone(), period, principal - recovery)?;
        state.payout_cash = add(state.payout_cash, principal)?;
        state.fees_collected = add(state.fees_collected, fee)?;
        if !obligation.discount_pending {
            enrollment::add_pending_reward(
                state,
                period,
                obligation.promised_discount - obligation.discount_funded,
            )?;
            obligation.discount_pending = true;
        }
    }
    if obligation.remaining()? == 0 && !obligation.deadline_cleared {
        let dates = circle
            .calendar
            .rounds
            .get(period - 1)
            .ok_or(Error::InvalidPeriod)?;
        let terms = circle
            .slots
            .get(record.request.slot - 1)
            .ok_or(Error::InvalidSlot)?;
        let installment = schedule::installment_from_terms(&terms, period)?;
        let token = asset::get(env)?.token;
        record.payments.set(
            period,
            InstallmentPayment {
                enrollment_id: record.id.clone(),
                circle_id: circle.id.clone(),
                member: record.request.member.clone(),
                slot: record.request.slot,
                period,
                token: token.clone(),
                installment: installment.clone(),
                paid_at: now,
                refundable,
            },
        );
        enrollment::remove_due(profile, dates.contribution_deadline)?;
        obligation.deadline_cleared = true;
        InstallmentPaid {
            enrollment_id: record.id.clone(),
            circle_id: circle.id,
            member: record.request.member.clone(),
            slot: record.request.slot,
            installment,
            token,
            paid_at: now,
            refundable,
        }
        .publish(env);
    }
    crate::obligation::save(env, &obligation)?;
    Ok((principal, fee))
}

fn extend_receipt(env: &Env, key: &StorageKey) {
    let target = env.storage().max_ttl();
    env.storage()
        .persistent()
        .extend_ttl(key, target / 2, target);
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
    let now = env.ledger().timestamp();
    let mut arrears = crate::arrears::catch_up(env, &record, &circle, now)?;
    crate::arrears::maybe_cure(env, &record, &circle, &mut arrears, now)?;
    if !all_paid(env, &circle, &record)? {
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

pub(crate) fn all_paid(env: &Env, circle: &Circle, record: &Enrollment) -> Result<bool, Error> {
    if crate::formal_default::get(env, record.id.clone()).map_or(false, |d| d.pre_payout) {
        return Ok(false);
    }
    if crate::loan::blocked(env, record.id.clone())?
        || crate::arrears::blocked(env, record.id.clone())?
    {
        return Ok(false);
    }
    for period in 1..=circle.request.duration_months {
        if crate::obligation::get(env, record.id.clone(), period)?.remaining()? != 0 {
            return Ok(false);
        }
    }
    Ok(true)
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
