//! Fixed default-refund claims in complete normal or standalone funding groups.
//!
//! Discovery scans the stored circle registry before freezing the default claim
//! registry. Candidate routes are computed onchain, never a caller's list. A
//! single unfinished builder serializes snapshots; funded groups remain separate.
use crate::{circle, enrollment, formal_default, groups, reserve, Error};
use soroban_sdk::IntoVal;
use soroban_sdk::{contracttype, Address, BytesN, Env};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RefundBatchKey {
    Normal(u64),
    Standalone(BytesN<32>),
}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RefundDiscoveryStage {
    CatchUp,
    Plan,
    Assign,
    Complete,
    NormalAvailable,
}

crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefundBatch {
    pub key: RefundBatchKey,
    pub snapshot_at: u64,
    pub circle_count: u32,
    pub catch_up_cursor: u32,
    pub catch_up_slot: u32,
    pub default_count: u32,
    pub default_cursor: u32,
    pub candidate_cursor: u32,
    pub candidate_deadline: u64,
    pub planned_count: u32,
    pub assignment_cursor: u32,
    pub stage: RefundDiscoveryStage,
    // Nonzero means a standalone attempt proved a normal route is available.
    pub blocked_by_normal: u64,
    pub required: i128,
    pub reserved: i128,
    pub settled: i128,
    // Fixed historical requirements extinguished by authorized pre-benefit restoration.
    pub cancelled: i128,
    pub settled_claims: u32,
}}

crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefundAssignment {
    pub enrollment_id: BytesN<32>,
    pub batch: RefundBatchKey,
    pub index: u32,
    pub default_at: u64,
    pub amount: i128,
}}

crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DefaultRefundReceipt {
    pub enrollment_id: BytesN<32>,
    pub batch: RefundBatchKey,
    pub member: Address,
    pub amount: i128,
    pub default_at: u64,
    pub settled_at: u64,
}}

#[contracttype]
#[derive(Clone)]
enum Key {
    Batch(RefundBatchKey),
    Planned(RefundBatchKey, u32),
    Assignment(BytesN<32>),
    Settlement(BytesN<32>),
    Cancelled(BytesN<32>),
    ActiveBuilder,
}

pub struct DefaultRefundAssigned {
    pub enrollment_id: BytesN<32>,
    pub assignment: soroban_sdk::Val,
}
impl DefaultRefundAssigned {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "default_refund_assigned",
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.enrollment_id, env)
            ],
            soroban_sdk::vec![env, soroban_sdk::IntoVal::into_val(&self.assignment, env)],
        );
    }
}

pub struct RefundFundingProgress {
    pub batch: soroban_sdk::Val,
    pub stage: soroban_sdk::Val,
    pub required: i128,
    pub reserved: i128,
    pub shortfall: i128,
    pub blocked_by_normal: u64,
}
impl RefundFundingProgress {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "refund_funding_progress",
            soroban_sdk::Vec::<soroban_sdk::Val>::new(env),
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.batch, env),
                soroban_sdk::IntoVal::into_val(&self.stage, env),
                soroban_sdk::IntoVal::into_val(&self.required, env),
                soroban_sdk::IntoVal::into_val(&self.reserved, env),
                soroban_sdk::IntoVal::into_val(&self.shortfall, env),
                soroban_sdk::IntoVal::into_val(&self.blocked_by_normal, env)
            ],
        );
    }
}

pub struct DefaultRefundSettled {
    pub enrollment_id: BytesN<32>,

    pub member: Address,
    pub receipt: soroban_sdk::Val,
}
impl DefaultRefundSettled {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "default_refund_settled",
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.enrollment_id, env),
                soroban_sdk::IntoVal::into_val(&self.member, env)
            ],
            soroban_sdk::vec![env, soroban_sdk::IntoVal::into_val(&self.receipt, env)],
        );
    }
}

pub fn get(env: &Env, key: RefundBatchKey) -> Result<RefundBatch, Error> {
    env.storage()
        .persistent()
        .get(&Key::Batch(key))
        .ok_or(Error::RefundBatchNotFound)
}
pub fn assignment(env: &Env, enrollment_id: BytesN<32>) -> Result<RefundAssignment, Error> {
    env.storage()
        .persistent()
        .get(&Key::Assignment(enrollment_id))
        .ok_or(Error::RefundUnassigned)
}
pub fn receipt(env: &Env, enrollment_id: BytesN<32>) -> Result<DefaultRefundReceipt, Error> {
    env.storage()
        .persistent()
        .get(&Key::Settlement(enrollment_id))
        .ok_or(Error::RefundNotSettled)
}
pub fn settled(env: &Env, enrollment_id: BytesN<32>) -> bool {
    env.storage()
        .persistent()
        .has(&Key::Settlement(enrollment_id))
}
pub fn item(env: &Env, key: RefundBatchKey, index: u32) -> Result<BytesN<32>, Error> {
    env.storage()
        .persistent()
        .get(&Key::Planned(key, index))
        .ok_or(Error::RefundUnassigned)
}

