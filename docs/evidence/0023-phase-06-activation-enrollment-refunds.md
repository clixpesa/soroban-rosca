# 0023: Phase 06 activation, escrow release, and enrollment refunds

Date: 2026-11-07 (Africa/Nairobi).

## Request and implemented scope

The user requested Phase 06, the next implementation phase. Implemented the
bounded activation/enrollment-refund step from the current status and confirmed
plan. [Decision 0025](../decisions/0025-phase-06-activation-enrollment-refunds.md)
records its accounting choices and exact deferred scope.

## Changed files

| File | Change |
| --- | --- |
| `contracts/rosca/src/lifecycle.rs` | New authorized activation, immutable cutoff/pool-position snapshots, atomic member escrow release, events, reads, and bounded maintenance. |
| `contracts/rosca/src/enrollment_refund.rs` | New whole member refund claims, persistent retry receipts, events, reads, and bounded maintenance. |
| `contracts/rosca/src/accounting.rs` | Member-only incoming/release arithmetic, with subsidy cash deferred. |
| `contracts/rosca/src/reserve.rs` | Backing guard and exact reserved-refund transfer helper checking both token balances. |
| `contracts/rosca/src/enrollment.rs` | Cumulative refund counters, per-period pending discounts, updated circle reconciliation, shared maintenance helper. |
| `contracts/rosca/src/payment.rs` | New post-cutoff receipts post actual member cash without requiring immediate subsidy liquidity. |
| `contracts/rosca/src/error.rs` | Stable appended errors for absent activation and refund receipt. |
| `contracts/rosca/src/lib.rs` | Export new records and six activation/refund entry points. |
| `README.md` | Public APIs, current behavior, storage compatibility, and deferred scope. |
| `AGENTS.md` | Current capability boundary aligned with Phase 06. |
| `docs/ROSCA_PROTOCOL_PLAN.md` | Add current implementation boundary, preserving financial policy and historical Phase 05 description. |
| `docs/status.md` | Phase 06 progress, evidence limits, and remaining scope. |
| `docs/decisions/0025-phase-06-activation-enrollment-refunds.md` | New implementation decision. |
| `docs/decisions/README.md` | Index decision 0025. |
| `docs/evidence/0023-phase-06-activation-enrollment-refunds.md` | This file. |
| `docs/evidence/README.md` | Index this evidence. |

No dependency/lockfile, constructor, asset allowlist, network inventory, or build
configuration changed. No tests were added.

## Research and source inspection

- Used the Stellar smart-contract skill and Context7 skill. Queried official SDK
  token-call and storage documentation through Context7, then checked the pinned
  installed 28.0.0 source rather than copying rolling API assumptions.
- Inspected [SDK 28 token](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/token.rs)
  and [storage](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/storage.rs)
  through the installed registry source. The web fetch of the GitHub token page
  was unavailable; the installed exact-version source supplied the API evidence.
- Read the official [authorization reference](https://developers.stellar.org/docs/learn/fundamentals/contract-development/authorization)
  for direct invoker-contract and member authorization. A separate attempted
  archival-document URL was unavailable; no claim relies on that fetch.
- Independently inspected accounting and retry paths involving exited/refunded
  members, slot reuse, cancellation, delayed activation, discounted escrow with
  zero pool cash, prepayments, and post-cutoff receipts. This was source reasoning,
  not executed scenarios or a security audit.

## Actual validation and limits

- Formatted the eight changed/new Rust files using `rustfmt --edition 2021
  --config skip_children=true`.
- Ran `git diff --check` and inspected the final diff and file inventory.
- No tests, Cargo compilation checks, Stellar builds, simulations, size/resource
  measurements, live state inspection, signatures, deployments, or broadcasts
  were performed. Formatting/source inspection do not establish compilation,
  runtime correctness, security, or release readiness.
- New stored enrollment/roster encodings require fresh deployment; no storage
  migration was implemented or exercised.

## Remaining implementation

Full installments still require strictly-before-deadline payment. Scheduled
discounts and pool-owned vacancies are explicit unfunded requirements; no payout
is possible yet. Aggregate groups must reserve original-period cash, protect
future prepayments, and enforce full group funding. Partial/late/inclusive
collection, actual vacancy funding/recovery, coverage, payouts, default-refund
groups, penalties, cure, and loans remain later work.
