//! Stored enrollment, full scheduled-month reservations, and protected exits.
//! Circle catalogue terms remain immutable. Activation and pool-owned vacancy
//! schedules are stored separately from actual member rosters.

use soroban_sdk::IntoVal;
use soroban_sdk::{contracttype, Address, BytesN, Env, Map};

use crate::{access, attestation, calendar, circle, schedule, Circle, Error};

const EXIT_LEAD_SECONDS: u64 = 172_800;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JoinRequest {
    pub circle_id: BytesN<32>,
    pub member: Address,
    pub slot: u32,
    // Must be true when joining strictly after the inclusive exit deadline.
    pub accept_binding: bool,
}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnrollmentStatus {
    Enrolled,
    Exited,
    Cancelled,
}

crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Enrollment {
    pub id: BytesN<32>,
    pub request: JoinRequest,
    pub joined_at: u64,
    pub exit_deadline: u64,
    pub binding_at_join: bool,
    pub assessment_version: u64,
    pub assessment_hash: BytesN<32>,
    pub assessment_issuer: Address,
    pub monthly_capacity_at_join: i128,
    pub status: EnrollmentStatus,
    pub ended_at: u64,
    pub actual_member_paid: i128,
    // Current member-paid escrow, reduced on activation or refund settlement.
    // Original receipt flags and actual_member_paid remain historical totals.
    pub refundable_paid: i128,
    // Outstanding protected enrollment-exit/cancellation liability.
    pub refund_due: i128,
    // Cumulative actual enrollment refund cash transferred to this member.
    pub refund_paid: i128,
    pub completed: bool,
}}

crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SlotEnrollment {
    pub member: Address,
    pub enrollment_id: BytesN<32>,
}}

crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CircleEnrollment {
    pub circle_id: BytesN<32>,
    // Actual members only; cancelled rosters remain for authorization/history.
    pub slots: Map<u32, SlotEnrollment>,
    pub cancelled: bool,
    pub cancelled_at: u64,
    pub cancelled_by: Option<Address>,
    pub member_paid_cash: i128,
    pub escrow_cash: i128,
    // A subset of escrow_cash, never an additional cash bucket.
    pub refund_due: i128,
    // Cumulative settled enrollment refunds; never subtract from payment history.
    pub refunds_paid: i128,
    pub payout_cash: i128,
    pub fees_collected: i128,
    pub rewards_funded: i128,
    // Unfunded discounts for collected/released member installments, by period.
    // These are noncash funding requirements, never additional member debt.
    pub pending_rewards: Map<u32, i128>,
}}

crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MonthlyReservation {
    pub year: u32,
    pub month: u32,
    pub ends_at: u64,
    pub amount: i128,
}}

crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MemberProfile {
    pub member: Address,
    pub completed_circles: u32,
    // Key = nominal year * 12 + nominal month - 1; paid schedules stay reserved.
    // Elapsed months can be pruned; assessment updates never alter this map.
    pub months: Map<u32, MonthlyReservation>,
    // Counts of unpaid installments by explicit stored contribution deadline.
    pub unpaid_deadlines: Map<u64, u32>,
}}

#[contracttype]
#[derive(Clone)]
enum StorageKey {
    EnrollmentRecord(BytesN<32>),
    EnrollmentCircle(BytesN<32>),
    EnrollmentMember(Address),
}

pub struct MemberEnrolled {
    pub enrollment_id: BytesN<32>,

    pub circle_id: BytesN<32>,

    pub member: Address,
    pub slot: u32,
    pub joined_at: u64,
    pub exit_deadline: u64,
    pub binding: bool,
    pub assessment_version: u64,
    pub assessment_hash: BytesN<32>,
}
impl MemberEnrolled {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "member_enrolled",
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.enrollment_id, env),
                soroban_sdk::IntoVal::into_val(&self.circle_id, env),
                soroban_sdk::IntoVal::into_val(&self.member, env)
            ],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.slot, env),
                soroban_sdk::IntoVal::into_val(&self.joined_at, env),
                soroban_sdk::IntoVal::into_val(&self.exit_deadline, env),
                soroban_sdk::IntoVal::into_val(&self.binding, env),
                soroban_sdk::IntoVal::into_val(&self.assessment_version, env),
                soroban_sdk::IntoVal::into_val(&self.assessment_hash, env)
            ],
        );
    }
}