pub fn discover_normal(env: &Env, deadline: u64, limit: u32) -> Result<RefundBatch, Error> {
    circle::operator(env)?.require_auth();
    let group = groups::get(env, deadline)?;
    if !group.complete {
        return Err(Error::GroupIncomplete);
    }
    discover(
        env,
        RefundBatchKey::Normal(deadline),
        group.created_at,
        limit,
    )
}
pub fn discover_standalone(env: &Env, id: BytesN<32>, limit: u32) -> Result<RefundBatch, Error> {
    circle::operator(env)?.require_auth();
    let key = RefundBatchKey::Standalone(id);
    let snapshot_at =
        get(env, key.clone()).map_or(env.ledger().timestamp(), |batch| batch.snapshot_at);
    discover(env, key, snapshot_at, limit)
}

fn discover(
    env: &Env,
    key: RefundBatchKey,
    snapshot_at: u64,
    limit: u32,
) -> Result<RefundBatch, Error> {
    if limit == 0 || limit > 4 {
        return Err(Error::InvalidBatch);
    }
    let mut batch = match get(env, key.clone()) {
        Ok(existing) => existing,
        Err(Error::RefundBatchNotFound) => RefundBatch {
            key: key.clone(),
            snapshot_at,
            circle_count: groups::circle_count(env),
            catch_up_cursor: 0,
            catch_up_slot: 1,
            default_count: 0,
            default_cursor: 0,
            candidate_cursor: 0,
            candidate_deadline: 0,
            planned_count: 0,
            assignment_cursor: 0,
            stage: RefundDiscoveryStage::CatchUp,
            blocked_by_normal: 0,
            required: 0,
            reserved: 0,
            settled: 0,
            cancelled: 0,
            settled_claims: 0,
        },
        Err(error) => return Err(error),
    };
    if matches!(
        batch.stage,
        RefundDiscoveryStage::Complete | RefundDiscoveryStage::NormalAvailable
    ) {
        maintain(env, key)?;
        return Ok(batch);
    }
    if let Some(active) = env
        .storage()
        .persistent()
        .get::<_, RefundBatchKey>(&Key::ActiveBuilder)
    {
        if active != key {
            return Err(Error::RefundDiscoveryBusy);
        }
    }
    put(env, &Key::ActiveBuilder, &key);
    for _ in 0..limit {
        match batch.stage {
            RefundDiscoveryStage::CatchUp => {
                if batch.catch_up_cursor == batch.circle_count {
                    batch.default_count = formal_default::count(env);
                    batch.stage = RefundDiscoveryStage::Plan;
                    continue;
                }
                let id = groups::circle_at(env, batch.catch_up_cursor)?;
                let roster = enrollment::state(env, id.clone())?;
                let capacity = circle::get(env, id)?.slots.len();
                if roster.cancelled || batch.catch_up_slot > capacity {
                    batch.catch_up_cursor += 1;
                    batch.catch_up_slot = 1;
                } else {
                    if let Some(member) = roster.slots.get(batch.catch_up_slot) {
                        formal_default::catch_up(env, member.enrollment_id)?;
                    }
                    batch.catch_up_slot += 1;
                }
            }
            RefundDiscoveryStage::Plan => {
                if batch.default_cursor == batch.default_count {
                    if matches!(key, RefundBatchKey::Standalone(_)) && batch.blocked_by_normal != 0
                    {
                        // No assignment was committed: another normal builder can
                        // now include every applicable unassigned matured claim.
                        batch.stage = RefundDiscoveryStage::NormalAvailable;
                        batch.required = 0;
                        batch.planned_count = 0;
                    } else {
                        batch.stage = RefundDiscoveryStage::Assign;
                    }
                    continue;
                }
                let id = formal_default::at(env, batch.default_cursor)?;
                let claim = formal_default::get(env, id.clone())?;
                if !eligible(env, &batch, &claim)? {
                    next_claim(&mut batch);
                    continue;
                }
                if batch.candidate_cursor < batch.circle_count {
                    let candidate = groups::circle_at(env, batch.candidate_cursor)?;
                    scan_candidate(env, &mut batch, &claim, candidate)?;
                    batch.candidate_cursor += 1;
                    continue;
                }
                let include = match key {
                    RefundBatchKey::Normal(deadline) => batch.candidate_deadline == deadline,
                    RefundBatchKey::Standalone(_) => {
                        if batch.candidate_deadline != 0 {
                            batch.blocked_by_normal =
                                earlier(batch.blocked_by_normal, batch.candidate_deadline);
                            false
                        } else {
                            true
                        }
                    }
                };
                if include {
                    put(env, &Key::Planned(key.clone(), batch.planned_count), &id);
                    batch.planned_count = batch
                        .planned_count
                        .checked_add(1)
                        .ok_or(Error::ArithmeticOverflow)?;
                    batch.required = add(batch.required, claim.refund_amount)?;
                }
                next_claim(&mut batch);
            }
            RefundDiscoveryStage::Assign => {
                if batch.assignment_cursor == batch.planned_count {
                    batch.stage = RefundDiscoveryStage::Complete;
                    continue;
                }
                let id = item(env, key.clone(), batch.assignment_cursor)?;
                if env.storage().persistent().has(&Key::Assignment(id.clone())) {
                    return Err(Error::AccountingInvariant);
                }
                let claim = formal_default::get(env, id.clone())?;
                let assignment = RefundAssignment {
                    enrollment_id: id.clone(),
                    batch: key.clone(),
                    index: batch.assignment_cursor,
                    default_at: claim.default_at,
                    amount: claim.refund_amount,
                };
                put(env, &Key::Assignment(id.clone()), &assignment);
                if formal_default::restored(env, id.clone()) {
                    batch.cancelled = add(batch.cancelled, assignment.amount)?;
                    put(env, &Key::Cancelled(id.clone()), &env.ledger().timestamp());
                }
                DefaultRefundAssigned {
                    enrollment_id: id,
                    assignment: (assignment).into_val(env),
                }
                .publish(env);
                batch.assignment_cursor += 1;
            }
            RefundDiscoveryStage::Complete | RefundDiscoveryStage::NormalAvailable => break,
        }
    }
    if matches!(
        batch.stage,
        RefundDiscoveryStage::Complete | RefundDiscoveryStage::NormalAvailable
    ) {
        env.storage().persistent().remove(&Key::ActiveBuilder);
    }
    save(env, &batch);
    report(env, &batch)?;
    Ok(batch)
}

