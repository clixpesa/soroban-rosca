//! Complete, cursor-bounded deadline discovery and uniquely encumbered funding.
use crate::{circle, enrollment, lifecycle, obligation, reserve, schedule, Error};
use soroban_sdk::{contracttype, BytesN, Env};

crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DueCircle {
    pub circle_id: BytesN<32>,
    pub period: u32,
}}
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FundingGroup {
    pub deadline: u64,
    pub created_at: u64,
    pub payout_at: u64,
    pub count: u32,
    pub cursor: u32,
    pub funded_circles: u32,
    pub required: i128,
    pub pool_required: i128,
    pub reserved: i128,
    pub settled: i128,
    pub complete: bool,
}}
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GroupFundingStatus {
    pub group: FundingGroup,
    pub refunds: soroban_sdk::Vec<crate::refunds::RefundBatch>,
    pub snapshot_complete: bool,
    pub total_required: i128,
    pub remaining_pool_required: i128,
    pub shortfall: i128,
    pub fully_funded: bool,
}}
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CircleFunding {
    pub deadline: u64,
    pub circle_id: BytesN<32>,
    pub period: u32,
    pub required: i128,
    pub pool_needed: i128,
    pub funded: bool,
    pub cancelled: bool,
    pub advances: i128,
    pub subsidies: i128,
    pub vacancies: i128,
}}
#[contracttype]
#[derive(Clone)]
enum Key {
    Count(u64),
    Due(u64, u32),
    Group(u64),
    Funding(BytesN<32>, u32),
    CircleCount,
    CircleAt(u32),
}
pub struct FundingProgress {
    pub deadline: u64,
    pub complete: bool,
    pub required: i128,
    pub pool_required: i128,
    pub shortfall: i128,
    pub original_payout_at: u64,
}
impl FundingProgress {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "funding_progress",
            soroban_sdk::vec![env, soroban_sdk::IntoVal::into_val(&self.deadline, env)],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.complete, env),
                soroban_sdk::IntoVal::into_val(&self.required, env),
                soroban_sdk::IntoVal::into_val(&self.pool_required, env),
                soroban_sdk::IntoVal::into_val(&self.shortfall, env),
                soroban_sdk::IntoVal::into_val(&self.original_payout_at, env)
            ],
        );
    }
}

pub struct CoverageRecorded {
    pub circle_id: BytesN<32>,
    pub period: u32,
    pub advances: i128,
    pub subsidies: i128,
    pub vacancies: i128,
}
impl CoverageRecorded {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "coverage_recorded",
            soroban_sdk::vec![env, soroban_sdk::IntoVal::into_val(&self.circle_id, env)],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.period, env),
                soroban_sdk::IntoVal::into_val(&self.advances, env),
                soroban_sdk::IntoVal::into_val(&self.subsidies, env),
                soroban_sdk::IntoVal::into_val(&self.vacancies, env)
            ],
        );
    }
}

pub(crate) fn register(env: &Env, c: &crate::Circle) -> Result<(), Error> {
    let n: u32 = env
        .storage()
        .persistent()
        .get(&Key::CircleCount)
        .unwrap_or(0);
    put(env, &Key::CircleAt(n), &c.id);
    put(
        env,
        &Key::CircleCount,
        &n.checked_add(1).ok_or(Error::ArithmeticOverflow)?,
    );
    for round in c.calendar.rounds.iter() {
        let n = count(env, round.contribution_deadline);
        put(
            env,
            &Key::Due(round.contribution_deadline, n),
            &DueCircle {
                circle_id: c.id.clone(),
                period: round.period,
            },
        );
        put(
            env,
            &Key::Count(round.contribution_deadline),
            &n.checked_add(1).ok_or(Error::ArithmeticOverflow)?,
        );
    }
    Ok(())
}
pub fn circle_count(env: &Env) -> u32 {
    env.storage()
        .persistent()
        .get(&Key::CircleCount)
        .unwrap_or(0)
}
pub fn circle_at(env: &Env, index: u32) -> Result<BytesN<32>, Error> {
    env.storage()
        .persistent()
        .get(&Key::CircleAt(index))
        .ok_or(Error::CircleNotFound)
}
pub fn count(env: &Env, deadline: u64) -> u32 {
    env.storage()
        .persistent()
        .get(&Key::Count(deadline))
        .unwrap_or(0)
}
pub fn due(env: &Env, deadline: u64, index: u32) -> Result<DueCircle, Error> {
    env.storage()
        .persistent()
        .get(&Key::Due(deadline, index))
        .ok_or(Error::GroupNotFound)
}
pub fn get(env: &Env, deadline: u64) -> Result<FundingGroup, Error> {
    env.storage()
        .persistent()
        .get(&Key::Group(deadline))
        .ok_or(Error::GroupNotFound)
}
pub fn funding(env: &Env, circle: BytesN<32>, period: u32) -> Result<CircleFunding, Error> {
    env.storage()
        .persistent()
        .get(&Key::Funding(circle, period))
        .ok_or(Error::GroupIncomplete)
}