pub struct EnrollmentEnded {
    pub enrollment_id: BytesN<32>,

    pub member: Address,
    pub circle_id: BytesN<32>,
    pub status: soroban_sdk::Val,
    pub ended_at: u64,
    pub refund_due: i128,
}
impl EnrollmentEnded {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "enrollment_ended",
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.enrollment_id, env),
                soroban_sdk::IntoVal::into_val(&self.member, env)
            ],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.circle_id, env),
                soroban_sdk::IntoVal::into_val(&self.status, env),
                soroban_sdk::IntoVal::into_val(&self.ended_at, env),
                soroban_sdk::IntoVal::into_val(&self.refund_due, env)
            ],
        );
    }
}

pub struct UnderfilledCircleCancelled {
    pub circle_id: BytesN<32>,
    pub by: Address,
    pub cancelled_at: u64,
    pub enrolled_members: u32,
    pub vacant_slots: u32,
    pub refund_due: i128,
}
impl UnderfilledCircleCancelled {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "underfilled_circle_cancelled",
            soroban_sdk::vec![env, soroban_sdk::IntoVal::into_val(&self.circle_id, env)],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.by, env),
                soroban_sdk::IntoVal::into_val(&self.cancelled_at, env),
                soroban_sdk::IntoVal::into_val(&self.enrolled_members, env),
                soroban_sdk::IntoVal::into_val(&self.vacant_slots, env),
                soroban_sdk::IntoVal::into_val(&self.refund_due, env)
            ],
        );
    }
}