fn next_claim(batch: &mut RefundBatch) {
    batch.default_cursor += 1;
    batch.candidate_cursor = 0;
    batch.candidate_deadline = 0;
}
fn eligible(
    env: &Env,
    batch: &RefundBatch,
    claim: &formal_default::DefaultRecord,
) -> Result<bool, Error> {
    if !claim.pre_payout
        || claim.refund_amount <= 0
        || claim.default_at >= batch.snapshot_at
        || formal_default::restored(env, claim.enrollment_id.clone())
        || env
            .storage()
            .persistent()
            .has(&Key::Assignment(claim.enrollment_id.clone()))
    {
        return Ok(false);
    }
    if let RefundBatchKey::Normal(deadline) = batch.key {
        if claim.default_at >= groups::get(env, deadline)?.payout_at {
            return Ok(false);
        }
    }
    Ok(true)
}
fn scan_candidate(
    env: &Env,
    batch: &mut RefundBatch,
    claim: &formal_default::DefaultRecord,
    id: BytesN<32>,
) -> Result<(), Error> {
    let circle = circle::get(env, id.clone())?;
    let roster = enrollment::state(env, id)?;
    // Actual enrollment determines an available normal payout route. A future
    // empty circle cannot postpone already matured refunds speculatively.
    if roster.cancelled || circle.slots.len() - roster.slots.len() >= 3 {
        return Ok(());
    }
    for round in circle.calendar.rounds.iter() {
        if round.payout_at <= claim.default_at {
            continue;
        }
        let candidate_key = RefundBatchKey::Normal(round.contribution_deadline);
        if candidate_key != batch.key && get(env, candidate_key.clone()).is_ok() {
            continue;
        }
        if let Ok(group) = groups::get(env, round.contribution_deadline) {
            if group.settled > 0 || group.created_at <= claim.default_at {
                continue;
            }
        }
        batch.candidate_deadline = earlier(batch.candidate_deadline, round.contribution_deadline);
    }
    Ok(())
}

