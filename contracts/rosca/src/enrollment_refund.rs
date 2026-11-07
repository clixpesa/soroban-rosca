//! Whole, member-authorized settlement of protected enrollment refunds.
//!
//! These refunds arise only from allowed exits or mandatory cancellation. They
//! are already backed by refund escrow and are independent of default-refund
//! funding groups. A stored enrollment identity is the permanent retry key.

use soroban_sdk::{contracttype, Address, BytesN, Env};

use crate::{
    asset,
    enrollment::{self, EnrollmentStatus},
    reserve, Error,
};

crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnrollmentRefund {
    pub enrollment_id: BytesN<32>,
    pub circle_id: BytesN<32>,
    pub member: Address,
    pub token: Address,
    pub amount: i128,
    pub settled_at: u64,
}}

#[contracttype]
#[derive(Clone)]
enum StorageKey {
    EnrollmentRefund(BytesN<32>),
}

pub struct EnrollmentRefundSettled {
    pub enrollment_id: BytesN<32>,

    pub circle_id: BytesN<32>,

    pub member: Address,
    pub token: Address,
    pub amount: i128,
    pub settled_at: u64,
}
impl EnrollmentRefundSettled {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "enrollment_refund_settled",
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.enrollment_id, env),
                soroban_sdk::IntoVal::into_val(&self.circle_id, env),
                soroban_sdk::IntoVal::into_val(&self.member, env)
            ],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.token, env),
                soroban_sdk::IntoVal::into_val(&self.amount, env),
                soroban_sdk::IntoVal::into_val(&self.settled_at, env)
            ],
        );
    }
}

// Settle only the recorded member's whole exit/cancellation refund. Neither
// recipient, amount nor token can be supplied or redirected by the caller.
// Authentication is required even when returning a historical receipt.
pub fn claim(env: &Env, id: BytesN<32>) -> Result<EnrollmentRefund, Error> {
    let mut record = enrollment::get(env, id.clone())?;
    record.request.member.require_auth();
    let key = StorageKey::EnrollmentRefund(id.clone());
    if let Some(receipt) = env.storage().persistent().get::<_, EnrollmentRefund>(&key) {
        maintain(env, id)?;
        return Ok(receipt);
    }

    if !matches!(
        record.status,
        EnrollmentStatus::Exited | EnrollmentStatus::Cancelled
    ) {
        return Err(Error::EnrollmentInactive);
    }
    let mut roster = enrollment::state(env, record.request.circle_id.clone())?;
    let amount = record.refund_due;
    if amount < 0
        || record.refundable_paid < 0
        || record.refund_paid != 0
        || record.completed
        || record.actual_member_paid
            != record
                .refundable_paid
                .checked_add(record.refund_paid)
                .ok_or(Error::ArithmeticOverflow)?
        || amount != record.refundable_paid
        || roster.refund_due < amount
        || roster.escrow_cash < amount
        || (record.status == EnrollmentStatus::Cancelled && !roster.cancelled)
    {
        return Err(Error::AccountingInvariant);
    }

    let ledger = reserve::load_ledger(env)?;
    let next = if amount > 0 {
        ledger.settle_reserved_refund(amount)?
    } else {
        ledger.clone()
    };
    let receipt = EnrollmentRefund {
        enrollment_id: id,
        circle_id: record.request.circle_id.clone(),
        member: record.request.member.clone(),
        token: asset::get(env)?.token,
        amount,
        settled_at: env.ledger().timestamp(),
    };

    record.refund_due = 0;
    record.refundable_paid = 0;
    record.refund_paid = record
        .refund_paid
        .checked_add(amount)
        .ok_or(Error::ArithmeticOverflow)?;
    roster.refund_due = roster
        .refund_due
        .checked_sub(amount)
        .ok_or(Error::ArithmeticOverflow)?;
    roster.escrow_cash = roster
        .escrow_cash
        .checked_sub(amount)
        .ok_or(Error::ArithmeticOverflow)?;
    roster.refunds_paid = roster
        .refunds_paid
        .checked_add(amount)
        .ok_or(Error::ArithmeticOverflow)?;

    // No current-slot check belongs here: an exited slot may already have a new
    // occupant. The liability remains bound to this historical enrollment.
    // Any failure rolls back token movement and all storage changes atomically.
    if amount > 0 {
        reserve::send_reserved_refund(env, &receipt.member, amount, &ledger, &next)?;
    } else {
        reserve::require_backing(env, &ledger)?;
    }
    reserve::store_ledger(env, &next)?;
    enrollment::save_record(env, &record)?;
    enrollment::save_state(env, &roster)?;
    env.storage().persistent().set(&key, &receipt);
    maintain(env, receipt.enrollment_id.clone())?;
    EnrollmentRefundSettled {
        enrollment_id: receipt.enrollment_id.clone(),
        circle_id: receipt.circle_id.clone(),
        member: receipt.member.clone(),
        token: receipt.token.clone(),
        amount,
        settled_at: receipt.settled_at,
    }
    .publish(env);
    Ok(receipt)
}

// Read the permanent receipt, including a recorded zero-cash settlement.
// Reads alone do not extend its TTL.
pub fn get(env: &Env, id: BytesN<32>) -> Result<EnrollmentRefund, Error> {
    env.storage()
        .persistent()
        .get(&StorageKey::EnrollmentRefund(id))
        .ok_or(Error::EnrollmentRefundNotFound)
}

// Permissionless bounded maintenance of one receipt and its enrollment state.
// Archived persistent records must be restored; they cannot reset settlement.
pub fn maintain(env: &Env, id: BytesN<32>) -> Result<(), Error> {
    get(env, id.clone())?;
    let key = StorageKey::EnrollmentRefund(id.clone());
    let target = env.storage().max_ttl();
    env.storage()
        .persistent()
        .extend_ttl(&key, target / 2, target);
    enrollment::maintain(env, id)
}