// Discover a fixed, complete onchain deadline index, never a caller-picked list.
pub fn discover(env: &Env, deadline: u64, limit: u32) -> Result<FundingGroup, Error> {
    circle::operator(env)?.require_auth();
    if env.ledger().timestamp() <= deadline {
        return Err(Error::DeadlineNotElapsed);
    }
    if limit == 0 || limit > 4 {
        return Err(Error::InvalidBatch);
    }
    let total = count(env, deadline);
    if total == 0 {
        return Err(Error::GroupNotFound);
    }
    let mut g = get(env, deadline).unwrap_or(FundingGroup {
        deadline,
        created_at: env.ledger().timestamp(),
        payout_at: deadline
            .checked_add(172800)
            .ok_or(Error::ArithmeticOverflow)?,
        count: total,
        cursor: 0,
        funded_circles: 0,
        required: 0,
        pool_required: 0,
        reserved: 0,
        settled: 0,
        complete: false,
    });
    if g.count != total {
        return Err(Error::AccountingInvariant);
    }
    for _ in 0..limit {
        if g.cursor == g.count {
            break;
        }
        let item = due(env, deadline, g.cursor)?;
        let c = circle::get(env, item.circle_id.clone())?;
        let roster = enrollment::state(env, c.id.clone())?;
        let cancelled = roster.cancelled || c.slots.len() - roster.slots.len() >= 3;
        if cancelled && !roster.cancelled {
            enrollment::cancel_underfilled_authorized(env, c.id.clone(), circle::operator(env)?)?;
        }
        if !cancelled {
            lifecycle::activate_authorized(env, c.id.clone())?;
        }
        let need = if cancelled {
            0
        } else {
            circle_need(env, &c, item.period)?
        };
        let required = if cancelled {
            0
        } else {
            c.request.payout_amount
        };
        let f = CircleFunding {
            deadline,
            circle_id: c.id.clone(),
            period: item.period,
            required,
            pool_needed: need,
            funded: cancelled,
            cancelled,
            advances: 0,
            subsidies: 0,
            vacancies: 0,
        };
        g.required = add(g.required, required)?;
        g.pool_required = add(g.pool_required, need)?;
        if cancelled {
            g.funded_circles += 1;
        }
        put(env, &Key::Funding(c.id, item.period), &f);
        g.cursor += 1;
    }
    g.complete = g.cursor == g.count;
    save(env, &g);
    report(env, &g)?;
    Ok(g)
}
fn circle_need(env: &Env, c: &crate::Circle, period: u32) -> Result<i128, Error> {
    let a = lifecycle::get(env, c.id.clone())?;
    let mut need = 0;
    for slot in 1..=c.slots.len() {
        if let Some(pos) = a.actual_members.get(slot) {
            crate::formal_default::catch_up(env, pos.enrollment_id.clone())?;
            let o = obligation::get(env, pos.enrollment_id, period)?;
            need = add(
                need,
                o.principal_due - o.principal_paid - o.principal_covered + o.principal_recovered,
            )?;
            need = add(need, o.promised_discount - o.discount_funded)?;
        } else {
            need = add(
                need,
                schedule::installment_from_terms(
                    &c.slots.get(slot - 1).ok_or(Error::InvalidSlot)?,
                    period,
                )?
                .base_amount,
            )?;
        }
    }
    Ok(need)
}
// One bounded circle reservation; no settlement is permitted until all circles
// in the complete group are reserved. Existing commitments stay encumbered.
pub fn fund(env: &Env, deadline: u64, index: u32) -> Result<FundingGroup, Error> {
    circle::operator(env)?.require_auth();
    let mut g = get(env, deadline)?;
    if !g.complete {
        return Err(Error::GroupIncomplete);
    }
    let item = due(env, deadline, index)?;
    let mut f = funding(env, item.circle_id.clone(), item.period)?;
    if f.funded {
        return Ok(g);
    }
    let c = circle::get(env, item.circle_id)?;
    let need = circle_need(env, &c, item.period)?;
    g.pool_required = sub(g.pool_required, f.pool_needed)?;
    g.pool_required = add(g.pool_required, need)?;
    f.pool_needed = need;
    let ledger = reserve::load_ledger(env)?;
    reserve::require_backing(env, &ledger)?;
    if ledger.snapshot().pool_cash < need {
        put(env, &Key::Funding(c.id, item.period), &f);
        save(env, &g);
        report(env, &g)?;
        return Ok(g);
    }
    let mut next = ledger.clone();
    let a = lifecycle::get(env, c.id.clone())?;
    for slot in 1..=c.slots.len() {
        if let Some(pos) = a.actual_members.get(slot) {
            let mut o = obligation::get(env, pos.enrollment_id, item.period)?;
            let advance =
                o.principal_due - o.principal_paid - o.principal_covered + o.principal_recovered;
            if advance > 0 {
                if o.principal_replaced > 0 {
                    next = next.move_pool_to_payout(advance)?;
                } else {
                    next = next.advance_to_payout(advance)?;
                }
                o.principal_covered = add(o.principal_covered, advance)?;
                f.advances = add(f.advances, advance)?;
            }
            let reward = o.promised_discount - o.discount_funded;
            if reward > 0 {
                next = next.apply_reward(reward)?;
                o.discount_funded = add(o.discount_funded, reward)?;
                f.subsidies = add(f.subsidies, reward)?;
            }
            let fee = o.remaining_fee()? - o.fee_recorded;
            if fee > 0 {
                next = next.record_unpaid_fee(fee)?;
                o.fee_recorded += fee;
            }
            obligation::save(env, &o)?;
        } else {
            let amount = schedule::installment_from_terms(
                &c.slots.get(slot - 1).ok_or(Error::InvalidSlot)?,
                item.period,
            )?
            .base_amount;
            next = next.move_pool_to_payout(amount)?;
            f.vacancies = add(f.vacancies, amount)?;
        }
    }
    reserve::store_ledger(env, &next)?;
    f.funded = true;
    g.funded_circles += 1;
    g.pool_required = sub(g.pool_required, need)?;
    g.reserved = add(g.reserved, f.required)?;
    CoverageRecorded {
        circle_id: c.id.clone(),
        period: item.period,
        advances: f.advances,
        subsidies: f.subsidies,
        vacancies: f.vacancies,
    }
    .publish(env);
    put(env, &Key::Funding(c.id, item.period), &f);
    save(env, &g);
    report(env, &g)?;
    Ok(g)
}
pub(crate) fn payment_received(
    env: &Env,
    circle: BytesN<32>,
    period: u32,
    principal: i128,
) -> Result<(), Error> {
    if let Ok(mut f) = funding(env, circle.clone(), period) {
        if !f.funded {
            let mut g = get(env, f.deadline)?;
            f.pool_needed = sub(f.pool_needed, principal)?;
            g.pool_required = sub(g.pool_required, principal)?;
            put(env, &Key::Funding(circle, period), &f);
            save(env, &g);
        }
    }
    Ok(())
}
pub(crate) fn require_funded(env: &Env, deadline: u64) -> Result<FundingGroup, Error> {
    let g = circles_funded(env, deadline)?;
    crate::refunds::require_normal_ready(env, deadline)?;
    Ok(g)
}
pub(crate) fn circles_funded(env: &Env, deadline: u64) -> Result<FundingGroup, Error> {
    let g = get(env, deadline)?;
    if !g.complete || g.funded_circles != g.count || g.pool_required != 0 {
        return Err(Error::GroupUnderfunded);
    }
    reserve::require_backing(env, &reserve::load_ledger(env)?)?;
    Ok(g)
}
pub(crate) fn record_settlement(env: &Env, deadline: u64, amount: i128) -> Result<(), Error> {
    let mut g = get(env, deadline)?;
    g.settled = add(g.settled, amount)?;
    if g.settled > g.reserved {
        return Err(Error::AccountingInvariant);
    }
    save(env, &g);
    Ok(())
}
pub fn status(env: &Env, deadline: u64) -> Result<GroupFundingStatus, Error> {
    let group = get(env, deadline)?;
    let refunds = match crate::refunds::get(env, crate::refunds::RefundBatchKey::Normal(deadline)) {
        Ok(batch) => Some(batch),
        Err(Error::RefundBatchNotFound) => None,
        Err(e) => return Err(e),
    };
    let snapshot_complete = group.complete
        && refunds.as_ref().map_or(false, |b| {
            b.stage == crate::refunds::RefundDiscoveryStage::Complete
        });
    let mut total_required = group.required;
    let mut remaining_pool_required = group.pool_required;
    if let Some(ref b) = refunds {
        total_required = add(total_required, sub(b.required, b.cancelled)?)?;
        remaining_pool_required = add(
            remaining_pool_required,
            sub(sub(b.required, b.cancelled)?, b.reserved)?,
        )?;
    }
    let shortfall = (remaining_pool_required - reserve::accounting(env)?.pool_cash).max(0);
    let fully_funded =
        snapshot_complete && group.funded_circles == group.count && remaining_pool_required == 0;
    let mut refund_list = soroban_sdk::Vec::new(env);
    if let Some(b) = refunds {
        refund_list.push_back(b);
    }
    Ok(GroupFundingStatus {
        group,
        refunds: refund_list,
        snapshot_complete,
        total_required,
        remaining_pool_required,
        shortfall,
        fully_funded,
    })
}
fn report(env: &Env, g: &FundingGroup) -> Result<(), Error> {
    let s = status(env, g.deadline)?;
    FundingProgress {
        deadline: g.deadline,
        complete: s.snapshot_complete,
        required: s.total_required,
        pool_required: s.remaining_pool_required,
        shortfall: s.shortfall,
        original_payout_at: g.payout_at,
    }
    .publish(env);
    Ok(())
}

