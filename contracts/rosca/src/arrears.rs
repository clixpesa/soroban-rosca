//! Economic-time arrears episodes. Catch up before changing member obligations.
//!
//! The stored circle schedule bounds deadline work to twelve entries; a daily
//! charge episode is capped at thirty entries. Charge due times are economic
//! timestamps, independent of the transaction that materializes them.

use soroban_sdk::{contracttype, Address, BytesN, Env, Vec};

use crate::{
    access, circle,
    enrollment::{self, Enrollment, EnrollmentStatus},
    obligation, Circle, Error,
};

pub const DAY_SECONDS: u64 = 86_400;
pub const DEFAULT_SECONDS: u64 = 90 * DAY_SECONDS;

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EpisodeStatus {
    Open,
    Cured,
    Converted,
}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChargeKind {
    Penalty,
    DailyFee,
}

crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArrearsCharge {
    pub episode: u32,
    pub kind: ChargeKind,
    // For stable same-time ordering, penalty precedes daily fee, then ordinal.
    pub ordinal: u32,
    pub due_at: u64,
    pub amount: i128,
    pub paid: i128,
    // An actual-cash refund credit can extinguish a charge once at default.
    pub offset: i128,
}}

crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArrearsEpisode {
    pub number: u32,
    pub status: EpisodeStatus,
    pub first_missed_at: u64,
    pub default_at: u64,
    pub last_missed_period: u32,
    pub last_period_missed: bool,
    pub penalty_assessments: u32,
    // Numerator modulo 100, retained across assessments in this episode.
    pub penalty_carry: i128,
    pub suspended: bool,
    pub daily_base: i128,
    pub daily_starts_at: u64,
    pub daily_days: u32,
    pub daily_carry: i128,
    pub resolved_at: u64,
}}

crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArrearsState {
    pub enrollment_id: BytesN<32>,
    pub processed_periods: u32,
    pub episodes: Vec<ArrearsEpisode>,
    pub charges: Vec<ArrearsCharge>,
    pub default_finalized: bool,
    pub processed_at: u64,
}}

#[contracttype]
#[derive(Clone)]
enum StorageKey {
    Arrears(BytesN<32>),
    MemberArrears(Address),
}

pub struct MissedDeadlineAssessed {
    pub enrollment_id: BytesN<32>,
    pub episode: u32,
    pub period: u32,
    pub deadline: u64,
    pub installment_arrears: i128,
    pub penalty: i128,
    pub assessment: u32,
}
impl MissedDeadlineAssessed {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "missed_deadline_assessed",
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.enrollment_id, env)
            ],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.episode, env),
                soroban_sdk::IntoVal::into_val(&self.period, env),
                soroban_sdk::IntoVal::into_val(&self.deadline, env),
                soroban_sdk::IntoVal::into_val(&self.installment_arrears, env),
                soroban_sdk::IntoVal::into_val(&self.penalty, env),
                soroban_sdk::IntoVal::into_val(&self.assessment, env)
            ],
        );
    }
}

pub struct EnrollmentSuspended {
    pub enrollment_id: BytesN<32>,
    pub episode: u32,
    pub frozen_base: i128,
    pub daily_starts_at: u64,
    pub default_at: u64,
}
impl EnrollmentSuspended {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "enrollment_suspended",
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.enrollment_id, env)
            ],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.episode, env),
                soroban_sdk::IntoVal::into_val(&self.frozen_base, env),
                soroban_sdk::IntoVal::into_val(&self.daily_starts_at, env),
                soroban_sdk::IntoVal::into_val(&self.default_at, env)
            ],
        );
    }
}

pub struct DailyFeeAccrued {
    pub enrollment_id: BytesN<32>,
    pub episode: u32,
    pub from_day: u32,
    pub day: u32,
    pub due_at: u64,
    pub amount: i128,
}
impl DailyFeeAccrued {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "daily_fee_accrued",
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.enrollment_id, env)
            ],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.episode, env),
                soroban_sdk::IntoVal::into_val(&self.from_day, env),
                soroban_sdk::IntoVal::into_val(&self.day, env),
                soroban_sdk::IntoVal::into_val(&self.due_at, env),
                soroban_sdk::IntoVal::into_val(&self.amount, env)
            ],
        );
    }
}