// A persistent request ID identifies one join forever, including after exit.
// An authenticated exact retry returns history without recreating membership.
pub fn join(env: &Env, id: BytesN<32>, request: JoinRequest) -> Result<Enrollment, Error> {
    request.member.require_auth();
    let key = StorageKey::EnrollmentRecord(id.clone());
    if let Some(existing) = env.storage().persistent().get::<_, Enrollment>(&key) {
        if existing.request != request {
            return Err(Error::EnrollmentConflict);
        }
        maintain(env, id)?;
        return Ok(existing);
    }

    access::require_enrollment_open(env)?;
    let circle = circle::get(env, request.circle_id.clone())?;
    let now = env.ledger().timestamp();
    if now < circle.calendar.opens_at {
        return Err(Error::EnrollmentNotStarted);
    }
    if now >= circle.calendar.join_cutoff {
        return Err(Error::EnrollmentClosed);
    }
    let terms = slot_terms(&circle, request.slot)?;
    let mut roster = state(env, circle.id.clone())?;
    if roster.cancelled {
        return Err(Error::CircleCancelled);
    }
    if roster.slots.contains_key(request.slot) {
        return Err(Error::SlotOccupied);
    }
    if roster
        .slots
        .values()
        .iter()
        .any(|position| position.member == request.member)
    {
        return Err(Error::AlreadyEnrolled);
    }
    let exit_deadline = circle
        .calendar
        .join_cutoff
        .checked_sub(EXIT_LEAD_SECONDS)
        .ok_or(Error::InvalidDate)?;
    let binding_at_join = now > exit_deadline;
    if binding_at_join && !request.accept_binding {
        return Err(Error::BindingConsentRequired);
    }

    let assessment = attestation::eligible(env, request.member.clone())?;
    let mut member = profile(env, request.member.clone())?;
    if request.slot == 1 && member.completed_circles < 2 {
        return Err(Error::InsufficientHistory);
    }
    if crate::loan::member_blocked(env, request.member.clone())
        || crate::arrears::member_blocked(env, request.member.clone())
    {
        return Err(Error::MemberInArrears);
    }
    // A missed deadline blocks new obligations, including when no keeper ran.
    if member
        .unpaid_deadlines
        .keys()
        .iter()
        .any(|deadline| deadline < now)
    {
        return Err(Error::MemberInArrears);
    }
    let mut remaining = Map::new(env);
    for (month_id, reserved) in member.months.iter() {
        if reserved.ends_at > now {
            if reserved.amount > assessment.request.monthly_capacity {
                return Err(Error::CapacityExceeded);
            }
            remaining.set(month_id, reserved);
        }
    }
    member.months = remaining;
    // Snapshot schedules determine both affordability and reservation amounts.
    for dates in circle.calendar.rounds.iter() {
        let installment = schedule::installment_from_terms(&terms, dates.period)?;
        let month_id = month_key(dates.nominal_year, dates.nominal_month)?;
        let mut reservation = member.months.get(month_id).unwrap_or(MonthlyReservation {
            year: dates.nominal_year,
            month: dates.nominal_month,
            ends_at: month_end(dates.nominal_year, dates.nominal_month)?,
            amount: 0,
        });
        reservation.amount = reservation
            .amount
            .checked_add(installment.member_amount)
            .ok_or(Error::ArithmeticOverflow)?;
        if reservation.amount > assessment.request.monthly_capacity {
            return Err(Error::CapacityExceeded);
        }
        member.months.set(month_id, reservation);
        let count = member
            .unpaid_deadlines
            .get(dates.contribution_deadline)
            .unwrap_or(0u32);
        member.unpaid_deadlines.set(
            dates.contribution_deadline,
            count.checked_add(1).ok_or(Error::ArithmeticOverflow)?,
        );
    }
    let record = Enrollment {
        id: id.clone(),
        request: request.clone(),
        joined_at: now,
        exit_deadline,
        binding_at_join,
        assessment_version: assessment.request.version,
        assessment_hash: assessment.claim_hash.clone(),
        assessment_issuer: assessment.issuer,
        monthly_capacity_at_join: assessment.request.monthly_capacity,
        status: EnrollmentStatus::Enrolled,
        ended_at: 0,
        actual_member_paid: 0,
        refundable_paid: 0,
        refund_due: 0,
        refund_paid: 0,
        completed: false,
    };
    roster.slots.set(
        request.slot,
        SlotEnrollment {
            member: request.member.clone(),
            enrollment_id: id.clone(),
        },
    );
    save_profile(env, &member)?;
    save_state(env, &roster)?;
    save_record(env, &record)?;
    circle::maintain(env, circle.id)?;
    MemberEnrolled {
        enrollment_id: id,
        circle_id: request.circle_id,
        member: request.member,
        slot: request.slot,
        joined_at: now,
        exit_deadline,
        binding: binding_at_join,
        assessment_version: record.assessment_version,
        assessment_hash: record.assessment_hash.clone(),
    }
    .publish(env);
    Ok(record)
}

pub fn get(env: &Env, id: BytesN<32>) -> Result<Enrollment, Error> {
    env.storage()
        .persistent()
        .get(&StorageKey::EnrollmentRecord(id))
        .ok_or(Error::EnrollmentNotFound)
}

pub fn profile(env: &Env, member: Address) -> Result<MemberProfile, Error> {
    access::get(env)?;
    Ok(env
        .storage()
        .persistent()
        .get(&StorageKey::EnrollmentMember(member.clone()))
        .unwrap_or(MemberProfile {
            member,
            completed_circles: 0,
            months: Map::new(env),
            unpaid_deadlines: Map::new(env),
        }))
}

pub fn state(env: &Env, circle_id: BytesN<32>) -> Result<CircleEnrollment, Error> {
    circle::get(env, circle_id.clone())?;
    Ok(env
        .storage()
        .persistent()
        .get(&StorageKey::EnrollmentCircle(circle_id.clone()))
        .unwrap_or(CircleEnrollment {
            circle_id,
            slots: Map::new(env),
            cancelled: false,
            cancelled_at: 0,
            cancelled_by: None,
            member_paid_cash: 0,
            escrow_cash: 0,
            refund_due: 0,
            refunds_paid: 0,
            payout_cash: 0,
            fees_collected: 0,
            rewards_funded: 0,
            pending_rewards: Map::new(env),
        }))
}

