//! Authorized minimal assessment claims, with one current version per member.
//!
//! These records support future enrollment checks. They do not enroll a member,
//! grant completion history, change circle terms, or move any tokens.

use soroban_sdk::IntoVal;
use soroban_sdk::{contracttype, xdr::ToXdr, Address, BytesN, Env};

use crate::{access, Error};

pub const ASSESSMENT_SCHEMA_VERSION: u32 = 1;
pub const MAX_ASSESSMENT_VALIDITY_SECONDS: u64 = 90 * 86_400;

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EligibilityStatus {
    Eligible,
    Ineligible,
    Suspended,
}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EvidenceCategory {
    Bank,
    MobileMoney,
    Both,
}

// No statements, identity documents, transaction history, or detailed scores.
// Audit references must be opaque and must not encode personal information.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssessmentRequest {
    pub member: Address,
    pub version: u64,
    pub monthly_capacity: i128,
    pub status: EligibilityStatus,
    pub evidence: EvidenceCategory,
    pub policy_version: u32,
    pub audit_reference: Option<BytesN<32>>,
    pub issued_at: u64,
    pub expires_at: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssessmentRevocation {
    pub by: Address,
    pub revoked_at: u64,
}

// Explicit optional state avoids SDK 28's testutils XDR conversion failure for
// `Option<AssessmentRevocation>`. This uses a tagged enum in storage and the ABI.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RevocationStatus {
    NotRevoked,
    Revoked(AssessmentRevocation),
}

// The issuer is stamped after native account authorization at submission.
// A future assessor rotation must not rewrite that issuance provenance.
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssessmentRecord {
    pub request: AssessmentRequest,
    pub issuer: Address,
    pub submitted_at: u64,
    pub schema_version: u32,
    pub claim_hash: BytesN<32>,
    pub revocation: RevocationStatus,
}}

// Domain separation for audit hashes; authorization uses require_auth instead
// of treating this digest as a detached signature-verification protocol.
#[contracttype]
#[derive(Clone)]
struct AssessmentHashPayload {
    pub network_id: BytesN<32>,
    pub contract: Address,
    pub issuer: Address,
    pub schema_version: u32,
    pub request: AssessmentRequest,
}

#[contracttype]
#[derive(Clone)]
enum StorageKey {
    MemberAssessment(Address),
}

pub struct AssessmentSubmitted {
    pub member: Address,

    pub version: u64,
    pub issuer: Address,
    pub claim_hash: BytesN<32>,
    pub supersedes: soroban_sdk::Val,
    pub issued_at: u64,
    pub expires_at: u64,
    pub submitted_at: u64,
}
impl AssessmentSubmitted {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "assessment_submitted",
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.member, env),
                soroban_sdk::IntoVal::into_val(&self.version, env)
            ],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.issuer, env),
                soroban_sdk::IntoVal::into_val(&self.claim_hash, env),
                soroban_sdk::IntoVal::into_val(&self.supersedes, env),
                soroban_sdk::IntoVal::into_val(&self.issued_at, env),
                soroban_sdk::IntoVal::into_val(&self.expires_at, env),
                soroban_sdk::IntoVal::into_val(&self.submitted_at, env)
            ],
        );
    }
}

pub struct AssessmentRevoked {
    pub member: Address,

    pub version: u64,
    pub by: Address,
    pub revoked_at: u64,
}
impl AssessmentRevoked {
    fn publish(self, env: &Env) {
        crate::events::emit(
            env,
            "assessment_revoked",
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.member, env),
                soroban_sdk::IntoVal::into_val(&self.version, env)
            ],
            soroban_sdk::vec![
                env,
                soroban_sdk::IntoVal::into_val(&self.by, env),
                soroban_sdk::IntoVal::into_val(&self.revoked_at, env)
            ],
        );
    }
}

// Submit the next assessment through the currently authorized assessor.
// An identical current-version retry returns its historical record, including
// any later revocation, and cannot renew expiry or restore eligibility.
pub fn submit(env: &Env, request: AssessmentRequest) -> Result<AssessmentRecord, Error> {
    let issuer = access::get(env)?.assessor;
    issuer.require_auth();
    let key = StorageKey::MemberAssessment(request.member.clone());
    let previous = env.storage().persistent().get::<_, AssessmentRecord>(&key);

    if let Some(current) = &previous {
        if request.version == current.request.version {
            if request != current.request || issuer != current.issuer {
                return Err(Error::AssessmentConflict);
            }
            extend_record(env, &key);
            return Ok(current.clone());
        }
    }

    let supersedes = previous.as_ref().map(|record| record.request.version);
    let expected_version = match supersedes {
        Some(version) => version.checked_add(1).ok_or(Error::ArithmeticOverflow)?,
        None => 1,
    };
    if request.version != expected_version {
        return Err(Error::AssessmentVersionMismatch);
    }
    validate_request(env, &request)?;

    let payload = AssessmentHashPayload {
        network_id: env.ledger().network_id(),
        contract: env.current_contract_address(),
        issuer: issuer.clone(),
        schema_version: ASSESSMENT_SCHEMA_VERSION,
        request: request.clone(),
    };
    let claim_hash = env.crypto().sha256(&payload.to_xdr(env)).to_bytes();
    let record = AssessmentRecord {
        request,
        issuer: issuer.clone(),
        submitted_at: env.ledger().timestamp(),
        schema_version: ASSESSMENT_SCHEMA_VERSION,
        claim_hash: claim_hash.clone(),
        revocation: RevocationStatus::NotRevoked,
    };
    // Never delete this persistent identity: the current version is also the
    // replay high-water mark, including after expiry or revocation. Archived
    // entries require restoration; they must not become a fresh version 1.
    env.storage().persistent().set(&key, &record);
    extend_record(env, &key);
    AssessmentSubmitted {
        member: record.request.member.clone(),
        version: record.request.version,
        issuer,
        claim_hash,
        supersedes: (supersedes).into_val(env),
        issued_at: record.request.issued_at,
        expires_at: record.request.expires_at,
        submitted_at: record.submitted_at,
    }
    .publish(env);
    Ok(record)
}