pub struct ArrearsEpisodeCured {
    pub enrollment_id: BytesN<32>,
    pub episode: u32,
    pub cured_at: u64,
}
impl ArrearsEpisodeCured {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "arrears_episode_cured",
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.enrollment_id, env)
            ],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.episode, env),
                soroban_sdk::IntoVal::into_val(&self.cured_at, env)
            ],
        );
    }
}

impl ArrearsCharge {
    pub fn remaining(&self) -> Result<i128, Error> {
        let remaining = self
            .amount
            .checked_sub(self.paid)
            .and_then(|v| v.checked_sub(self.offset))
            .ok_or(Error::AccountingInvariant)?;
        if self.amount < 0 || self.paid < 0 || self.offset < 0 || remaining < 0 {
            return Err(Error::AccountingInvariant);
        }
        Ok(remaining)
    }
}

pub fn get(env: &Env, enrollment_id: BytesN<32>) -> Result<ArrearsState, Error> {
    // An unknown identity must not be confused with an enrollment without misses.
    enrollment::get(env, enrollment_id.clone())?;
    Ok(load(env, enrollment_id))
}

fn load(env: &Env, enrollment_id: BytesN<32>) -> ArrearsState {
    env.storage()
        .persistent()
        .get(&StorageKey::Arrears(enrollment_id.clone()))
        .unwrap_or(ArrearsState {
            enrollment_id,
            processed_periods: 0,
            episodes: Vec::new(env),
            charges: Vec::new(env),
            default_finalized: false,
            processed_at: 0,
        })
}

// Current-operator processing shares exactly the same internal financial path
// used before a payment or funding snapshot. It cannot alter any stored clock.
pub fn process(env: &Env, id: BytesN<32>) -> Result<ArrearsState, Error> {
    access::get(env)?.administrator_operator.require_auth();
    let record = enrollment::get(env, id)?;
    let circle = circle::get(env, record.request.circle_id.clone())?;
    let roster = enrollment::state(env, circle.id.clone())?;
    enrollment::require_current(&record, &roster)?;
    enrollment::require_contributable(env, &circle, &roster)?;
    catch_up(env, &record, &circle, env.ledger().timestamp())
}

