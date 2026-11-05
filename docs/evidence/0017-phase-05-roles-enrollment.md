# 0017: Phase 05 roles, stored enrollment, and member installments

Date: 2026-11-05 (Africa/Nairobi)

## Request and confirmed scope

The user requested Phase 05 role rotation/handover, stored member enrollment,
and member-specific authorized token/accounting transitions. After the earlier
escrow preparation, the user explicitly accepted all three proposed policy
choices, recorded in [decision 0019](../decisions/0019-phase-05-roles-enrollment.md).
This implementation covers those confirmed choices and bounded full on-time
collections, timely exits, mandatory underfilled cancellation, and protected
refund liabilities. Actual refunds, activation, payouts, coverage, and
deadline/default processing remain later work.

## Files changed in this continuation

| File | Change |
| --- | --- |
| `contracts/rosca/src/access.rs` | Authorized role replacement, persistent handover identity/history, cancellation/replacement, incoming acceptance, events, and maintenance. |
| `contracts/rosca/src/circle.rs` | Runtime operator uses the current combined role record; constructor bootstrap is consumed. |
| `contracts/rosca/src/enrollment.rs` | Join records, slot/member uniqueness, claim snapshots, nominal-month reservations, unpaid counts, exits, mandatory cancellation, protected liabilities, events, and maintenance. |
| `contracts/rosca/src/payment.rs` | Exact member-authorized full installment transfers, persistent period receipts, escrow/normal postings, cutoff/deadline checks, circle/member balances, and objectively fully paid completion. |
| `contracts/rosca/src/reserve.rs` | Internal shared ledger persistence and authorized exact-USDC-receipt/backing checks; existing top-up semantics preserved. |
| `contracts/rosca/src/error.rs` | Stable additional role/enrollment/payment errors. |
| `contracts/rosca/src/lib.rs` | Public types and 17 new role/member APIs; constructor arguments unchanged. |
| `AGENTS.md` | Confirmed rotation, reassessment/arrears, and bounded-payment invariants. |
| `README.md` | Current APIs, stored accounting, lifecycle boundaries, and fresh-deployment scope. |
| `config/README.md` | Initial constructor identities and later role-rotation scope. |
| `docs/ROSCA_PROTOCOL_PLAN.md` | User-confirmed policies and Phase 05 implementation boundaries. |
| `docs/status.md` | Completed bounded scope, actual checks, and remaining lifecycle work. |
| `docs/decisions/0019-phase-05-roles-enrollment.md` | User choices, implementation decisions, and limits. |
| `docs/decisions/README.md` | Decision index. |
| `docs/evidence/0017-phase-05-roles-enrollment.md` | This record. |
| `docs/evidence/README.md` | Evidence index. |

The prior escrow methods and preparation records are covered by evidence 0016.
Pre-existing user changes, including the assessment encoding fix, were preserved.
Manifests, lockfile, dependency/toolchain pins, asset allowlist, network inventories,
calendar/economic schedules, and Hello World source were not changed here.

## Research and source inspection actually performed

- Read workspace instructions, product plan, decisions, status, and contracts.
  Continued using the Stellar smart-contract and Context7 skills from the same
  implementation task; the previously fetched official SDK documentation was
  cross-checked with installed SDK 28.0.0. Pinned primary links are in decision
  0019. No new dependency, MCP, signing identity, or network configuration was
  installed or enabled.
- Read-only source passes inspected authorization, role source consistency,
  terminal retry identities, issuance provenance, cutoff/time equality, binding
  consent, member/slot ownership, calendar capacity and its release, unpaid
  counts, protected fees/refunds, exact token receipt, per-circle reconciliation,
  and completion credit. No actionable defect remained in these source passes.
  This is source inspection, not runtime verification or an independent audit.
- Checked bounded structures: one circle roster has at most its fixed 6/10/12
  slots, one enrollment embeds at most 12 period receipts, and member aggregates
  use shared month/deadline keys with elapsed-month pruning and no new joins
  after arrears. No unbounded member/circle history vector is introduced.

## Validation actually performed

The final source passed:

- `cargo check --workspace --all-targets --offline --locked` (exit 0). This
  compiles native targets, including the workspace's SDK utility feature
  combination, without executing tests.
- `cargo fmt --all -- --check` (exit 0).
- `bash scripts/build.sh --package rosca` (exit 0), enforcing Rust/Cargo 1.99.1
  and Stellar CLI 28.1.0 before `stellar contract build --locked --package rosca`.
  The final optimized `target/wasm32v1-none/release/rosca.wasm` is 82,653 bytes,
  exports 46 functions, and has CLI-reported hash
  `149487cf50baf45e0760726e27e60b84a3ab563d1c29e1ccf3309853f4ba8aa5`.
  Generated artifacts remain outside version control. Hello World source was
  compiled by the native workspace check; its WASM was not rebuilt in this step.
- `git diff --check` (exit 0), plus inspection of final changed-file scope.
  No staging, commit, or repository initialization was performed.

No tests were added or run. Native compilation and WASM generation execute no
financial lifecycle, authorization, retry, token transfer, archival, or boundary
scenario; they cannot establish runtime correctness.

## Evidence limits

No signing, invocation, simulation, deployment, upgrade, role change, enrollment,
transfer, or other network transaction was performed. No live state was queried.
No runtime correctness, security audit, Testnet lifecycle, or release readiness
is claimed. Fresh deployment is required; no storage migration is supplied.

Pre-cutoff escrow remains protected without a release API. Allowed exit and
cancellation establish refund liabilities without paying them. Eligible member
count does not activate a circle, reserve vacancy liquidity, create pool-owned
slots, or permit a payout. Payments at or after an unpaid deadline in the target
enrollment need future processing; partial/late/default/cure/coverage/loan paths
are absent. Existing assessments and slot economics are not rewritten.
