# 0018: Phase 05 protected enrollment accounting primitives

Date / status: 2026-11-05 / accounting preparation implemented; lifecycle decisions pending

Context and user requirement:
The user requested Phase 05: role rotation/handover, stored member enrollment,
and member-specific authorized token/accounting transitions. The protocol plan
requires pre-cutoff member payments, including fees, to remain fully backed for
allowed enrollment exits and required circle cancellations. The existing regular
installment kernel immediately credits fees to available pool cash and therefore
cannot be used directly for refundable collections.

Decision:
Add three arithmetic-only `Ledger` methods without exposing new contract entry
points or selecting unresolved product policy:

- `escrow_installment` increases controlled cash and refund-reserved cash by
  the actual scheduled member payment. Fees remain protected; no pool subsidy
  is consumed or credited to the member.
- `release_escrowed_installment` reclassifies previously received cash after
  the caller establishes that refund rights have ended. It funds base payout
  cash, recognizes fees, and debits the scheduled reward from available pool
  cash. Controlled cash stays unchanged. No lifecycle release is implemented.
- `settle_reserved_refund` decreases controlled and refund-reserved cash equally
  after a caller establishes the matching refund liability and actual transfer.
  No refund recipient, eligibility rule, or token transfer is implemented.

Each operation validates amounts and installment components, uses checked
arithmetic, and reconciles funded cash. Per-member/period identity, backing,
authorization, actual transfers, state, and exactly-once consumption remain the
responsibility of future stored lifecycle callers. These detached calculations
do not establish an actual token receipt, refund, or payable member balance.

Policy gates:
The plan explicitly leaves role rotation/handover details, arrears, lower
reassessed capacity, and contribution-deadline equality unresolved. Choices were
requested from the user; no response is inferred or recorded as approval. No
role rotation, enrollment, member payment API, or outgoing transfer is enabled
by this preparatory step. Existing product rules and public/storage encodings
remain unchanged.

Sources and versions:
Protocol plan sections 2.5.1 and 4; decisions 0012–0014. Context7 resolved the
official SDK repository and supplied native authorization/token/storage guidance,
cross-checked against the installed pinned SDK 28.0.0:
[authorization](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/address.rs),
[token interface](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/token.rs),
and [storage](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/storage.rs).
Dependency/toolchain pins are unchanged. No migration or live transaction is
performed. Actual checks are recorded in
[evidence 0016](../evidence/0016-phase-05-enrollment-escrow.md).
