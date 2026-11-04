//! Constructor-fixed roles for the initial three-account arrangement.
//! Guardian controls affect new enrollment only; existing financial operations
//! must not acquire a pause check merely because this flag exists.

use soroban_sdk::{contractevent, contracttype, Address, Env};

use crate::{circle, Error};

/// One combined administrator/operator, with separate assessor and guardian.
/// Rotation, role removal, and administrator handover are not exposed yet.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoleConfig {
    pub administrator_operator: Address,
    pub assessor: Address,
    pub guardian: Address,
}

#[contracttype]
#[derive(Clone)]
enum StorageKey {
    AccessRoles,
    AccessEnrollmentPaused,
}

#[contractevent]
pub struct RolesConfigured {
    #[topic]
    pub administrator_operator: Address,
    pub assessor: Address,
    pub guardian: Address,
}

#[contractevent]
pub struct EnrollmentPauseChanged {
    #[topic]
    pub guardian: Address,
    pub paused: bool,
}

/// Constructor-only initialization after the existing operator is configured.
pub fn initialize(env: &Env, assessor: Address, guardian: Address) -> Result<(), Error> {
    if env.storage().instance().has(&StorageKey::AccessRoles)
        || env
            .storage()
            .instance()
            .has(&StorageKey::AccessEnrollmentPaused)
    {
        return Err(Error::AlreadyInitialized);
    }

    let administrator_operator = circle::operator(env)?;
    let contract = env.current_contract_address();
    if administrator_operator == assessor
        || administrator_operator == guardian
        || assessor == guardian
        || administrator_operator == contract
        || assessor == contract
        || guardian == contract
    {
        return Err(Error::InvalidRoleConfiguration);
    }

    let config = RoleConfig {
        administrator_operator: administrator_operator.clone(),
        assessor: assessor.clone(),
        guardian: guardian.clone(),
    };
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

/// Read-only: no missing configuration is replaced or implicitly initialized.
pub fn get(env: &Env) -> Result<RoleConfig, Error> {
    env.storage()
        .instance()
        .get(&StorageKey::AccessRoles)
        .ok_or(Error::NotInitialized)
}

/// Read-only: missing pause state fails rather than defaulting to unpaused.
pub fn paused(env: &Env) -> Result<bool, Error> {
    env.storage()
        .instance()
        .get(&StorageKey::AccessEnrollmentPaused)
        .ok_or(Error::NotInitialized)
}

/// Only the fixed guardian can pause or resume new enrollment.
/// An identical retry still requires authorization and emits no duplicate event.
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

/// Future join operations must call this guard without applying it to payments,
/// repayments, reserve top-ups, permitted exits, or refund settlement.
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
