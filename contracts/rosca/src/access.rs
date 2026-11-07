//! Three-account roles, auditable replacements, and accepted administration handover.
//! Guardian controls affect new enrollment only; existing financial operations
//! must not acquire a pause check merely because this flag exists.

use soroban_sdk::IntoVal;
use soroban_sdk::{contracttype, Address, BytesN, Env};

use crate::{circle, Error};

// One combined administrator/operator, with separate assessor and guardian.
// Administration and operation remain combined when that account changes.
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoleConfig {
    pub administrator_operator: Address,
    pub assessor: Address,
    pub guardian: Address,
}}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperationalRole {
    Assessor,
    Guardian,
}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HandoverStatus {
    Pending,
    Cancelled,
    Superseded,
    Accepted,
}

// An opaque ID permanently identifies one proposal, including terminal states.
// Pending proposals have no automatic expiry; cancellation/replacement is explicit.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdministratorHandover {
    pub id: BytesN<32>,
    pub outgoing: Address,
    pub incoming: Address,
    pub proposed_at: u64,
    pub changed_at: u64,
    pub status: HandoverStatus,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PendingHandover {
    None,
    Proposal(AdministratorHandover),
}

#[contracttype]
#[derive(Clone)]
enum StorageKey {
    AccessRoles,
    AccessEnrollmentPaused,
    AccessPendingHandover,
    AccessHandover(BytesN<32>),
}

pub struct RolesConfigured {
    pub administrator_operator: Address,
    pub assessor: Address,
    pub guardian: Address,
}
impl RolesConfigured {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "roles_configured",
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.administrator_operator, env)
            ],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.assessor, env),
                soroban_sdk::IntoVal::into_val(&self.guardian, env)
            ],
        );
    }
}

pub struct EnrollmentPauseChanged {
    pub guardian: Address,
    pub paused: bool,
}
impl EnrollmentPauseChanged {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "enrollment_pause_changed",
            soroban_sdk::vec![env, soroban_sdk::IntoVal::into_val(&self.guardian, env)],
            soroban_sdk::vec![env, soroban_sdk::IntoVal::into_val(&self.paused, env)],
        );
    }
}

pub struct RoleHolderChanged {
    pub role: soroban_sdk::Val,
    pub administrator: Address,
    pub previous: Address,
    pub replacement: Address,
}
impl RoleHolderChanged {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "role_holder_changed",
            soroban_sdk::vec![env, soroban_sdk::IntoVal::into_val(&self.role, env)],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.administrator, env),
                soroban_sdk::IntoVal::into_val(&self.previous, env),
                soroban_sdk::IntoVal::into_val(&self.replacement, env)
            ],
        );
    }
}

pub struct AdministratorHandoverChanged {
    pub id: BytesN<32>,
    pub outgoing: Address,
    pub incoming: Address,
    pub status: soroban_sdk::Val,
    pub changed_at: u64,
}
impl AdministratorHandoverChanged {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "administrator_handover_changed",
            soroban_sdk::vec![env, soroban_sdk::IntoVal::into_val(&self.id, env)],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.outgoing, env),
                soroban_sdk::IntoVal::into_val(&self.incoming, env),
                soroban_sdk::IntoVal::into_val(&self.status, env),
                soroban_sdk::IntoVal::into_val(&self.changed_at, env)
            ],
        );
    }
}

// Constructor-only initialization after the existing operator is configured.
pub fn initialize(env: &Env, assessor: Address, guardian: Address) -> Result<(), Error> {
    if env.storage().instance().has(&StorageKey::AccessRoles)
        || env
            .storage()
            .instance()
            .has(&StorageKey::AccessEnrollmentPaused)
    {
        return Err(Error::AlreadyInitialized);
    }

    let administrator_operator = circle::take_initial_operator(env)?;

    let config = RoleConfig {
        administrator_operator: administrator_operator.clone(),
        assessor: assessor.clone(),
        guardian: guardian.clone(),
    };
    validate_configuration(env, &config)?;
    env.storage()
        .instance()
        .set(&StorageKey::AccessRoles, &config);
    env.storage()
        .instance()
        .set(&StorageKey::AccessEnrollmentPaused, &false);
    extend_instance(env);
    RolesConfigured {
        administrator_operator,
        assessor,
        guardian,
    }
    .publish(env);
    Ok(())
}

// Read-only: no missing configuration is replaced or implicitly initialized.
pub fn get(env: &Env) -> Result<RoleConfig, Error> {
    env.storage()
        .instance()
        .get(&StorageKey::AccessRoles)
        .ok_or(Error::NotInitialized)
}