// All cash-changing callers must invoke this before applying a new payment.
// The call is bounded by the immutable twelve-period schedule and daily cap.
pub(crate) fn catch_up(
    env: &Env,
    record: &Enrollment,
    circle: &Circle,
    now: u64,
) -> Result<ArrearsState, Error> {
    let mut state = load(env, record.id.clone());
    if state.default_finalized || record.status != EnrollmentStatus::Enrolled {
        return Ok(state);
    }
    if now < state.processed_at {
        return Err(Error::AccountingInvariant);
    }
    for round in circle.calendar.rounds.iter() {
        if round.period <= state.processed_periods {
            continue;
        }
        if now <= round.contribution_deadline {
            break;
        }
        if let Some(episode) = active_episode(&state) {
            if round.contribution_deadline > episode.default_at {
                break;
            }
        }
        let unpaid = obligation::get(env, record.id.clone(), round.period)?.remaining()?;
        if unpaid > 0 {
            if active_episode(&state).is_none() {
                let number = state
                    .episodes
                    .len()
                    .checked_add(1)
                    .ok_or(Error::ArithmeticOverflow)?;
                let default_at = round
                    .contribution_deadline
                    .checked_add(DEFAULT_SECONDS)
                    .ok_or(Error::ArithmeticOverflow)?;
                state.episodes.push_back(ArrearsEpisode {
                    number,
                    status: EpisodeStatus::Open,
                    first_missed_at: round.contribution_deadline,
                    default_at,
                    last_missed_period: 0,
                    last_period_missed: false,
                    penalty_assessments: 0,
                    penalty_carry: 0,
                    suspended: false,
                    daily_base: 0,
                    daily_starts_at: 0,
                    daily_days: 0,
                    daily_carry: 0,
                    resolved_at: 0,
                });
            }
            let mut episode = active_episode(&state).ok_or(Error::AccountingInvariant)?;
            let arrears = scheduled_overdue(env, record, circle, round.contribution_deadline)?;
            if episode.penalty_assessments < 2 {
                let (penalty, carry) = percentage(arrears, 3, episode.penalty_carry)?;
                episode.penalty_carry = carry;
                episode.penalty_assessments += 1;
                state.charges.push_back(ArrearsCharge {
                    episode: episode.number,
                    kind: ChargeKind::Penalty,
                    ordinal: episode.penalty_assessments,
                    due_at: round.contribution_deadline,
                    amount: penalty,
                    paid: 0,
                    offset: 0,
                });
                MissedDeadlineAssessed {
                    enrollment_id: record.id.clone(),
                    episode: episode.number,
                    period: round.period,
                    deadline: round.contribution_deadline,
                    installment_arrears: arrears,
                    penalty,
                    assessment: episode.penalty_assessments,
                }
                .publish(env);
            }
            let consecutive = episode.last_period_missed
                && episode.last_missed_period.checked_add(1) == Some(round.period);
            if consecutive && !episode.suspended {
                episode.suspended = true;
                episode.daily_base = arrears;
                episode.daily_starts_at = round.payout_at;
                EnrollmentSuspended {
                    enrollment_id: record.id.clone(),
                    episode: episode.number,
                    frozen_base: arrears,
                    daily_starts_at: round.payout_at,
                    default_at: episode.default_at,
                }
                .publish(env);
            }
            episode.last_missed_period = round.period;
            episode.last_period_missed = true;
            replace_episode(&mut state, episode)?;
        } else if let Some(mut episode) = active_episode(&state) {
            episode.last_period_missed = false;
            replace_episode(&mut state, episode)?;
        }
        state.processed_periods = round.period;
    }
    accrue_daily(env, &mut state, now)?;
    state.processed_at = now;
    save(env, &state)?;
    Ok(state)
}

// Sum scheduled balances at an economic boundary, including its own installment.
fn scheduled_overdue(
    env: &Env,
    record: &Enrollment,
    circle: &Circle,
    boundary: u64,
) -> Result<i128, Error> {
    let mut total = 0i128;
    for round in circle.calendar.rounds.iter() {
        if round.contribution_deadline > boundary {
            break;
        }
        total = total
            .checked_add(obligation::get(env, record.id.clone(), round.period)?.remaining()?)
            .ok_or(Error::ArithmeticOverflow)?;
    }
    Ok(total)
}

fn accrue_daily(env: &Env, state: &mut ArrearsState, now: u64) -> Result<(), Error> {
    let Some(mut episode) = active_episode(state) else {
        return Ok(());
    };
    if !episode.suspended {
        return Ok(());
    }
    let until = core::cmp::min(now, episode.default_at);
    let elapsed = until.saturating_sub(episode.daily_starts_at);
    let completed = core::cmp::min(elapsed / DAY_SECONDS, 30) as u32;
    let from_day = episode.daily_days + 1;
    let mut accrued = 0i128;
    for day in from_day..=completed {
        let (amount, carry) = percentage(episode.daily_base, 1, episode.daily_carry)?;
        episode.daily_carry = carry;
        let due_at = episode
            .daily_starts_at
            .checked_add(u64::from(day) * DAY_SECONDS)
            .ok_or(Error::ArithmeticOverflow)?;
        state.charges.push_back(ArrearsCharge {
            episode: episode.number,
            kind: ChargeKind::DailyFee,
            ordinal: day,
            due_at,
            amount,
            paid: 0,
            offset: 0,
        });
        accrued = accrued
            .checked_add(amount)
            .ok_or(Error::ArithmeticOverflow)?;
    }
    if completed >= from_day {
        DailyFeeAccrued {
            enrollment_id: state.enrollment_id.clone(),
            episode: episode.number,
            from_day,
            day: completed,
            due_at: episode.daily_starts_at + u64::from(completed) * DAY_SECONDS,
            amount: accrued,
        }
        .publish(env);
    }
    episode.daily_days = completed;
    replace_episode(state, episode)
}