// Voluntary exit remains available during guardian enrollment pause.
// Capacity is released; actual member-paid cash stays in protected escrow.
pub fn exit(env: &Env, id: BytesN<32>) -> Result<Enrollment, Error> {
    let mut record = get(env, id)?;
    record.request.member.require_auth();
    if record.status == EnrollmentStatus::Exited {
        maintain(env, record.id.clone())?;
        return Ok(record);
    }
    let circle = circle::get(env, record.request.circle_id.clone())?;
    let mut roster = state(env, circle.id.clone())?;
    require_current(&record, &roster)?;
    let now = env.ledger().timestamp();
    if now > record.exit_deadline {
        return Err(Error::ExitClosed);
    }
    let mut member = profile(env, record.request.member.clone())?;
    release_schedule(env, &circle, &record, &mut member)?;
    record.status = EnrollmentStatus::Exited;
    record.ended_at = now;
    record.refund_due = record.refundable_paid;
    if record.actual_member_paid != record.refundable_paid || record.completed {
        return Err(Error::AccountingInvariant);
    }
    roster.refund_due = roster
        .refund_due
        .checked_add(record.refund_due)
        .ok_or(Error::ArithmeticOverflow)?;
    roster.slots.remove(record.request.slot);
    save_profile(env, &member)?;
    save_state(env, &roster)?;
    save_record(env, &record)?;
    circle::maintain(env, circle.id)?;
    ended_event(env, &record);
    Ok(record)
}

// Mandatory cancellation cannot be overridden or substituted with pool slots.
// Roster/history and all refund cash survive, including delayed finalization.
pub fn cancel_underfilled(
    env: &Env,
    circle_id: BytesN<32>,
    by: Address,
) -> Result<CircleEnrollment, Error> {
    by.require_auth();
    cancel_underfilled_authorized(env, circle_id, by)
}

pub(crate) fn cancel_underfilled_authorized(
    env: &Env,
    circle_id: BytesN<32>,
    by: Address,
) -> Result<CircleEnrollment, Error> {
    let circle = circle::get(env, circle_id.clone())?;
    let mut roster = state(env, circle_id.clone())?;
    if by != circle::operator(env)?
        && !roster
            .slots
            .values()
            .iter()
            .any(|position| position.member == by)
    {
        return Err(Error::Unauthorized);
    }
    if roster.cancelled {
        maintain_state(env, &roster)?;
        return Ok(roster);
    }
    if env.ledger().timestamp() < circle.calendar.join_cutoff {
        return Err(Error::EnrollmentStillOpen);
    }
    let vacancies = circle
        .slots
        .len()
        .checked_sub(roster.slots.len())
        .ok_or(Error::AccountingInvariant)?;
    if vacancies < 3 {
        return Err(Error::CancellationNotRequired);
    }
    for position in roster.slots.values().iter() {
        let mut record = get(env, position.enrollment_id)?;
        require_current(&record, &roster)?;
        if record.actual_member_paid != record.refundable_paid || record.completed {
            return Err(Error::AccountingInvariant);
        }
        let mut member = profile(env, record.request.member.clone())?;
        release_schedule(env, &circle, &record, &mut member)?;
        record.status = EnrollmentStatus::Cancelled;
        record.ended_at = env.ledger().timestamp();
        record.refund_due = record.refundable_paid;
        roster.refund_due = roster
            .refund_due
            .checked_add(record.refund_due)
            .ok_or(Error::ArithmeticOverflow)?;
        save_profile(env, &member)?;
        save_record(env, &record)?;
        ended_event(env, &record);
    }
    roster.cancelled = true;
    roster.cancelled_at = env.ledger().timestamp();
    roster.cancelled_by = Some(by.clone());
    save_state(env, &roster)?;
    circle::maintain(env, circle_id.clone())?;
    UnderfilledCircleCancelled {
        circle_id,
        by,
        cancelled_at: roster.cancelled_at,
        enrolled_members: roster.slots.len(),
        vacant_slots: vacancies,
        refund_due: roster.refund_due,
    }
    .publish(env);
    Ok(roster)
}