pub fn replace_assessor(
    env: &Env,
    expected_current: Address,
    replacement: Address,
) -> Result<RoleConfig, Error> {
    replace_role(
        env,
        OperationalRole::Assessor,
        expected_current,
        replacement,
    )
}

pub fn replace_guardian(
    env: &Env,
    expected_current: Address,
    replacement: Address,
) -> Result<RoleConfig, Error> {
    replace_role(
        env,
        OperationalRole::Guardian,
        expected_current,
        replacement,
    )
}

// Expected-current guards prevent a stale invocation from reversing a later
// replacement. An already-current replacement is an authenticated no-op.
fn replace_role(
    env: &Env,
    role: OperationalRole,
    expected_current: Address,
    replacement: Address,
) -> Result<RoleConfig, Error> {
    let mut config = get(env)?;
    config.administrator_operator.require_auth();
    let previous = match role {
        OperationalRole::Assessor => config.assessor.clone(),
        OperationalRole::Guardian => config.guardian.clone(),
    };
    if previous == replacement {
        extend_instance(env);
        return Ok(config);
    }
    if previous != expected_current {
        return Err(Error::RoleConflict);
    }
    match role {
        OperationalRole::Assessor => config.assessor = replacement.clone(),
        OperationalRole::Guardian => config.guardian = replacement.clone(),
    }
    validate_configuration(env, &config)?;
    env.storage()
        .instance()
        .set(&StorageKey::AccessRoles, &config);
    extend_instance(env);
    RoleHolderChanged {
        role: (role).into_val(env),
        administrator: config.administrator_operator.clone(),
        previous,
        replacement,
    }
    .publish(env);
    Ok(config)
}

// A new ID supersedes any pending proposal. Reusing an existing ID only reads
// its exact historical proposal and cannot reinstate it or alter its recipient.
pub fn propose_handover(
    env: &Env,
    id: BytesN<32>,
    incoming: Address,
) -> Result<AdministratorHandover, Error> {
    let config = get(env)?;
    config.administrator_operator.require_auth();
    let key = StorageKey::AccessHandover(id.clone());
    if let Some(existing) = env
        .storage()
        .persistent()
        .get::<_, AdministratorHandover>(&key)
    {
        if existing.outgoing != config.administrator_operator || existing.incoming != incoming {
            return Err(Error::HandoverConflict);
        }
        extend_handover(env, &key);
        return Ok(existing);
    }

    let proposed_config = RoleConfig {
        administrator_operator: incoming.clone(),
        assessor: config.assessor,
        guardian: config.guardian,
    };
    validate_configuration(env, &proposed_config)?;
    if let Some(pending_id) = pending_id(env) {
        let mut previous = handover(env, pending_id)?;
        if previous.status != HandoverStatus::Pending {
            return Err(Error::NoPendingHandover);
        }
        previous.status = HandoverStatus::Superseded;
        previous.changed_at = env.ledger().timestamp();
        save_handover(env, &previous);
    }
    let now = env.ledger().timestamp();
    let proposal = AdministratorHandover {
        id: id.clone(),
        outgoing: config.administrator_operator,
        incoming,
        proposed_at: now,
        changed_at: now,
        status: HandoverStatus::Pending,
    };
    env.storage()
        .instance()
        .set(&StorageKey::AccessPendingHandover, &id);
    save_handover(env, &proposal);
    Ok(proposal)
}

pub fn cancel_handover(env: &Env, id: BytesN<32>) -> Result<AdministratorHandover, Error> {
    let config = get(env)?;
    config.administrator_operator.require_auth();
    let mut proposal = handover(env, id.clone())?;
    if proposal.outgoing != config.administrator_operator {
        return Err(Error::RoleConflict);
    }
    if proposal.status == HandoverStatus::Cancelled {
        extend_handover(env, &StorageKey::AccessHandover(id));
        return Ok(proposal);
    }
    if proposal.status != HandoverStatus::Pending || pending_id(env) != Some(id) {
        return Err(Error::NoPendingHandover);
    }
    proposal.status = HandoverStatus::Cancelled;
    proposal.changed_at = env.ledger().timestamp();
    env.storage()
        .instance()
        .remove(&StorageKey::AccessPendingHandover);
    save_handover(env, &proposal);
    Ok(proposal)
}

