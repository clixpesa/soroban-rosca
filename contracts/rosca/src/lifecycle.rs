//! Eligible cutoff finalization and release of actual member escrow.
//! Activation neither funds vacant positions nor executes any slot payout.

use soroban_sdk::{contractevent, contracttype, Address, BytesN, Env, Map};

use crate::{circle, enrollment, reserve, schedule, Error, SlotEnrollment};

/// Immutable pool-owned vacancy schedule. Each period needs the full base
/// contribution, without self-paid service fees, rewards, or borrower debt.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoolPosition {
    pub slot: u32,
    pub payout_period: u32,
    pub payout_amount: i128,
    pub scheduled_funding: Map<u32, i128>,
}

/// Finalized actual membership and vacancies, separate from catalogue terms.
/// Funding figures are a historical activation snapshot, not a current balance.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CircleActivation {
    pub circle_id: BytesN<32>,
    pub join_cutoff: u64,
    pub activated_at: u64,
    pub activated_by: Address,
    pub actual_members: Map<u32, SlotEnrollment>,
    pub pool_positions: Map<u32, PoolPosition>,
    pub released_member_cash: i128,
    pub pending_rewards: Map<u32, i128>,
}

#[contracttype]
#[derive(Clone)]
enum StorageKey {
    Activation(BytesN<32>),
}

#[contractevent]
pub struct CircleActivated {
    #[topic]
    pub circle_id: BytesN<32>,
    pub by: Address,
    pub join_cutoff: u64,
    pub activated_at: u64,
    pub enrolled_members: u32,
    pub pool_positions: Map<u32, PoolPosition>,
    pub released_member_cash: i128,
    pub pending_rewards: Map<u32, i128>,
}

#[contractevent]
pub struct EnrollmentEscrowReleased {
    #[topic]
    pub enrollment_id: BytesN<32>,
    #[topic]
    pub circle_id: BytesN<32>,
    pub member_cash: i128,
    pub payout_cash: i128,
    pub collected_fees: i128,
    pub pending_rewards: i128,
    pub released_at: u64,
}