// Reserve only genuinely free pool cash, leaving protected enrollment refunds
// and all existing group commitments untouched. Partial reservation settles none.
pub fn fund(env: &Env, key: RefundBatchKey) -> Result<RefundBatch, Error> {
    circle::operator(env)?.require_auth();
    let mut batch = get(env, key)?;
    if batch.stage != RefundDiscoveryStage::Complete {
        return Err(Error::GroupIncomplete);
    }
    let ledger = reserve::load_ledger(env)?;
    reserve::require_backing(env, &ledger)?;
    let remaining = subtract(subtract(batch.required, batch.cancelled)?, batch.reserved)?;
    let amount = core::cmp::min(remaining, ledger.snapshot().pool_cash);
    if amount > 0 {
        let next = ledger.reserve_default_refund(amount)?;
        reserve::store_ledger(env, &next)?;
        batch.reserved = add(batch.reserved, amount)?;
        save(env, &batch);
    }
    report(env, &batch)?;
    Ok(batch)
}

pub(crate) fn require_normal_ready(env: &Env, deadline: u64) -> Result<(), Error> {
    let batch = get(env, RefundBatchKey::Normal(deadline)).map_err(|_| Error::GroupIncomplete)?;
    require_ready(&batch)
}
pub(crate) fn normal_pool_need(env: &Env, deadline: u64) -> Result<i128, Error> {
    let batch = get(env, RefundBatchKey::Normal(deadline))?;
    if batch.stage != RefundDiscoveryStage::Complete {
        return Err(Error::GroupIncomplete);
    }
    subtract(subtract(batch.required, batch.cancelled)?, batch.reserved)
}
fn require_ready(batch: &RefundBatch) -> Result<(), Error> {
    if batch.stage != RefundDiscoveryStage::Complete {
        return Err(Error::GroupIncomplete);
    }
    if batch.reserved != subtract(batch.required, batch.cancelled)? {
        return Err(Error::GroupUnderfunded);
    }
    Ok(())
}

pub fn settle(env: &Env, key: RefundBatchKey, index: u32) -> Result<DefaultRefundReceipt, Error> {
    circle::operator(env)?.require_auth();
    let mut batch = get(env, key.clone())?;
    let id = item(env, key.clone(), index)?;
    let assignment = assignment(env, id.clone())?;
    if assignment.batch != key || assignment.index != index {
        return Err(Error::AccountingInvariant);
    }
    if let Ok(existing) = receipt(env, id.clone()) {
        return Ok(existing);
    }
    if formal_default::restored(env, id.clone())
        || env.storage().persistent().has(&Key::Cancelled(id.clone()))
    {
        return Err(Error::RefundCancelled);
    }
    require_ready(&batch)?;
    if let RefundBatchKey::Normal(deadline) = key {
        let group = groups::circles_funded(env, deadline)?;
        if env.ledger().timestamp() < group.payout_at {
            return Err(Error::PayoutNotDue);
        }
    }
    let claim = formal_default::get(env, id.clone())?;
    if !claim.pre_payout
        || claim.refund_amount != assignment.amount
        || claim.default_at != assignment.default_at
    {
        return Err(Error::AccountingInvariant);
    }
    let member = enrollment::get(env, id.clone())?.request.member;
    let ledger = reserve::load_ledger(env)?;
    let next = ledger.settle_reserved_refund(assignment.amount)?;
    let value = DefaultRefundReceipt {
        enrollment_id: id.clone(),
        batch: key,
        member: member.clone(),
        amount: assignment.amount,
        default_at: assignment.default_at,
        settled_at: env.ledger().timestamp(),
    };
    reserve::send_reserved_refund(env, &member, value.amount, &ledger, &next)?;
    reserve::store_ledger(env, &next)?;
    batch.settled = add(batch.settled, value.amount)?;
    batch.settled_claims = batch
        .settled_claims
        .checked_add(1)
        .ok_or(Error::ArithmeticOverflow)?;
    if batch.settled > batch.reserved || batch.settled_claims > batch.planned_count {
        return Err(Error::AccountingInvariant);
    }
    save(env, &batch);
    put(env, &Key::Settlement(id.clone()), &value);
    DefaultRefundSettled {
        enrollment_id: id,
        member,
        receipt: (value.clone()).into_val(env),
    }
    .publish(env);
    Ok(value)
}