pub(crate) fn save(env: &Env, g: &FundingGroup) {
    put(env, &Key::Group(g.deadline), g)
}
pub(crate) fn put<
    K: soroban_sdk::IntoVal<Env, soroban_sdk::Val>,
    V: soroban_sdk::IntoVal<Env, soroban_sdk::Val>,
>(
    env: &Env,
    k: &K,
    v: &V,
) {
    env.storage().persistent().set(k, v);
    let ttl = env.storage().max_ttl();
    env.storage().persistent().extend_ttl(k, ttl / 2, ttl);
}
fn add(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_add(b).ok_or(Error::ArithmeticOverflow)
}
fn sub(a: i128, b: i128) -> Result<i128, Error> {
    let n = a.checked_sub(b).ok_or(Error::ArithmeticOverflow)?;
    if n < 0 {
        Err(Error::AccountingInvariant)
    } else {
        Ok(n)
    }
}

// One index item and its group, without financial mutation.
pub fn maintain(env: &Env, deadline: u64, index: u32) -> Result<(), Error> {
    get(env, deadline)?;
    let item = due(env, deadline, index)?;
    let ttl = env.storage().max_ttl();
    for key in [
        Key::Group(deadline),
        Key::Count(deadline),
        Key::Due(deadline, index),
    ] {
        env.storage().persistent().extend_ttl(&key, ttl / 2, ttl);
    }
    let key = Key::Funding(item.circle_id.clone(), item.period);
    if env.storage().persistent().has(&key) {
        env.storage().persistent().extend_ttl(&key, ttl / 2, ttl);
    }
    circle::maintain(env, item.circle_id)
}
pub fn maintain_index(env: &Env, index: u32) -> Result<(), Error> {
    let id = circle_at(env, index)?;
    let ttl = env.storage().max_ttl();
    for key in [Key::CircleAt(index), Key::CircleCount] {
        env.storage().persistent().extend_ttl(&key, ttl / 2, ttl);
    }
    circle::maintain(env, id)
}
