# 0006: Immutable circle snapshots with authorized, retry-safe creation

Date / status: 2026-10-31 / implementation decision within Phase 03 scope

Context and user requirement:
After resolving calendar rules, the user requested proceeding with Phase 03.
The next scope in status is stored immutable circle terms and dated schedules.
The plan permits operator-created circles, including multiple circles sharing
amount, duration, and cohort, and protects existing economics from changes.

Verified sources / versions / environment:

- Protocol plan sections 2.3, 2.4, 3.1, 6, and 10; decision 0005 calendar rules.
- Context7 SDK documentation for constructors, authorization, typed events,
  persistent storage, and TTL, checked against retained SDK 28.0.0 sources:
  [constructor/events](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/lib.rs),
  [storage](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/storage.rs).
- [Official Stellar state archival documentation](https://developers.stellar.org/docs/learn/fundamentals/contract-development/storage/state-archival),
  retrieved through Stellar Raven. Persistent identities survive archival;
  archived entries require restoration rather than replacement.
- Dependency and build pins remain unchanged. No OpenZeppelin primitive is
  needed for this fixed operator; full role governance remains a later scope.

Decision:
The constructor fixes one circle-creation operator in instance storage. Every
`create_circle` call requires that operator's authorization, including retries.
There is no operator rotation, treasury, token-transfer, or upgrade authority
in this phase. This is an implementation boundary, not a user-confirmed final
governance model or a deployed role assignment.

The caller supplies an opaque 32-byte circle ID. Each circle gets one persistent
record, including original request, creation timestamp, calendar policy/schema
versions, every round's explicit dates, and every slot's `SlotTerms`. Once
created it cannot be edited or deleted. This locks terms earlier than the
plan's minimum of first enrollment and avoids an editable financial surface.

An identical ID/request retry returns the original snapshot without emitting a
second creation event. A different request under that ID fails. Existing records
are checked before current-time or rule generation checks, preserving retries
after cutoff. Distinct IDs may carry identical economics and cohort.

A new circle must be created strictly before join cutoff. Creation after the
scheduled opening is allowed for operator-created circles and future successors;
its enrollment time is only the remaining window. Actual creation time is stored
separately. Future enrollment must additionally enforce opening, cutoff, slot
availability, attestation, suspension, and all other membership conditions.

Circle-specific terms and dated installment views read stored snapshots, rather
than regenerate financial terms from current generic rules. Discovery uses
typed creation events; no growing global circle vector is stored. Permissionless
`extend_circle` maintains one existing persistent record and contract instance/code.
It extends TTL toward the current network maximum when below half that maximum.
Creation/retries also extend TTL. Financial dates use seconds; TTL uses ledgers.

Reason and tradeoff:
Fixed authorization and immutable records let the storage layer proceed without
selecting wider role, pause, withdrawal, default, or attestation policies. Stable
IDs make retry behavior explicit. Per-circle persistent storage bounds each
maintenance footprint and preserves identity through archival. Reads do not
extend TTL; operators/indexers must plan for maintenance and restoration.

Effect on acceptance, privacy, custody or bounty evidence:
Stored circles are catalogue records, with no enrolled members or token balances.
They do not establish asset backing or execute contributions/payouts. Use opaque
non-personal IDs. The nine launch templates remain unseeded; no live circle,
deployment, role assignment, or transaction is created by local compilation.

Unresolved gate / follow-up:
Resolve roles, attestations, enrollment, verified network-specific asset setup,
authorized token accounting, and lifecycle processing before activating member
obligations. Filled-circle detection and automatic successor selection depend
on enrollment and remain pending. Constructor ABI now requires an operator for
a future fresh deployment; no migration or upgrade of an existing deployment
has been designed or performed. Tests require an explicit request.

Supersedes (if applicable): the Phase 02 read-only contract boundary; no changes
to payout grid, durations, slot rates, installment allocation, or refund credit.