pub fn outstanding(state: &ArrearsState) -> Result<i128, Error> {
    let mut total = 0i128;
    for charge in state.charges.iter() {
        total = total
            .checked_add(charge.remaining()?)
            .ok_or(Error::ArithmeticOverflow)?;
    }
    Ok(total)
}

// The caller has already allocated to overdue installments. Amount is exact:
// unused cash must never be silently retained or counted as a member payment.
pub(crate) fn allocate_charges(state: &mut ArrearsState, amount: i128) -> Result<(), Error> {
    allocate(state, amount, false)
}

// Default offsets extinguish receivables without inventing received token cash.
pub(crate) fn offset_charges(state: &mut ArrearsState, amount: i128) -> Result<(), Error> {
    allocate(state, amount, true)
}

fn allocate(state: &mut ArrearsState, amount: i128, offset: bool) -> Result<(), Error> {
    if amount < 0 || amount > outstanding(state)? {
        return Err(Error::InvalidAmount);
    }
    let mut remaining = amount;
    while remaining > 0 {
        let index = oldest_charge(state)?.ok_or(Error::AccountingInvariant)?;
        let mut charge = state.charges.get(index).ok_or(Error::AccountingInvariant)?;
        let applied = core::cmp::min(remaining, charge.remaining()?);
        if offset {
            charge.offset = charge
                .offset
                .checked_add(applied)
                .ok_or(Error::ArithmeticOverflow)?;
        } else {
            charge.paid = charge
                .paid
                .checked_add(applied)
                .ok_or(Error::ArithmeticOverflow)?;
        }
        state.charges.set(index, charge);
        remaining -= applied;
    }
    Ok(())
}

// Explicit ordering is also used by post-conversion cross-category allocation.
pub(crate) fn oldest_charge(state: &ArrearsState) -> Result<Option<u32>, Error> {
    let mut selected: Option<(u32, (u64, u32, u32, u32))> = None;
    for (index, charge) in state.charges.iter().enumerate() {
        if charge.remaining()? == 0 {
            continue;
        }
        let rank = match charge.kind {
            ChargeKind::Penalty => 1,
            ChargeKind::DailyFee => 2,
        };
        let key = (charge.due_at, rank, charge.episode, charge.ordinal);
        if selected
            .as_ref()
            .map_or(true, |(_, previous)| key < *previous)
        {
            selected = Some((index as u32, key));
        }
    }
    Ok(selected.map(|(index, _)| index))
}

pub(crate) fn maybe_cure(
    env: &Env,
    record: &Enrollment,
    circle: &Circle,
    state: &mut ArrearsState,
    now: u64,
) -> Result<bool, Error> {
    let Some(mut episode) = active_episode(state) else {
        return Ok(false);
    };
    if now > episode.default_at || outstanding(state)? != 0 {
        return Ok(false);
    }
    // Equality is on-time, so only strictly earlier deadlines are overdue.
    for round in circle.calendar.rounds.iter() {
        if round.contribution_deadline >= now {
            break;
        }
        if obligation::get(env, record.id.clone(), round.period)?.remaining()? > 0 {
            return Ok(false);
        }
    }
    episode.status = EpisodeStatus::Cured;
    episode.resolved_at = now;
    let number = episode.number;
    replace_episode(state, episode)?;
    save(env, state)?;
    ArrearsEpisodeCured {
        enrollment_id: record.id.clone(),
        episode: number,
        cured_at: now,
    }
    .publish(env);
    Ok(true)
}

pub fn active_episode(state: &ArrearsState) -> Option<ArrearsEpisode> {
    state
        .episodes
        .last()
        .filter(|episode| episode.status == EpisodeStatus::Open)
}

