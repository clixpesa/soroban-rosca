//! Stored, derived slot recipients and at-most-once whole-group settlement.
use crate::{circle, groups, lifecycle, reserve, Error};
use soroban_sdk::{contracttype, Address, BytesN, Env};
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PayoutSettlement {
    pub circle_id: BytesN<32>,
    pub period: u32,
    pub recipient: Option<Address>,
    pub amount: i128,
    pub scheduled_at: u64,
    pub executed_at: u64,
}
#[contracttype]
#[derive(Clone)]
enum Key {
    Payout(BytesN<32>, u32),
}
pub struct PayoutExecuted {
    pub circle_id: BytesN<32>,
    pub period: u32,
    pub recipient: Option<Address>,
    pub amount: i128,
    pub scheduled_at: u64,
    pub executed_at: u64,
}
impl PayoutExecuted {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "payout_executed",
            soroban_sdk::vec![env, soroban_sdk::IntoVal::into_val(&self.circle_id, env)],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.period, env),
                soroban_sdk::IntoVal::into_val(&self.recipient, env),
                soroban_sdk::IntoVal::into_val(&self.amount, env),
                soroban_sdk::IntoVal::into_val(&self.scheduled_at, env),
                soroban_sdk::IntoVal::into_val(&self.executed_at, env)
            ],
        );
    }
}

pub fn get(env: &Env, circle_id: BytesN<32>, period: u32) -> Result<PayoutSettlement, Error> {
    env.storage()
        .persistent()
        .get(&Key::Payout(circle_id, period))
        .ok_or(Error::PayoutNotFound)
}
pub fn execute(env: &Env, circle_id: BytesN<32>, period: u32) -> Result<PayoutSettlement, Error> {
    circle::operator(env)?.require_auth();
    if let Ok(receipt) = get(env, circle_id.clone(), period) {
        return Ok(receipt);
    }
    let c = circle::get(env, circle_id.clone())?;
    let dates = c
        .calendar
        .rounds
        .get(period.checked_sub(1).ok_or(Error::InvalidPeriod)?)
        .ok_or(Error::InvalidPeriod)?;
    if env.ledger().timestamp() < dates.payout_at {
        return Err(Error::PayoutNotDue);
    }
    let a = lifecycle::get(env, circle_id.clone())?;
    // Every member must be caught up before an old entitlement is used.
    for pos in a.actual_members.values().iter() {
        crate::formal_default::catch_up(env, pos.enrollment_id)?;
    }
    groups::require_funded(env, dates.contribution_deadline)?;
    let f = groups::funding(env, circle_id.clone(), period)?;
    if !f.funded || f.cancelled {
        return Err(Error::GroupUnderfunded);
    }
    let recipient = match a.actual_members.get(period) {
        Some(position) => match crate::formal_default::get(env, position.enrollment_id) {
            Ok(default) if default.pre_payout => None,
            Ok(_) | Err(Error::DefaultNotFound) => Some(position.member),
            Err(e) => return Err(e),
        },
        None => None,
    };
    let before = reserve::load_ledger(env)?;
    let next = if let Some(ref to) = recipient {
        let next = before.settle_payout(c.request.payout_amount)?;
        reserve::send_payout(env, to, c.request.payout_amount, &before, &next)?;
        next
    } else {
        reserve::require_backing(env, &before)?;
        before.recover_pool_payout(c.request.payout_amount)?
    };
    reserve::store_ledger(env, &next)?;
    groups::record_settlement(env, dates.contribution_deadline, c.request.payout_amount)?;
    let receipt = PayoutSettlement {
        circle_id: circle_id.clone(),
        period,
        recipient: recipient.clone(),
        amount: c.request.payout_amount,
        scheduled_at: dates.payout_at,
        executed_at: env.ledger().timestamp(),
    };
    groups::put(env, &Key::Payout(circle_id.clone(), period), &receipt);
    PayoutExecuted {
        circle_id,
        period,
        recipient,
        amount: receipt.amount,
        scheduled_at: receipt.scheduled_at,
        executed_at: receipt.executed_at,
    }
    .publish(env);
    Ok(receipt)
}

pub fn maintain(env: &Env, circle_id: BytesN<32>, period: u32) -> Result<(), Error> {
    get(env, circle_id.clone(), period)?;
    let ttl = env.storage().max_ttl();
    env.storage()
        .persistent()
        .extend_ttl(&Key::Payout(circle_id.clone(), period), ttl / 2, ttl);
    circle::maintain(env, circle_id)
}