// Derived cutoff enforcement does not depend on a timely cancellation call.
pub(crate) fn require_contributable(
    env: &Env,
    circle: &Circle,
    roster: &CircleEnrollment,
) -> Result<(), Error> {
    if roster.cancelled {
        return Err(Error::CircleCancelled);
    }
    let vacancies = circle
        .slots
        .len()
        .checked_sub(roster.slots.len())
        .ok_or(Error::AccountingInvariant)?;
    if env.ledger().timestamp() >= circle.calendar.join_cutoff && vacancies >= 3 {
        return Err(Error::CircleUnderfilled);
    }
    Ok(())
}

pub(crate) fn require_current(record: &Enrollment, roster: &CircleEnrollment) -> Result<(), Error> {
    if record.status != EnrollmentStatus::Enrolled || roster.cancelled {
        return Err(Error::EnrollmentInactive);
    }
    let occupant = roster
        .slots
        .get(record.request.slot)
        .ok_or(Error::EnrollmentInactive)?;
    if occupant.member != record.request.member || occupant.enrollment_id != record.id {
        return Err(Error::EnrollmentInactive);
    }
    Ok(())
}

pub(crate) fn remove_due(member: &mut MemberProfile, deadline: u64) -> Result<(), Error> {
    let count = member
        .unpaid_deadlines
        .get(deadline)
        .ok_or(Error::AccountingInvariant)?;
    if count == 0 {
        return Err(Error::AccountingInvariant);
    }
    if count == 1 {
        member.unpaid_deadlines.remove(deadline);
    } else {
        member.unpaid_deadlines.set(deadline, count - 1);
    }
    Ok(())
}

pub(crate) fn save_record(env: &Env, record: &Enrollment) -> Result<(), Error> {
    let key = StorageKey::EnrollmentRecord(record.id.clone());
    env.storage().persistent().set(&key, record);
    extend_key(env, &key);
    Ok(())
}

pub(crate) fn save_profile(env: &Env, member: &MemberProfile) -> Result<(), Error> {
    let key = StorageKey::EnrollmentMember(member.member.clone());
    env.storage().persistent().set(&key, member);
    extend_key(env, &key);
    Ok(())
}

pub(crate) fn save_state(env: &Env, roster: &CircleEnrollment) -> Result<(), Error> {
    if [
        roster.member_paid_cash,
        roster.escrow_cash,
        roster.refund_due,
        roster.refunds_paid,
        roster.payout_cash,
        roster.fees_collected,
        roster.rewards_funded,
    ]
    .iter()
    .any(|amount| *amount < 0)
    {
        return Err(Error::AccountingInvariant);
    }
    let allocated = roster
        .escrow_cash
        .checked_add(roster.payout_cash)
        .and_then(|v| v.checked_add(roster.fees_collected))
        .and_then(|v| v.checked_add(roster.refunds_paid))
        .ok_or(Error::ArithmeticOverflow)?;
    let funded = roster
        .member_paid_cash
        .checked_add(roster.rewards_funded)
        .ok_or(Error::ArithmeticOverflow)?;
    if allocated != funded || roster.refund_due < 0 || roster.refund_due > roster.escrow_cash {
        return Err(Error::AccountingInvariant);
    }
    for (period, amount) in roster.pending_rewards.iter() {
        if period == 0 || period > 12 || amount <= 0 {
            return Err(Error::AccountingInvariant);
        }
    }
    let key = StorageKey::EnrollmentCircle(roster.circle_id.clone());
    env.storage().persistent().set(&key, roster);
    extend_key(env, &key);
    Ok(())
}

// Bounded maintenance of one enrollment, its member aggregate, and its circle.
// Receipts are embedded in this record (at most twelve), never temporary data.
pub fn maintain(env: &Env, id: BytesN<32>) -> Result<(), Error> {
    let record = get(env, id.clone())?;
    let member_key = StorageKey::EnrollmentMember(record.request.member.clone());
    let roster_key = StorageKey::EnrollmentCircle(record.request.circle_id.clone());
    if !env.storage().persistent().has(&member_key) || !env.storage().persistent().has(&roster_key)
    {
        return Err(Error::AccountingInvariant);
    }
    extend_key(env, &StorageKey::EnrollmentRecord(id));
    extend_key(env, &member_key);
    extend_key(env, &roster_key);
    circle::maintain(env, record.request.circle_id)
}