pub fn conversion_due(state: &ArrearsState, now: u64) -> bool {
    active_episode(state).map_or(false, |episode| now > episode.default_at)
}

pub(crate) fn mark_converted(state: &mut ArrearsState, cutoff: u64) -> Result<(), Error> {
    let mut episode = active_episode(state).ok_or(Error::AccountingInvariant)?;
    if episode.default_at != cutoff {
        return Err(Error::AccountingInvariant);
    }
    episode.status = EpisodeStatus::Converted;
    episode.resolved_at = cutoff;
    replace_episode(state, episode)?;
    state.default_finalized = true;
    Ok(())
}

pub(crate) fn blocked(env: &Env, id: BytesN<32>) -> Result<bool, Error> {
    let state = load(env, id);
    Ok(active_episode(&state).is_some() || outstanding(&state)? > 0)
}

// A charge-only episode still blocks new enrollment after its scheduled
// installment deadlines have been removed. This aggregate needs no history scan.
pub(crate) fn member_blocked(env: &Env, member: Address) -> bool {
    env.storage()
        .persistent()
        .get::<_, u32>(&StorageKey::MemberArrears(member))
        .unwrap_or(0)
        > 0
}

pub(crate) fn save(env: &Env, state: &ArrearsState) -> Result<(), Error> {
    if state.processed_periods > 12 || state.episodes.len() > 12 || state.charges.len() > 384 {
        return Err(Error::AccountingInvariant);
    }
    outstanding(state)?;
    let key = StorageKey::Arrears(state.enrollment_id.clone());
    let previous = load(env, state.enrollment_id.clone());
    let was_blocked = active_episode(&previous).is_some() || outstanding(&previous)? > 0;
    let is_blocked = active_episode(state).is_some() || outstanding(state)? > 0;
    let member = enrollment::get(env, state.enrollment_id.clone())?
        .request
        .member;
    let member_key = StorageKey::MemberArrears(member);
    let mut count = env
        .storage()
        .persistent()
        .get::<_, u32>(&member_key)
        .unwrap_or(0);
    if !was_blocked && is_blocked {
        count = count.checked_add(1).ok_or(Error::ArithmeticOverflow)?;
    } else if was_blocked && !is_blocked {
        count = count.checked_sub(1).ok_or(Error::AccountingInvariant)?;
    }
    env.storage().persistent().set(&member_key, &count);
    extend(env, &member_key);
    env.storage().persistent().set(&key, state);
    extend(env, &key);
    Ok(())
}

pub fn maintain(env: &Env, id: BytesN<32>) -> Result<(), Error> {
    let key = StorageKey::Arrears(id.clone());
    if !env.storage().persistent().has(&key) {
        return Err(Error::EnrollmentNotFound);
    }
    extend(env, &key);
    let member = enrollment::get(env, id)?.request.member;
    extend(env, &StorageKey::MemberArrears(member));
    Ok(())
}

fn extend(env: &Env, key: &StorageKey) {
    let target = env.storage().max_ttl();
    env.storage()
        .persistent()
        .extend_ttl(key, target / 2, target);
    env.storage().instance().extend_ttl(target / 2, target);
}

fn replace_episode(state: &mut ArrearsState, episode: ArrearsEpisode) -> Result<(), Error> {
    let index = episode
        .number
        .checked_sub(1)
        .ok_or(Error::AccountingInvariant)?;
    if index >= state.episodes.len() {
        return Err(Error::AccountingInvariant);
    }
    state.episodes.set(index, episode);
    Ok(())
}

// Cumulative category carry makes repeated processing invariant to rounding.
fn percentage(base: i128, rate: i128, carry: i128) -> Result<(i128, i128), Error> {
    if base < 0 || rate < 0 || !(0..100).contains(&carry) {
        return Err(Error::AccountingInvariant);
    }
    let numerator = base
        .checked_mul(rate)
        .and_then(|v| v.checked_add(carry))
        .ok_or(Error::ArithmeticOverflow)?;
    Ok((numerator / 100, numerator % 100))
}

#[cfg(test)]
#[path = "arrears_test.rs"]
mod test;
