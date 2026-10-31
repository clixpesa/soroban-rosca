# Implementation status

Updated: 2026-10-31 (Africa/Nairobi)

## Phase 01 — foundation complete

Phase 01 covers the initial contract scaffold, confirmed read-only product terms,
version-enforced build workflow, separate draft network inventories, and project
records. The financial lifecycle remains unimplemented.

- Read AGENTS.md, the protocol plan, this status file, and both record READMEs.
  The requested `docs/evidencde/README.md` was interpreted as `docs/evidence/README.md`.
- Added `contracts/rosca`: validated durations, payout grid, slot rates, separate
  full-circle base/fee/reward/member totals, and nine opening templates.
- Preserved the Hello World starter. No tests were added or run.
- Retained SDK 28.0.0 and OpenZeppelin 0.8.0 pins. OpenZeppelin is not yet linked
  into the RoSCA crate. Cargo.lock changed only to include the new local crate.
- Enforced rustc/Cargo 1.99.1 and Stellar CLI 28.1.0 through the build wrapper.
- Confirmed slot 1 unlocks after two fully paid circles; aligned plan sections
  2.5 and 10 with the user's decision. Slot 2 has no completion-count restriction.
- Built both workspace WASM contracts successfully with
  `bash scripts/build.sh` → `stellar contract build --locked`.

Records: [foundation decision](decisions/0001-phase-01-foundation.md),
[enrollment decision](decisions/0002-slot-1-experience.md),
[files and actual validation evidence](evidence/0001-phase-01-foundation.md).

## Phase 02 — installment and accounting core implemented

- Added read-only `installment`, `schedule`, `funding`, and `refund_quote` entry
  points alongside the Phase 01 views. Periods are one-based; no dates or
  enrolled circles are created.
- Confirmed earliest-period atomic remainders, allocating base, fees, and rewards
  separately. Current regular schedules already divide exactly.
- Confirmed that a covered installment remains fully owed, including its fee.
  Cash advances and unpaid fee receivables are separate; collected fee cash is
  recognized only on receipt.
- Confirmed that discounts only reduce member pay-in. The member pays $28.80 in
  the six-month $180 slot-6 example; the pool supplies $1.20 of payout funding.
- Changed the pre-payout default refund rule at the user's explicit direction:
  credit actual member-paid USDC only, excluding discount subsidies and advances.
  The example starts with $28.80 of credit before applicable charges. Updated
  the plan and AGENTS.md together.
- Added a pure Rust accounting kernel with immutable checked transitions for
  reserve top-ups, full contributions, pool coverage, reward subsidies, and
  advance/fee collection. Funded cash buckets reconcile separately from
  receivables and cumulative counters. These calculations neither store state
  nor establish actual token balances.
- Tests remain pending an explicit request. No transaction was broadcast.
- Built both workspace WASM contracts successfully with `bash scripts/build.sh`;
  final formatting and Git whitespace checks passed. This is compilation/source
  evidence only; no runtime accounting or lifecycle checks were executed.

Records: [allocation/accounting decision](decisions/0003-phase-02-accounting.md),
[actual-payment refund decision](decisions/0004-actual-payment-refund-credit.md),
[files and actual validation evidence](evidence/0002-phase-02-accounting.md).

## Phase 03 — calendar and immutable circle records implemented

- Confirmed named dates at 00:00 UTC (03:00 Nairobi), with joining strictly
  before cutoff. The 1st cohort uses the 30th even in 31-day months; nominal
  February pays March 1. Deadlines are exactly 48 hours earlier: February 27
  ordinarily and February 28 in leap years. Later rounds advance nominal months.
- Confirmed the user's revised opening rule: one calendar month before each
  cohort, preserving its day. November 1 opens October 1; November 15 opens
  October 15. With existing cutoffs those November windows are 45 and 47 days;
  the user confirmed a common calendar rule rather than equal day counts.
- Added the pure `calendar` preview and explicit per-round timestamps. Every
  derived date must fit the implementation's Gregorian range 1970–9999.
- Added a [2027 planning calendar](calendar/2027.md) for all 24 possible cohorts,
  with CSV exports covering first-round milestones and all 72 duration schedules
  (672 rounds). This illustrates the rules without invoking or testing contracts.
- Added constructor-fixed operator authorization and immutable persistent circle
  creation/read APIs. Each record snapshots all slot terms and round dates.
  An identical ID/request retry returns the original record even after cutoff;
  conflicting reuse fails. Different IDs may share terms and cohort.
- New creation is allowed before cutoff, including after scheduled opening.
  Records retain actual creation time and cannot be edited or deleted. Typed
  events support discovery; bounded permissionless TTL maintenance preserves
  one existing record and the instance/code, without changing economics.
- Added stored-circle slot terms and dated installment views. Circle records
  have no enrolled members, asset-backed balances, or payout state. The nine
  launch circles have not been seeded.
- Built both workspace WASM contracts successfully with `bash scripts/build.sh`
  after the opening-rule correction. Formatting and Git whitespace checks passed.
  Source review found no actionable issues; no runtime correctness is claimed.
  No tests were added or run, and no transaction was broadcast.

Records: [calendar decision](decisions/0005-phase-03-calendar.md),
[circle record decision](decisions/0006-phase-03-circle-records.md),
[files and actual validation evidence](evidence/0003-phase-03-calendar-circles.md).
The [2027 calendar evidence](evidence/0004-calendar-2027.md) records the later
documentation-only example and its scope separately.

## Next implementation scope

Implement wider roles, attestations, enrollment, verified asset configuration,
and authorized token/accounting transitions. Resolve
each affected rule interactively before coding that behavior. Stored lifecycle
entry points must enforce actual token transfers, authorization, installment
identity, and idempotency; the pure kernel does not supply those controls.
Default/loan calculations, refund settlement, payout execution, aggregate
deadline processing, surplus withdrawal, and fee sponsorship remain pending.
Testnet lifecycle work is a later milestone.

## Decisions required before affected behavior

| Area | Unresolved rule or parameter |
| --- | --- |
| Atomic units | Installment/component/distributed-charge remainders are resolved: earliest periods. Interest accrual rounding still needs a rule. |
| Deadline processing | Penalty recurrence on successive deadlines, partial-payment allocation, cure/suspension ordering, and handling payments arriving exactly at a deadline. |
| Default and loans | Exact day-90 anchor, partial-month simple-interest convention, and allocation of repayments to covered installments and charges without double counting. |
| Pool and refunds | Withdrawal floor, protocol-surplus policy, applicable-charge treatment at default, and refund settlement when the reserve is insufficient. Refund credit is now actual member payments only; pool subsidies/advances are excluded. |
| Attestations | Signature format/domain, replay protection, issuer rotation/revocation, validity duration, and stored vs derived duration-specific limits. |
| Operations | Permissionless vs restricted deadline/payout calls, keeper incentives, bounded deadline batches, pause semantics, and role governance. |
| Fee sponsorship | Relayer selection/version, user authorization, fee caps, and disclosure independent of circle fees. |

## Deployment and evidence limits

No deployment, signature, transfer, invocation, simulation, or live network-state
inspection was performed. Testnet/Mainnet asset issuers, SAC contracts, RPCs,
passphrases, and role identities remain unset in the draft inventories. No live
circle records or launch circles have been created. Successful compilation does not
establish runtime correctness, security, or release readiness.

Git status is readable in Phases 02 and 03 and the working tree was clean before
each phase's changes. The Phase 01 Git limitation is historical. No repository initialization,
staging, or commit was performed. The evidence record lists this session's files.