pub(crate) fn maintain_state(env: &Env, roster: &CircleEnrollment) -> Result<(), Error> {
    extend_key(env, &StorageKey::EnrollmentCircle(roster.circle_id.clone()));
    circle::maintain(env, roster.circle_id.clone())
}

pub(crate) fn add_pending_reward(
    roster: &mut CircleEnrollment,
    period: u32,
    amount: i128,
) -> Result<(), Error> {
    if amount < 0 {
        return Err(Error::AccountingInvariant);
    }
    if amount > 0 {
        let pending = roster.pending_rewards.get(period).unwrap_or(0i128);
        roster.pending_rewards.set(
            period,
            pending
                .checked_add(amount)
                .ok_or(Error::ArithmeticOverflow)?,
        );
    }
    Ok(())
}

fn release_schedule(
    env: &Env,
    circle: &Circle,
    record: &Enrollment,
    member: &mut MemberProfile,
) -> Result<(), Error> {
    let terms = slot_terms(circle, record.request.slot)?;
    for dates in circle.calendar.rounds.iter() {
        let installment = schedule::installment_from_terms(&terms, dates.period)?;
        let month_id = month_key(dates.nominal_year, dates.nominal_month)?;
        if let Some(mut reservation) = member.months.get(month_id) {
            reservation.amount = reservation
                .amount
                .checked_sub(installment.member_amount)
                .ok_or(Error::ArithmeticOverflow)?;
            if reservation.amount < 0 {
                return Err(Error::AccountingInvariant);
            }
            if reservation.amount == 0 {
                member.months.remove(month_id);
            } else {
                member.months.set(month_id, reservation);
            }
        } else if month_end(dates.nominal_year, dates.nominal_month)? > env.ledger().timestamp() {
            return Err(Error::AccountingInvariant);
        }
        if !crate::obligation::get(env, record.id.clone(), dates.period)?.deadline_cleared {
            remove_due(member, dates.contribution_deadline)?;
        }
    }
    Ok(())
}

fn slot_terms(circle: &Circle, slot: u32) -> Result<crate::SlotTerms, Error> {
    if slot == 0 {
        return Err(Error::InvalidSlot);
    }
    circle.slots.get(slot - 1).ok_or(Error::InvalidSlot)
}

fn month_key(year: u32, month: u32) -> Result<u32, Error> {
    year.checked_mul(12)
        .and_then(|v| v.checked_add(month))
        .and_then(|v| v.checked_sub(1))
        .ok_or(Error::ArithmeticOverflow)
}

fn month_end(year: u32, month: u32) -> Result<u64, Error> {
    // Also supports the last nominal month in the plan's Gregorian range.
    if month == 12 && year == 9999 {
        return calendar::timestamp(&calendar::CalendarDate {
            year,
            month,
            day: 31,
        })?
        .checked_add(86_400)
        .ok_or(Error::ArithmeticOverflow);
    }
    calendar::timestamp(&calendar::CalendarDate {
        year: if month == 12 { year + 1 } else { year },
        month: if month == 12 { 1 } else { month + 1 },
        day: 1,
    })
}

fn ended_event(env: &Env, record: &Enrollment) {
    EnrollmentEnded {
        enrollment_id: record.id.clone(),
        member: record.request.member.clone(),
        circle_id: record.request.circle_id.clone(),
        status: (record.status).into_val(env),
        ended_at: record.ended_at,
        refund_due: record.refund_due,
    }
    .publish(env);
}

fn extend_key(env: &Env, key: &StorageKey) {
    let target = env.storage().max_ttl();
    env.storage()
        .persistent()
        .extend_ttl(key, target / 2, target);
    env.storage().instance().extend_ttl(target / 2, target);
}
