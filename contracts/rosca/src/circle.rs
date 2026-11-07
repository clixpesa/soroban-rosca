use soroban_sdk::IntoVal;
use soroban_sdk::{contracttype, Address, BytesN, Env, Vec};

use crate::{
    calendar::{self, CalendarDate, CircleCalendar},
    rules, Error, SlotTerms,
};

pub const CIRCLE_SCHEMA_VERSION: u32 = 1;

// Original creation parameters, also used to recognize an identical retry.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CircleRequest {
    pub duration_months: u32,
    pub payout_amount: i128,
    pub cohort: CalendarDate,
}

// An immutable catalogue record; no member, token balance, or payout state.
// Future circle-specific calculations must use the stored slot snapshots.
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Circle {
    pub id: BytesN<32>,
    pub schema_version: u32,
    pub created_at: u64,
    pub request: CircleRequest,
    pub calendar: CircleCalendar,
    pub slots: Vec<SlotTerms>,
}}

#[contracttype]
#[derive(Clone)]
enum StorageKey {
    Operator,
    Circle(BytesN<32>),
}

pub struct OperatorConfigured {
    pub operator: Address,
}
impl OperatorConfigured {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "operator_configured",
            soroban_sdk::Vec::<soroban_sdk::Val>::new(env),
            soroban_sdk::vec![env, soroban_sdk::IntoVal::into_val(&self.operator, env)],
        );
    }
}

pub struct CircleCreated {
    pub id: BytesN<32>,
    pub duration_months: u32,
    pub payout_amount: i128,
    pub cohort: soroban_sdk::Val,
    pub created_at: u64,
    pub opens_at: u64,
    pub join_cutoff: u64,
    pub policy_version: u32,
    pub schema_version: u32,
}
impl CircleCreated {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "circle_created",
            soroban_sdk::vec![env, soroban_sdk::IntoVal::into_val(&self.id, env)],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.duration_months, env),
                soroban_sdk::IntoVal::into_val(&self.payout_amount, env),
                soroban_sdk::IntoVal::into_val(&self.cohort, env),
                soroban_sdk::IntoVal::into_val(&self.created_at, env),
                soroban_sdk::IntoVal::into_val(&self.opens_at, env),
                soroban_sdk::IntoVal::into_val(&self.join_cutoff, env),
                soroban_sdk::IntoVal::into_val(&self.policy_version, env),
                soroban_sdk::IntoVal::into_val(&self.schema_version, env)
            ],
        );
    }
}

// Constructor-only bootstrap, consumed when the complete role config is set.
pub fn initialize(env: &Env, operator: Address) -> Result<(), Error> {
    if env.storage().instance().has(&StorageKey::Operator) || crate::access::get(env).is_ok() {
        return Err(Error::AlreadyInitialized);
    }
    env.storage()
        .instance()
        .set(&StorageKey::Operator, &operator);
    extend_instance(env);
    OperatorConfigured { operator }.publish(env);
    Ok(())
}

pub fn operator(env: &Env) -> Result<Address, Error> {
    Ok(crate::access::get(env)?.administrator_operator)
}

// Constructor bootstrap is not an alternate runtime source of operator power.
pub(crate) fn take_initial_operator(env: &Env) -> Result<Address, Error> {
    let initial = env
        .storage()
        .instance()
        .get(&StorageKey::Operator)
        .ok_or(Error::NotInitialized)?;
    env.storage().instance().remove(&StorageKey::Operator);
    Ok(initial)
}

// The caller chooses an opaque ID; distinct IDs can share the same terms.
// Every call requires the current operator's authorization, including retries.
pub fn create(env: &Env, id: BytesN<32>, request: CircleRequest) -> Result<Circle, Error> {
    operator(env)?.require_auth();
    let key = StorageKey::Circle(id.clone());

    // Check the persistent identity before recalculating dates or considering
    // today's cutoff. An identical retry returns the original snapshots even
    // after enrollment closes, without publishing a second creation event.
    if let Some(existing) = env.storage().persistent().get::<_, Circle>(&key) {
        if existing.request != request {
            return Err(Error::CircleConflict);
        }
        extend_circle(env, &key);
        return Ok(existing);
    }

    // Validate the financial terms before constructing bounded slot snapshots.
    let first_slot = rules::terms(request.duration_months, request.payout_amount, 1)?;
    let calendar = calendar::build(env, request.duration_months, request.cohort.clone())?;
    let created_at = env.ledger().timestamp();
    if created_at >= calendar.join_cutoff {
        return Err(Error::EnrollmentClosed);
    }

    let mut slots = Vec::new(env);
    slots.push_back(first_slot);
    for slot in 2..=request.duration_months {
        slots.push_back(rules::terms(
            request.duration_months,
            request.payout_amount,
            slot,
        )?);
    }

    let circle = Circle {
        id: id.clone(),
        schema_version: CIRCLE_SCHEMA_VERSION,
        created_at,
        request,
        calendar,
        slots,
    };
    crate::groups::register(env, &circle)?;
    env.storage().persistent().set(&key, &circle);
    extend_circle(env, &key);
    CircleCreated {
        id,
        duration_months: circle.request.duration_months,
        payout_amount: circle.request.payout_amount,
        cohort: (circle.request.cohort.clone()).into_val(env),
        created_at,
        opens_at: circle.calendar.opens_at,
        join_cutoff: circle.calendar.join_cutoff,
        policy_version: circle.calendar.policy_version,
        schema_version: circle.schema_version,
    }
    .publish(env);
    Ok(circle)
}

// Read-only: retrieval does not change the record or extend its TTL.
pub fn get(env: &Env, id: BytesN<32>) -> Result<Circle, Error> {
    env.storage()
        .persistent()
        .get(&StorageKey::Circle(id))
        .ok_or(Error::CircleNotFound)
}

// Anyone may pay to maintain one existing circle and the instance/code TTL.
// This touches a bounded footprint and cannot alter financial dates or terms.
// Archived persistent entries must be restored by the network before access;
// expiration does not permit recreating a circle with different terms.
pub fn maintain(env: &Env, id: BytesN<32>) -> Result<(), Error> {
    let key = StorageKey::Circle(id);
    if !env.storage().persistent().has(&key) {
        return Err(Error::CircleNotFound);
    }
    extend_circle(env, &key);
    Ok(())
}

fn extend_circle(env: &Env, key: &StorageKey) {
    let target = env.storage().max_ttl();
    env.storage()
        .persistent()
        .extend_ttl(key, target / 2, target);
    extend_instance(env);
}

fn extend_instance(env: &Env) {
    // TTLs use ledger counts, separately from the Unix-second calendar.
    // Extend to the current network maximum only below half that maximum.
    let target = env.storage().max_ttl();
    env.storage().instance().extend_ttl(target / 2, target);
}