// Incoming authorization accepts the named pending proposal. Administration and
// circle/reserve operation change together through their single role source.
pub fn accept_handover(
    env: &Env,
    id: BytesN<32>,
    expected_outgoing: Address,
) -> Result<AdministratorHandover, Error> {
    let mut proposal = handover(env, id.clone())?;
    proposal.incoming.require_auth();
    if proposal.outgoing != expected_outgoing {
        return Err(Error::HandoverConflict);
    }
    let mut config = get(env)?;
    if proposal.status == HandoverStatus::Accepted {
        if config.administrator_operator != proposal.incoming {
            return Err(Error::RoleConflict);
        }
        extend_handover(env, &StorageKey::AccessHandover(id));
        return Ok(proposal);
    }
    if proposal.status != HandoverStatus::Pending || pending_id(env) != Some(id) {
        return Err(Error::NoPendingHandover);
    }
    if config.administrator_operator != expected_outgoing {
        return Err(Error::RoleConflict);
    }
    config.administrator_operator = proposal.incoming.clone();
    // Operational roles may have changed after proposal creation.
    validate_configuration(env, &config)?;
    proposal.status = HandoverStatus::Accepted;
    proposal.changed_at = env.ledger().timestamp();
    env.storage()
        .instance()
        .set(&StorageKey::AccessRoles, &config);
    env.storage()
        .instance()
        .remove(&StorageKey::AccessPendingHandover);
    save_handover(env, &proposal);
    Ok(proposal)
}

pub fn handover(env: &Env, id: BytesN<32>) -> Result<AdministratorHandover, Error> {
    env.storage()
        .persistent()
        .get(&StorageKey::AccessHandover(id))
        .ok_or(Error::HandoverNotFound)
}

pub fn pending_handover(env: &Env) -> Result<PendingHandover, Error> {
    get(env)?;
    match pending_id(env) {
        Some(id) => Ok(PendingHandover::Proposal(handover(env, id)?)),
        None => Ok(PendingHandover::None),
    }
}

pub fn maintain_handover(env: &Env, id: BytesN<32>) -> Result<(), Error> {
    let key = StorageKey::AccessHandover(id);
    if !env.storage().persistent().has(&key) {
        return Err(Error::HandoverNotFound);
    }
    extend_handover(env, &key);
    Ok(())
}

fn pending_id(env: &Env) -> Option<BytesN<32>> {
    env.storage()
        .instance()
        .get(&StorageKey::AccessPendingHandover)
}

fn save_handover(env: &Env, proposal: &AdministratorHandover) {
    let key = StorageKey::AccessHandover(proposal.id.clone());
    env.storage().persistent().set(&key, proposal);
    extend_handover(env, &key);
    AdministratorHandoverChanged {
        id: proposal.id.clone(),
        outgoing: proposal.outgoing.clone(),
        incoming: proposal.incoming.clone(),
        status: (proposal.status).into_val(env),
        changed_at: proposal.changed_at,
    }
    .publish(env);
}

fn extend_handover(env: &Env, key: &StorageKey) {
    let target = env.storage().max_ttl();
    env.storage()
        .persistent()
        .extend_ttl(key, target / 2, target);
    extend_instance(env);
}

fn validate_configuration(env: &Env, config: &RoleConfig) -> Result<(), Error> {
    let contract = env.current_contract_address();
    if config.administrator_operator == config.assessor
        || config.administrator_operator == config.guardian
        || config.assessor == config.guardian
        || config.administrator_operator == contract
        || config.assessor == contract
        || config.guardian == contract
    {
        return Err(Error::InvalidRoleConfiguration);
    }
    Ok(())
}

// Read-only: missing pause state fails rather than defaulting to unpaused.
pub fn paused(env: &Env) -> Result<bool, Error> {
    env.storage()
        .instance()
        .get(&StorageKey::AccessEnrollmentPaused)
        .ok_or(Error::NotInitialized)
}

// Only the current guardian can pause or resume new enrollment.
// An identical retry still requires authorization and emits no duplicate event.
pub fn set_paused(env: &Env, requested: bool) -> Result<(), Error> {
    let guardian = get(env)?.guardian;
    guardian.require_auth();
    if paused(env)? != requested {
        env.storage()
            .instance()
            .set(&StorageKey::AccessEnrollmentPaused, &requested);
        EnrollmentPauseChanged {
            guardian,
            paused: requested,
        }
        .publish(env);
    }
    extend_instance(env);
    Ok(())
}

// Join operations call this guard without applying it to payments,
// repayments, reserve top-ups, permitted exits, or refund settlement.
pub fn require_enrollment_open(env: &Env) -> Result<(), Error> {
    if paused(env)? {
        return Err(Error::EnrollmentPaused);
    }
    Ok(())
}

fn extend_instance(env: &Env) {
    let target = env.storage().max_ttl();
    env.storage().instance().extend_ttl(target / 2, target);
}