/// Current administrator/operator finalizes once, at or after stored cutoff.
/// The at-most-twelve actual enrollments and their at-most-twelve receipts bound
/// this operation. No reserve buffer, assessment renewal, or future prefunding
/// is required. Exit/cancellation liabilities remain entirely in refund escrow.
pub fn activate(env: &Env, circle_id: BytesN<32>) -> Result<CircleActivation, Error> {
    let by = circle::operator(env)?;
    by.require_auth();
    if let Some(existing) = find(env, circle_id.clone()) {
        maintain(env, circle_id)?;
        return Ok(existing);
    }
    let circle = circle::get(env, circle_id.clone())?;
    let now = env.ledger().timestamp();
    if now < circle.calendar.join_cutoff {
        return Err(Error::EnrollmentStillOpen);
    }
    let mut roster = enrollment::state(env, circle_id.clone())?;
    enrollment::require_contributable(env, &circle, &roster)?;
    // Count only actual members before constructing pool-owned positions.
    let vacancies = circle
        .slots
        .len()
        .checked_sub(roster.slots.len())
        .ok_or(Error::AccountingInvariant)?;
    if vacancies > 2 {
        return Err(Error::CircleUnderfilled);
    }

    let ledger = reserve::load_ledger(env)?;
    reserve::require_backing(env, &ledger)?;
    let mut next = ledger.clone();
    let mut released_member_cash = 0i128;
    for (slot, position) in roster.slots.clone().iter() {
        let mut record = enrollment::get(env, position.enrollment_id)?;
        enrollment::require_current(&record, &roster)?;
        if record.request.circle_id != circle_id
            || record.request.slot != slot
            || record.refund_due != 0
            || record.refund_paid != 0
        {
            return Err(Error::AccountingInvariant);
        }
        let terms = circle.slots.get(slot - 1).ok_or(Error::InvalidSlot)?;
        let mut member_cash = 0i128;
        let mut payout_cash = 0i128;
        let mut fees = 0i128;
        let mut rewards = 0i128;
        for (period, receipt) in record.payments.iter() {
            if !receipt.refundable {
                continue;
            }
            let installment = schedule::installment_from_terms(&terms, period)?;
            if receipt.enrollment_id != record.id
                || receipt.circle_id != circle_id
                || receipt.member != record.request.member
                || receipt.slot != slot
                || receipt.period != period
                || receipt.installment != installment
                || receipt.paid_at >= circle.calendar.join_cutoff
            {
                return Err(Error::AccountingInvariant);
            }
            next = next.release_member_escrow(&installment)?;
            member_cash = add(member_cash, installment.member_amount)?;
            payout_cash = add(
                payout_cash,
                installment
                    .base_amount
                    .checked_sub(installment.reward_amount)
                    .ok_or(Error::AccountingInvariant)?,
            )?;
            fees = add(fees, installment.fee_amount)?;
            rewards = add(rewards, installment.reward_amount)?;
            enrollment::add_pending_reward(&mut roster, period, installment.reward_amount)?;
        }
        if member_cash != record.refundable_paid {
            return Err(Error::AccountingInvariant);
        }
        record.refundable_paid = 0;
        roster.escrow_cash = subtract(roster.escrow_cash, member_cash)?;
        roster.payout_cash = add(roster.payout_cash, payout_cash)?;
        roster.fees_collected = add(roster.fees_collected, fees)?;
        released_member_cash = add(released_member_cash, member_cash)?;
        enrollment::save_record(env, &record)?;
        if member_cash > 0 {
            EnrollmentEscrowReleased {
                enrollment_id: record.id,
                circle_id: circle_id.clone(),
                member_cash,
                payout_cash,
                collected_fees: fees,
                pending_rewards: rewards,
                released_at: now,
            }
            .publish(env);
        }
    }
    // All escrow left in this circle must belong to already-ended enrollments.
    if roster.escrow_cash != roster.refund_due {
        return Err(Error::AccountingInvariant);
    }
    let mut pool_positions = Map::new(env);
    for slot in 1..=circle.slots.len() {
        if roster.slots.contains_key(slot) {
            continue;
        }
        let terms = circle.slots.get(slot - 1).ok_or(Error::InvalidSlot)?;
        let mut scheduled_funding = Map::new(env);
        let mut total = 0i128;
        for round in circle.calendar.rounds.iter() {
            let amount = schedule::installment_from_terms(&terms, round.period)?.base_amount;
            scheduled_funding.set(round.period, amount);
            total = add(total, amount)?;
        }
        if total != circle.request.payout_amount {
            return Err(Error::AccountingInvariant);
        }
        pool_positions.set(
            slot,
            PoolPosition {
                slot,
                payout_period: slot,
                payout_amount: circle.request.payout_amount,
                scheduled_funding,
            },
        );
    }
    let activation = CircleActivation {
        circle_id: circle_id.clone(),
        join_cutoff: circle.calendar.join_cutoff,
        activated_at: now,
        activated_by: by.clone(),
        actual_members: roster.slots.clone(),
        pool_positions: pool_positions.clone(),
        released_member_cash,
        pending_rewards: roster.pending_rewards.clone(),
    };
    reserve::store_ledger(env, &next)?;
    enrollment::save_state(env, &roster)?;
    let key = StorageKey::Activation(circle_id.clone());
    env.storage().persistent().set(&key, &activation);
    maintain(env, circle_id.clone())?;
    CircleActivated {
        circle_id,
        by,
        join_cutoff: activation.join_cutoff,
        activated_at: now,
        enrolled_members: roster.slots.len(),
        pool_positions,
        released_member_cash,
        pending_rewards: activation.pending_rewards.clone(),
    }
    .publish(env);
    Ok(activation)
}

pub fn get(env: &Env, circle_id: BytesN<32>) -> Result<CircleActivation, Error> {
    find(env, circle_id).ok_or(Error::CircleNotActive)
}

pub fn maintain(env: &Env, circle_id: BytesN<32>) -> Result<(), Error> {
    let activation = get(env, circle_id.clone())?;
    let target = env.storage().max_ttl();
    env.storage().persistent().extend_ttl(
        &StorageKey::Activation(circle_id.clone()),
        target / 2,
        target,
    );
    for position in activation.actual_members.values().iter() {
        enrollment::maintain(env, position.enrollment_id)?;
    }
    enrollment::maintain_state(env, &enrollment::state(env, circle_id)?)
}

fn find(env: &Env, circle_id: BytesN<32>) -> Option<CircleActivation> {
    env.storage()
        .persistent()
        .get(&StorageKey::Activation(circle_id))
}

fn add(balance: i128, amount: i128) -> Result<i128, Error> {
    balance.checked_add(amount).ok_or(Error::ArithmeticOverflow)
}

fn subtract(balance: i128, amount: i128) -> Result<i128, Error> {
    let remaining = balance
        .checked_sub(amount)
        .ok_or(Error::ArithmeticOverflow)?;
    if remaining < 0 {
        return Err(Error::AccountingInvariant);
    }
    Ok(remaining)
}