// Read the single current record, even if it has expired or been revoked.
// Older assessment hashes/event references remain historical, never fallback.
pub fn get(env: &Env, member: Address) -> Result<AssessmentRecord, Error> {
    env.storage()
        .persistent()
        .get(&StorageKey::MemberAssessment(member))
        .ok_or(Error::AssessmentNotFound)
}

// Validate assessment status only; this does not establish slot availability,
// combined contribution capacity, completion history, or permission to enroll.
pub fn eligible(env: &Env, member: Address) -> Result<AssessmentRecord, Error> {
    let record = get(env, member)?;
    if matches!(record.revocation, RevocationStatus::Revoked(_)) {
        return Err(Error::AssessmentRevoked);
    }
    let now = env.ledger().timestamp();
    if now < record.request.issued_at {
        return Err(Error::InvalidAssessment);
    }
    if now >= record.request.expires_at {
        return Err(Error::AssessmentExpired);
    }
    if record.request.status != EligibilityStatus::Eligible {
        return Err(Error::AssessmentIneligible);
    }
    // Deliberately do not compare the stored issuer with today's assessor role.
    // Removal stops new issuance, without invalidating existing issued claims.
    Ok(record)
}

// Revoke exactly the expected current version. An authorized repeat preserves
// the first revoker/timestamp rather than publishing a duplicate event.
pub fn revoke(
    env: &Env,
    member: Address,
    version: u64,
    by: Address,
) -> Result<AssessmentRecord, Error> {
    let mut record = get(env, member.clone())?;
    let roles = access::get(env)?;
    if by != roles.administrator_operator && !(by == record.issuer && by == roles.assessor) {
        return Err(Error::Unauthorized);
    }
    by.require_auth();
    if version != record.request.version {
        return Err(Error::AssessmentVersionMismatch);
    }
    let key = StorageKey::MemberAssessment(member.clone());
    if matches!(record.revocation, RevocationStatus::Revoked(_)) {
        extend_record(env, &key);
        return Ok(record);
    }

    let revoked_at = env.ledger().timestamp();
    record.revocation = RevocationStatus::Revoked(AssessmentRevocation {
        by: by.clone(),
        revoked_at,
    });
    env.storage().persistent().set(&key, &record);
    extend_record(env, &key);
    AssessmentRevoked {
        member,
        version,
        by,
        revoked_at,
    }
    .publish(env);
    Ok(record)
}

// Permissionless, bounded maintenance preserves one current record and the
// instance/code TTL. Retrieval alone does not extend either TTL.
pub fn maintain(env: &Env, member: Address) -> Result<(), Error> {
    let key = StorageKey::MemberAssessment(member);
    if !env.storage().persistent().has(&key) {
        return Err(Error::AssessmentNotFound);
    }
    extend_record(env, &key);
    Ok(())
}

fn validate_request(env: &Env, request: &AssessmentRequest) -> Result<(), Error> {
    if request.monthly_capacity < 0 {
        return Err(Error::InvalidAmount);
    }
    if request.policy_version == 0 || request.member == env.current_contract_address() {
        return Err(Error::InvalidAssessment);
    }
    let validity = request
        .expires_at
        .checked_sub(request.issued_at)
        .ok_or(Error::InvalidAssessment)?;
    if validity == 0
        || validity > MAX_ASSESSMENT_VALIDITY_SECONDS
        || request.issued_at > env.ledger().timestamp()
    {
        return Err(Error::InvalidAssessment);
    }
    if env.ledger().timestamp() >= request.expires_at {
        return Err(Error::AssessmentExpired);
    }
    Ok(())
}

fn extend_record(env: &Env, key: &StorageKey) {
    let target = env.storage().max_ttl();
    env.storage()
        .persistent()
        .extend_ttl(key, target / 2, target);
    env.storage().instance().extend_ttl(target / 2, target);
}