// Only the integrated restoration path can extinguish an unexecuted refund.
// The day-90 amount and historical group membership remain auditable. There is
// no public cancellation power; already-settled benefits cannot be undone here.
pub(crate) fn cancel_unsettled(env: &Env, id: BytesN<32>) -> Result<(), Error> {
    if !formal_default::restored(env, id.clone()) {
        return Err(Error::AccountingInvariant);
    }
    if settled(env, id.clone()) {
        return Err(Error::RefundAlreadySettled);
    }
    if env.storage().persistent().has(&Key::Cancelled(id.clone())) {
        return Ok(());
    }
    if let Ok(assignment) = assignment(env, id.clone()) {
        let mut batch = get(env, assignment.batch)?;
        batch.cancelled = add(batch.cancelled, assignment.amount)?;
        let effective = subtract(batch.required, batch.cancelled)?;
        if effective < batch.settled {
            return Err(Error::AccountingInvariant);
        }
        let release = (batch.reserved - effective).max(0);
        if release > 0 {
            let ledger = reserve::load_ledger(env)?;
            reserve::require_backing(env, &ledger)?;
            let next = ledger.release_default_refund(release)?;
            reserve::store_ledger(env, &next)?;
            batch.reserved = subtract(batch.reserved, release)?;
        }
        save(env, &batch);
        report(env, &batch)?;
    }
    put(env, &Key::Cancelled(id), &env.ledger().timestamp());
    Ok(())
}

pub fn maintain(env: &Env, key: RefundBatchKey) -> Result<(), Error> {
    get(env, key.clone())?;
    extend(env, &Key::Batch(key.clone()));
    if env
        .storage()
        .persistent()
        .get::<_, RefundBatchKey>(&Key::ActiveBuilder)
        == Some(key)
    {
        extend(env, &Key::ActiveBuilder);
    }
    let target = env.storage().max_ttl();
    env.storage().instance().extend_ttl(target / 2, target);
    Ok(())
}
pub fn maintain_claim(env: &Env, key: RefundBatchKey, index: u32) -> Result<(), Error> {
    let id = item(env, key.clone(), index)?;
    extend(env, &Key::Planned(key.clone(), index));
    if env.storage().persistent().has(&Key::Assignment(id.clone())) {
        extend(env, &Key::Assignment(id.clone()));
    }
    if env.storage().persistent().has(&Key::Settlement(id.clone())) {
        extend(env, &Key::Settlement(id.clone()));
    }
    if env.storage().persistent().has(&Key::Cancelled(id.clone())) {
        extend(env, &Key::Cancelled(id.clone()));
    }
    formal_default::maintain(env, id)?;
    maintain(env, key)
}
fn report(env: &Env, batch: &RefundBatch) -> Result<(), Error> {
    let unfunded = subtract(subtract(batch.required, batch.cancelled)?, batch.reserved)?;
    let free = reserve::accounting(env)?.pool_cash;
    RefundFundingProgress {
        batch: (batch.key.clone()).into_val(env),
        stage: (batch.stage).into_val(env),
        required: batch.required,
        reserved: batch.reserved,
        shortfall: (unfunded - free).max(0),
        blocked_by_normal: batch.blocked_by_normal,
    }
    .publish(env);
    Ok(())
}
fn save(env: &Env, batch: &RefundBatch) {
    put(env, &Key::Batch(batch.key.clone()), batch);
}
fn put<
    K: soroban_sdk::IntoVal<Env, soroban_sdk::Val>,
    V: soroban_sdk::IntoVal<Env, soroban_sdk::Val>,
>(
    env: &Env,
    key: &K,
    value: &V,
) {
    env.storage().persistent().set(key, value);
    let target = env.storage().max_ttl();
    env.storage()
        .persistent()
        .extend_ttl(key, target / 2, target);
}
fn extend(env: &Env, key: &Key) {
    let target = env.storage().max_ttl();
    env.storage()
        .persistent()
        .extend_ttl(key, target / 2, target);
}
fn earlier(a: u64, b: u64) -> u64 {
    if a == 0 {
        b
    } else {
        a.min(b)
    }
}
fn add(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_add(b).ok_or(Error::ArithmeticOverflow)
}
fn subtract(a: i128, b: i128) -> Result<i128, Error> {
    let value = a.checked_sub(b).ok_or(Error::ArithmeticOverflow)?;
    if value < 0 {
        Err(Error::AccountingInvariant)
    } else {
        Ok(value)
    }
}
