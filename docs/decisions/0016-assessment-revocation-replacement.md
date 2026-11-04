# 0016: Authorized revocation and one current assessment

Date / status: 2026-11-04 / user-confirmed lifecycle; initial role/claim layer implemented

Context and user requirement:
The user accepted A for both remaining assessment questions: revocation by the
administrator or the assessment's still-authorized issuer, and a new assessment
replacing the previous one without fallback. The original implementation task
and confirmed policies permit progressing this initial layer without choosing
unresolved member-funding or role-rotation rules.

Verified sources / versions / environment:

- The user's confirmation and decisions 0008–0015.
- Context7 documentation for native address authorization, persistent storage
  and TTL, canonical XDR hashes, and typed events, checked against pinned SDK
  28.0.0 primary source:
  [authorization](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/address.rs),
  [storage](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/storage.rs),
  [XDR](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/xdr.rs),
  and [hashing](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/crypto.rs).
- Existing Rust/Cargo 1.99.1, Stellar CLI 28.1.0, SDK 28.0.0, and dependency
  pins retained. No dependency upgrade or OpenZeppelin integration added.

User-confirmed decision:

1. The administrator may revoke an individual assessment. Its issuing assessor
   may revoke that assessment while still authorized as assessor. Issuer-based
   authority does not extend to another issuer's assessments.
2. Each member has one current assessment. An authorized replacement supersedes
   the previous assessment permanently. Expiry or revocation of a replacement
   does not make any older record usable again. These rules govern future joins,
   without changing enrolled circle terms, balances, or completion obligations.

Implementation decisions and boundary:

The fresh-deployment constructor now accepts `(operator, assessor, guardian,
usdc)`, retaining the verified Testnet asset. The operator also acts as
administrator. All three role accounts are distinct and cannot be this contract.
They are constructor-fixed in this initial layer. Role assignment/removal,
rotation, administrator handover, and upgrades are not implemented; no unresolved
handover policy is silently selected. Simple native authorization suffices for
this fixed configuration without adding a general governance dependency.

Only the guardian can set the enrollment pause flag. Authenticated identical
repeats extend TTL without a duplicate event. A future join guard reads this
flag; no join API exists yet. Circle creation, reserve deposits, and assessments
do not acquire a pause restriction.

Only the configured assessor can submit a claim, authorizing all invocation
arguments. The stored request contains member, version, monthly USDC capacity,
eligibility status, evidence category, policy version, optional opaque audit
reference, and issued/expiry timestamps. No raw financial/identity documents
or detailed reasons are accepted. Policy versions must be nonzero, capacity
nonnegative, and the member cannot be this contract. Zero capacity is allowed;
an eligible claim alone does not establish affordability of any circle.

Versions start at 1 and advance by one. A same-version identical request from
the same authorized issuer returns the recorded state before freshness checks,
including a later revocation; it cannot renew validity. Conflicting same-version
requests or skipped/older versions fail. New versions require an already-issued,
currently unexpired interval of at most 90 days. Validity ends at `expires_at`.

A persistent current record retains the member's version identity even after
expiry or revocation. It is never deleted/reset; archival requires restoration.
Hash/event references retain prior audit identity rather than keeping an
unbounded history vector. The audit hash binds network, contract, issuer,
schema, and canonical request XDR. Authorization uses native account rules;
this hash is not a detached-signature scheme.

Revocation targets the current member/version, authorizes the administrator or
the still-authorized original issuer, and preserves the first revoker/time on
retries. Stale-version revocation cannot affect a later replacement. Reading
the current raw record does not imply eligibility. The eligibility view rejects
revoked, expired, or noneligible records, without rechecking whether a historical
issuer still has its role. Actual role removal remains future work.

Permissionless maintenance extends one current persistent record and the
instance/code TTL. Reads do not extend TTL. Missing constructor state fails
rather than defaulting to a new configuration or an unpaused flag.

Effect on acceptance, privacy, custody or bounty evidence:
This source layer creates no members, capacity reservations, completion counts,
circle changes, or token transfers beyond the existing reserve path. Compilation
and source inspection do not prove runtime authorization, replay, archival, or
financial correctness. No live role, assessment, signature, invocation,
simulation, deployment, or transaction was created by the implementation work.

Unresolved gate / follow-up:
Role rotation/handover, member enrollment, slot-1 completion accounting,
eligible-vacancy funding controls, refunds/financial settlement, arrears,
reassessment effects, defaults/loans, and outgoing emergency controls remain
pending. Future enrollment must enforce all those applicable checks separately
from assessment validity. Tests require an explicit request.

Supersedes (if applicable): the revocation/replacement questions left open in
decision 0015 and earlier records. The constructor adds initial role arguments
to decision 0007's ABI; only fresh deployment is supported, with no migration.
